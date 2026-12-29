use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

mod common;

#[test]
fn status_shows_artifacts_after_pipeline_scaffold() {
    let dir = TempDir::new().unwrap();

    // Explicit --schema: init's own default is "minimal" when unset (see
    // src/cli/init.rs), but this test exercises the full spec-driven
    // artifact set (spec/plan/tasks).
    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["init", "--here", "--no-git", "--schema", "spec-driven"])
        .current_dir(dir.path())
        .assert()
        .success();
    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["specify", "Status test feature"])
        .current_dir(dir.path())
        .assert()
        .success();
    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["plan", "001"])
        .current_dir(dir.path())
        .assert()
        .success();

    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["status", "001"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Schema: spec-driven"))
        .stdout(predicate::str::contains("artifacts"))
        .stdout(predicate::str::contains("done"))
        .stdout(predicate::str::contains("ready"))
        .stdout(predicate::str::contains("spec"))
        .stdout(predicate::str::contains("plan"))
        .stdout(predicate::str::contains("tasks"));
}

#[test]
fn status_with_minimal_schema() {
    let dir = TempDir::new().unwrap();

    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir.path())
        .assert()
        .success();
    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["specify", "Minimal test"])
        .current_dir(dir.path())
        .assert()
        .success();

    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["status", "001", "--schema", "minimal"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Schema: minimal"))
        .stdout(predicate::str::contains("artifacts"));
}

#[test]
fn status_fails_in_non_solidspec_dir() {
    let dir = TempDir::new().unwrap();

    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["status", "001"])
        .current_dir(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Not a SolidSpec project"));
}

#[test]
fn status_warns_instead_of_panicking_on_cyclic_schema() {
    // A project-local schema with a dependency cycle (spec <-> plan) must not
    // crash `solidspec status` — it should warn and still print the table.
    let dir = TempDir::new().unwrap();

    // Explicit --schema: this test overrides the spec-driven schema
    // specifically to make it cyclic, so the project's default must
    // actually be spec-driven (init's own default is "minimal" when unset).
    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["init", "--here", "--no-git", "--schema", "spec-driven"])
        .current_dir(dir.path())
        .assert()
        .success();
    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["specify", "Cyclic schema test"])
        .current_dir(dir.path())
        .assert()
        .success();

    let workflows_dir = dir.path().join(".solidspec/workflows/spec-driven");
    std::fs::create_dir_all(&workflows_dir).unwrap();
    std::fs::write(
        workflows_dir.join("schema.yaml"),
        r#"
name: spec-driven
version: "1.0"
artifacts:
  - id: spec
    generates: ["spec.md"]
    requires: ["plan"]
    instruction: "cyclic"
  - id: plan
    generates: ["plan.md"]
    requires: ["spec"]
    instruction: "cyclic"
"#,
    )
    .unwrap();

    Command::cargo_bin("solidspec")
        .unwrap()
        .args(["status", "001"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("dependency graph"))
        .stdout(predicate::str::contains("spec"))
        .stdout(predicate::str::contains("plan"));
}

#[test]
fn unchecked_tasks_keep_implement_open_and_do_not_suggest_ship() {
    for schema in ["minimal", "spec-driven"] {
        let dir = common::init_project();
        let run = |args: &[&str]| {
            let output = common::solidspec()
                .args(args)
                .env_remove("SOLIDSPEC_FEATURE")
                .current_dir(dir.path())
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            String::from_utf8(output).unwrap()
        };
        let status = ["status", "--schema", schema];
        let implement_line = |text: &str| {
            text.lines()
                .find(|line| line.contains(" implement "))
                .unwrap()
                .to_string()
        };

        let scaffold = run(&[
            "pipeline",
            "--new",
            "User login",
            "--auto",
            "--no-agent",
            "--schema",
            schema,
        ]);
        assert!(scaffold.contains("next phase: implement"), "{scaffold}");
        let before = run(&status);
        assert!(implement_line(&before).contains("ready"), "{before}");
        assert!(!before.contains("Next: solidspec ship"), "{before}");

        let tasks = common::first_feature_dir(dir.path()).join("tasks.md");
        let content = std::fs::read_to_string(&tasks).unwrap();
        std::fs::write(&tasks, content.replace("- [ ]", "- [x]")).unwrap();
        let after = run(&status);
        assert!(implement_line(&after).contains("done"), "{after}");
        assert!(after.contains("Next: solidspec ship"), "{after}");
    }
}

#[test]
fn ship_is_not_suggested_before_apex_or_tdd_phases_are_done() {
    for (schema, phase) in [("apex-driven", "apex"), ("tdd-driven", "tdd-tests")] {
        let dir = common::init_project();
        let run = |args: &[&str]| {
            common::solidspec()
                .args(args)
                .env_remove("SOLIDSPEC_FEATURE")
                .current_dir(dir.path())
                .assert()
                .success()
        };
        run(&[
            "pipeline",
            "--new",
            "Cart",
            "--auto",
            "--no-agent",
            "--schema",
            schema,
        ]);
        run(&["status", "--schema", schema])
            .stdout(predicate::str::contains(format!("/solidspec-{phase} ")))
            .stdout(predicate::str::contains("Next: solidspec ship").not());
    }
}

#[test]
fn an_empty_refactor_report_does_not_finish_the_tdd_workflow() {
    let dir = common::init_project();
    let run = |args: &[&str]| {
        common::solidspec()
            .args(args)
            .env_remove("SOLIDSPEC_FEATURE")
            .current_dir(dir.path())
            .assert()
            .success()
    };
    let pipeline = |args: &[&str]| {
        let mut all = vec!["pipeline", "--auto", "--no-agent", "--schema", "tdd-driven"];
        all.extend(args);
        run(&all)
    };
    pipeline(&["--new", "Cart"]);

    // Everything is done, except that the refactor report is the scaffold.
    let feature = common::first_feature_dir(dir.path());
    std::fs::write(feature.join("tests/cart.rs"), "x").unwrap();
    let tasks = feature.join("tasks.md");
    let content = std::fs::read_to_string(&tasks).unwrap();
    std::fs::write(&tasks, content.replace("- [ ]", "- [x]")).unwrap();
    pipeline(&["001"]).stdout(predicate::str::contains("next phase: tdd-refactor"));

    let report = feature.join("tdd-refactor-report.md");
    let content = std::fs::read_to_string(&report).unwrap();
    std::fs::write(
        &report,
        content.replace("**Status**: [ ] pending", "**Status**: [x] complete"),
    )
    .unwrap();
    pipeline(&["001"])
        .stdout(predicate::str::contains(
            "tdd-refactor-report.md is filled in",
        ))
        .stdout(predicate::str::contains("Next: solidspec ship"));
}
