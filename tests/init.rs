//! Integration tests for `solidspec init`'s 3-point overhaul:
//! 1. `--schema` selects the workflow and drives schema-aware `/spcx:*`
//!    command generation (see `src/agents/spcx.rs`).
//! 2. Omitting `--schema` defaults to `minimal` and persists it as the
//!    project's default (`solidspec.toml`'s `[pipeline].schema`).
//! 3. An existing codebase gets a native OKF knowledge-graph bundle and an
//!    `okf` MCP server registered in `.mcp.json`; an empty directory gets
//!    neither.

use predicates::prelude::*;
use tempfile::TempDir;

mod common;
use common::solidspec;

/// Pre-create `.claude/` so the claude agent is always detected regardless
/// of whether the `claude` CLI binary is on `PATH` — same reasoning as
/// `common::init_project`, but this file needs to vary the `init` args
/// themselves (schema, existing files) so it builds the command directly.
fn with_claude_dir(dir: &std::path::Path) {
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
}

#[test]
fn init_without_schema_defaults_to_minimal_and_persists_it() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("schema: minimal"));

    let toml = std::fs::read_to_string(dir.path().join("solidspec.toml")).unwrap();
    assert!(
        toml.contains("schema = \"minimal\""),
        "solidspec.toml should record minimal as the project default: {toml}"
    );
}

#[test]
fn init_with_schema_flag_persists_the_chosen_schema() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    solidspec()
        .args(["init", "--here", "--no-git", "--schema", "spec-driven"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("schema: spec-driven"));

    let toml = std::fs::read_to_string(dir.path().join("solidspec.toml")).unwrap();
    assert!(toml.contains("schema = \"spec-driven\""));
}

#[test]
fn init_with_unknown_schema_fails_before_writing_any_files() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    solidspec()
        .args(["init", "--here", "--no-git", "--schema", "bogus"])
        .current_dir(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Unknown schema 'bogus'"));

    assert!(
        !dir.path().join("solidspec.toml").exists(),
        "a rejected --schema must fail before any file is written"
    );
}

#[test]
fn init_registers_spcx_commands_matching_the_chosen_schema() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    solidspec()
        .args(["init", "--here", "--no-git", "--schema", "spec-driven"])
        .current_dir(dir.path())
        .assert()
        .success();

    // spec-driven's /spcx:sdd:new stops before implement (tests is its last
    // Auto phase) and /spcx:sdd:finalise covers analyze/review/ship — see
    // src/agents/spcx.rs's module doc for why this needs no schema-specific
    // test cases beyond checking the right schema was actually used.
    let new_body =
        std::fs::read_to_string(dir.path().join(".claude/commands/spcx/sdd/new.md")).unwrap();
    assert!(new_body.contains("--schema spec-driven"));
    assert!(new_body.contains("--to tests"));

    let finalise_body =
        std::fs::read_to_string(dir.path().join(".claude/commands/spcx/sdd/finalise.md")).unwrap();
    assert!(finalise_body.contains("solidspec analyze"));
    assert!(finalise_body.contains("solidspec review"));
    assert!(finalise_body.contains("solidspec ship"));
}

#[test]
fn init_registers_namespaced_spcx_commands_for_every_builtin_schema() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    // Regardless of --schema, init also registers /spcx:<short>:{new,apply,
    // finalise} for every other built-in workflow, so an agent can run any
    // of them explicitly without switching the project's stored default —
    // see src/agents/registry.rs's all_schema_spcx_commands.
    solidspec()
        .args(["init", "--here", "--no-git", "--schema", "minimal"])
        .current_dir(dir.path())
        .assert()
        .success();

    for short in ["min", "sdd", "sec", "tdd", "intent", "apex", "iapex"] {
        for phase in ["new", "apply", "finalise"] {
            let path = dir
                .path()
                .join(format!(".claude/commands/spcx/{short}/{phase}.md"));
            assert!(path.exists(), "missing /spcx:{short}:{phase}");
        }
    }

    // A different schema's content actually differs.
    let tdd =
        std::fs::read_to_string(dir.path().join(".claude/commands/spcx/tdd/apply.md")).unwrap();
    assert!(tdd.to_lowercase().contains("red"));
}

#[test]
fn init_on_empty_directory_skips_knowledge_graph_generation() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Generated knowledge graph").not());

    assert!(!dir.path().join(".solidspec/knowledge").exists());
    assert!(!dir.path().join(".mcp.json").exists());
}

#[test]
fn init_on_existing_codebase_generates_knowledge_graph_and_mcp_config() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());
    // A non-hidden file already present is what makes this "an existing
    // codebase" per has_existing_codebase (src/cli/init.rs) — the `.claude/`
    // dir created above is hidden and deliberately doesn't count on its own.
    std::fs::write(
        dir.path().join("main.rs"),
        "fn greet(name: &str) -> String { format!(\"hi {name}\") }\nfn main() { println!(\"{}\", greet(\"x\")); }\n",
    )
    .unwrap();

    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Generated knowledge graph"))
        .stdout(predicate::str::contains("Registered okf MCP server"));

    assert!(dir.path().join(".solidspec/knowledge/index.md").exists());

    let mcp: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join(".mcp.json")).unwrap())
            .unwrap();
    assert_eq!(
        mcp["mcpServers"]["okf"]["command"],
        serde_json::Value::String("okf-mcp".to_string())
    );
    assert_eq!(mcp["mcpServers"]["okf"]["args"][0], ".solidspec/knowledge");
}

#[test]
fn init_on_existing_codebase_preserves_other_mcp_servers_already_configured() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());
    std::fs::write(dir.path().join("main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(
        dir.path().join(".mcp.json"),
        r#"{"mcpServers": {"other": {"command": "other-server", "args": []}}}"#,
    )
    .unwrap();

    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success();

    let mcp: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join(".mcp.json")).unwrap())
            .unwrap();
    assert_eq!(
        mcp["mcpServers"]["other"]["command"],
        serde_json::Value::String("other-server".to_string())
    );
    assert_eq!(
        mcp["mcpServers"]["okf"]["command"],
        serde_json::Value::String("okf-mcp".to_string())
    );
}

#[test]
fn go_and_continue_use_the_projects_stored_default_schema() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());

    solidspec()
        .args(["init", "--here", "--no-git", "--schema", "minimal"])
        .current_dir(dir.path())
        .assert()
        .success();

    // minimal has no clarify/tests/analyze/review artifacts — `go` running
    // on any other (implicit) schema would scaffold files this assertion
    // doesn't expect.
    solidspec()
        .args(["go", "Minimal schema smoke test", "--no-agent"])
        .current_dir(dir.path())
        .assert()
        .success();

    let feature_dir = common::first_feature_dir(dir.path());
    assert!(feature_dir.join("spec.md").exists());
    assert!(feature_dir.join("plan.md").exists());
    assert!(feature_dir.join("tasks.md").exists());
    assert!(!feature_dir.join("tests").exists());
}

#[test]
fn init_leaves_an_unparseable_mcp_config_untouched() {
    let original = "{\n  // my servers\n  \"mcpServers\": {\"mine\": {\"command\": \"x\"}}\n}\n";
    for content in [original, "[]", r#"{"mcpServers": []}"#] {
        let dir = TempDir::new().unwrap();
        with_claude_dir(dir.path());
        std::fs::write(dir.path().join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(dir.path().join(".mcp.json"), content).unwrap();

        solidspec()
            .args(["init", "--here", "--no-git"])
            .current_dir(dir.path())
            .assert()
            .success()
            .stdout(predicate::str::contains("left unchanged"));

        assert_eq!(
            std::fs::read_to_string(dir.path().join(".mcp.json")).unwrap(),
            content
        );
    }
}

#[test]
fn rerunning_init_preserves_the_existing_config() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());
    let config = "# my notes\n[project]\nname = \"mine\"\n\n[pipeline]\nschema = \"tdd-driven\"\nplan = \"gemini\"\n";
    let config_path = dir.path().join("solidspec.toml");
    std::fs::write(&config_path, config).unwrap();
    let internal = dir.path().join(".solidspec/config.toml");
    std::fs::create_dir_all(internal.parent().unwrap()).unwrap();
    std::fs::write(&internal, "# custom catalogs\n").unwrap();

    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("schema: tdd-driven"));
    assert_eq!(std::fs::read_to_string(&config_path).unwrap(), config);
    assert_eq!(
        std::fs::read_to_string(&internal).unwrap(),
        "# custom catalogs\n"
    );

    // An explicit --schema changes that one value and nothing else.
    solidspec()
        .args(["init", "--here", "--no-git", "--schema", "minimal"])
        .current_dir(dir.path())
        .assert()
        .success();
    assert_eq!(
        std::fs::read_to_string(&config_path).unwrap(),
        config.replace("tdd-driven", "minimal")
    );
}

#[test]
fn init_does_not_replace_a_config_it_cannot_parse() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());
    let config_path = dir.path().join("solidspec.toml");
    std::fs::write(&config_path, "[project\nname = ").unwrap();

    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid TOML"));
    assert_eq!(
        std::fs::read_to_string(&config_path).unwrap(),
        "[project\nname = "
    );
}

#[test]
fn a_custom_schema_works_from_init_to_the_pipeline() {
    let dir = TempDir::new().unwrap();
    with_claude_dir(dir.path());
    // Copied from minimal, with its `name:` left unchanged.
    let workflow = dir.path().join(".solidspec/workflows/my-flow");
    std::fs::create_dir_all(&workflow).unwrap();
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas/minimal/schema.yaml"),
        workflow.join("schema.yaml"),
    )
    .unwrap();
    let run = |args: &[&str]| {
        solidspec()
            .args(args)
            .env_remove("SOLIDSPEC_FEATURE")
            .current_dir(dir.path())
            .assert()
    };

    run(&["init", "--here", "--no-git", "--schema", "my-flow"]).success();
    let new = dir.path().join(".claude/commands/spcx/my-flow/new.md");
    let new = std::fs::read_to_string(new).unwrap();
    assert!(new.contains("--to tasks --schema my-flow"), "{new}");
    assert!(new.contains("/spcx:my-flow:apply"), "{new}");

    // Only the four phases the schema declares.
    run(&["go", "Cart", "--no-agent"])
        .success()
        .stdout(predicate::str::contains("Phase 4/4: implement"));
    let feature = common::first_feature_dir(dir.path());
    assert!(feature.join("tasks.md").exists());
    assert!(!feature.join("tests").exists());
    assert!(!feature.join("review-report.md").exists());

    for args in [
        &["status", "--schema", "my-flwo"][..],
        &[
            "pipeline",
            "001",
            "--auto",
            "--no-agent",
            "--schema",
            "my-flwo",
        ],
        &["init", "--here", "--no-git", "--schema", "my-flwo"],
    ] {
        run(args)
            .failure()
            .stderr(predicate::str::contains("Unknown schema 'my-flwo'"))
            .stderr(predicate::str::contains("my-flow"));
    }
}
