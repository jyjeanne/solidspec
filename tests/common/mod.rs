//! Shared helpers for integration tests. `tests/common/mod.rs` is the
//! standard Cargo convention for code shared between integration test
//! binaries without being compiled as a test binary itself.
#![allow(dead_code)] // not every test file uses every helper

use assert_cmd::Command;
use tempfile::TempDir;

/// Build a `Command` for the compiled `solidspec` binary.
pub fn solidspec() -> Command {
    Command::cargo_bin("solidspec").unwrap()
}

/// Initialise a bare SolidSpec project in a fresh temp dir and return it.
///
/// Pre-creates `.claude/` before `init` so the claude agent is always
/// detected regardless of whether the `claude` CLI binary is present on
/// PATH (required for reliable results on CI).
pub fn init_project() -> TempDir {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success();
    dir
}

/// Find the first feature directory under `dir/specs/`.
pub fn first_feature_dir(dir: &std::path::Path) -> std::path::PathBuf {
    let specs = dir.join("specs");
    std::fs::read_dir(&specs)
        .unwrap()
        .flatten()
        .find(|e| e.file_type().unwrap().is_dir())
        .expect("no feature dir found")
        .path()
}

/// Set up a project whose default agent is a fake `gemini` CLI, built from
/// `source`, and return it with the PATH that finds the fake first.
/// On Windows the CLI is reached through an npm-style `.cmd` shim.
pub fn project_with_fake_agent(source: &str) -> (TempDir, std::ffi::OsString) {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let bin = root.join("fake-bin");
    std::fs::create_dir_all(bin.join("pkg")).unwrap();
    std::fs::create_dir_all(root.join(".gemini")).unwrap();

    std::fs::write(bin.join("agent.rs"), source).unwrap();
    let exe = if cfg!(windows) {
        std::fs::write(
            bin.join("gemini.cmd"),
            "@ECHO off\r\nSET dp0=%~dp0\r\n\"%dp0%\\pkg\\gemini.exe\"   %*\r\n",
        )
        .unwrap();
        bin.join("pkg/gemini.exe")
    } else {
        bin.join("gemini")
    };
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let built = std::process::Command::new(rustc)
        .arg(bin.join("agent.rs"))
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(built.success());

    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let path = std::env::join_paths(paths).unwrap();

    solidspec()
        .args(["init", "--here", "--no-git", "--agent", "gemini"])
        .current_dir(root)
        .assert()
        .success();
    let config = root.join("solidspec.toml");
    let content = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        &config,
        content.replace("default_agent = \"claude\"", "default_agent = \"gemini\""),
    )
    .unwrap();
    (dir, path)
}
