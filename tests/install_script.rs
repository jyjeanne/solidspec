//! Runs scripts/install.sh with fake `uname` and `curl` commands, so nothing
//! is downloaded. Skipped where there is no `sh`.

use std::process::{Command, Output};

use tempfile::TempDir;

/// Prepare a fake release, then run the installer against it. `checksum` is
/// the content of the published `.sha256` file; `None` publishes none.
fn install(checksum: Option<&str>) -> Option<(TempDir, Output)> {
    install_on("Linux", checksum)
}

fn install_on(os: &str, checksum: Option<&str>) -> Option<(TempDir, Output)> {
    let dir = TempDir::new().unwrap();
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/install.sh");
    std::fs::copy(script, dir.path().join("install.sh")).unwrap();
    let setup = r#"
set -eu
mkdir bin release solidspec-x86_64-unknown-linux-gnu
printf '#!/bin/sh\necho "solidspec 9.9.9"\n' > solidspec-x86_64-unknown-linux-gnu/solidspec
tar -czf release/solidspec-x86_64-unknown-linux-gnu.tar.gz solidspec-x86_64-unknown-linux-gnu
printf '#!/bin/sh\n[ "$1" = -s ] && echo "$FAKE_OS" || echo x86_64\n' > bin/uname
# curl -fsSL <url> -o <file>
printf '#!/bin/sh\ncp "$FAKE_RELEASE/${2##*/}" "$4"\n' > bin/curl
chmod +x bin/uname bin/curl
cd release
if [ "$CHECKSUM" = correct ]; then
  { sha256sum ./*.tar.gz 2>/dev/null || shasum -a 256 ./*.tar.gz; } \
    > solidspec-x86_64-unknown-linux-gnu.tar.gz.sha256
elif [ -n "$CHECKSUM" ]; then
  echo "$CHECKSUM" > solidspec-x86_64-unknown-linux-gnu.tar.gz.sha256
fi
cd ..
export FAKE_RELEASE="$PWD/release" INSTALL_DIR="$PWD/installed" PATH="$PWD/bin:$PATH"
sh ./install.sh
"#;
    let output = Command::new("sh")
        .args(["-c", setup])
        .env("FAKE_OS", os)
        .env("CHECKSUM", checksum.unwrap_or_default())
        .current_dir(dir.path())
        .output();
    match output {
        Ok(output) => Some((dir, output)),
        Err(_) if cfg!(windows) => None,
        Err(e) => panic!("cannot run sh: {e}"),
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn installs_when_the_checksum_matches() {
    let Some((dir, output)) = install(Some("correct")) else {
        return;
    };
    let stdout = text(&output.stdout);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(stdout.contains("Checksum verified."), "{stdout}");
    assert!(stdout.contains("solidspec 9.9.9"), "{stdout}");
    assert!(dir.path().join("installed/solidspec").exists());
}

#[test]
fn installs_nothing_when_the_checksum_differs() {
    let Some((dir, output)) = install(Some("0123abcd  solidspec.tar.gz")) else {
        return;
    };
    assert!(!output.status.success());
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains("doesn't match its published checksum"),
        "{stderr}"
    );
    assert!(!dir.path().join("installed").exists());
}

#[test]
fn warns_when_the_release_has_no_checksum() {
    let Some((dir, output)) = install(None) else {
        return;
    };
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stderr).contains("wasn't verified"));
    assert!(dir.path().join("installed/solidspec").exists());
}

#[test]
fn macos_is_pointed_to_cargo_install() {
    let Some((dir, output)) = install_on("Darwin", Some("correct")) else {
        return;
    };
    assert!(!output.status.success());
    let stderr = text(&output.stderr);
    assert!(stderr.contains("cargo install --git"), "{stderr}");
    assert!(!dir.path().join("installed").exists());
}
