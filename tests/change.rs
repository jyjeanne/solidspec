use predicates::prelude::*;
use tempfile::TempDir;

mod common;
use common::solidspec;

/// Init a bare project and create feature 001 ("Test feature for changes"),
/// ready for `solidspec change` commands.
fn init_project_with_feature(dir: &std::path::Path) {
    solidspec()
        .args(["init", "--here", "--no-git"])
        .current_dir(dir)
        .assert()
        .success();
    solidspec()
        .args(["specify", "Test feature for changes"])
        .current_dir(dir)
        .assert()
        .success();
}

#[test]
fn change_propose_creates_directory_and_files() {
    let dir = TempDir::new().unwrap();
    init_project_with_feature(dir.path());

    solidspec()
        .args([
            "change",
            "propose",
            "Add social login",
            "--feature-id",
            "001",
        ])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Created change:"));

    let change_dir = dir
        .path()
        .join("specs/001-test-feature-for-changes/changes/add-social-login");
    assert!(change_dir.exists());
    assert!(change_dir.join("proposal.md").exists());
    assert!(change_dir.join("delta-spec.md").exists());
    assert!(change_dir.join(".change.yaml").exists());

    let prop = std::fs::read_to_string(change_dir.join("proposal.md")).unwrap();
    assert!(prop.contains("Add social login"));
    assert!(prop.contains("## Why"));

    let delta = std::fs::read_to_string(change_dir.join("delta-spec.md")).unwrap();
    assert!(delta.contains("## Added Requirements"));
    assert!(delta.contains("## Modified Requirements"));
    assert!(delta.contains("## Removed Requirements"));
}

#[test]
fn change_list_shows_active_changes() {
    let dir = TempDir::new().unwrap();
    init_project_with_feature(dir.path());

    solidspec()
        .args(["change", "propose", "First change", "--feature-id", "001"])
        .current_dir(dir.path())
        .assert()
        .success();
    solidspec()
        .args(["change", "propose", "Second change", "--feature-id", "001"])
        .current_dir(dir.path())
        .assert()
        .success();

    solidspec()
        .args(["change", "list", "--feature-id", "001"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("First change"))
        .stdout(predicate::str::contains("Second change"))
        .stdout(predicate::str::contains("proposed"));
}

#[test]
fn change_archive_merges_deltas_and_moves_to_archive() {
    let dir = TempDir::new().unwrap();
    init_project_with_feature(dir.path());

    solidspec()
        .args(["change", "propose", "Delete FR-001", "--feature-id", "001"])
        .current_dir(dir.path())
        .assert()
        .success();

    let feature_dir = dir.path().join("specs/001-test-feature-for-changes");
    let change_dir = feature_dir.join("changes/delete-fr-001");

    std::fs::write(
        change_dir.join("delta-spec.md"),
        "## Removed Requirements\n\n- FR-001\n",
    )
    .unwrap();

    solidspec()
        .args(["change", "archive", "delete-fr-001", "--feature-id", "001"])
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Archived change"));

    assert!(!change_dir.exists());
    assert!(feature_dir.join("changes/archive/delete-fr-001").exists());

    let updated_spec = std::fs::read_to_string(feature_dir.join("spec.md")).unwrap();
    assert!(!updated_spec.contains("FR-001"));
}

#[test]
fn change_archive_stops_on_unknown_requirements_and_keeps_mentioned_ones() {
    let dir = common::init_project();
    let root = dir.path();
    let run = |args: &[&str]| {
        common::solidspec()
            .args(args)
            .env_remove("SOLIDSPEC_FEATURE")
            .current_dir(root)
            .assert()
    };
    run(&["specify", "Cart"]).success();
    let feature = common::first_feature_dir(root);
    let spec = "# Spec\n\n- **FR-001**: a\n- **FR-008**: b\n- **FR-012**: c\n";
    std::fs::write(feature.join("spec.md"), spec).unwrap();
    run(&["change", "propose", "Drop export", "--feature-id", "001"]).success();
    let change = feature.join("changes/drop-export");
    let archive = ["change", "archive", "drop-export", "--feature-id", "001"];

    std::fs::write(
        change.join("delta-spec.md"),
        "## Modified Requirements\n\n- **FR-099**: x (was: y)\n\n\
         ## Removed Requirements\n\n- FR-008 (superseded by FR-012)\n",
    )
    .unwrap();
    run(&archive)
        .failure()
        .stderr(predicate::str::contains("FR-099"));
    assert_eq!(
        std::fs::read_to_string(feature.join("spec.md")).unwrap(),
        spec
    );
    assert!(change.exists(), "the change must stay open");

    std::fs::write(
        change.join("delta-spec.md"),
        "## Removed Requirements\n\n- FR-008 (superseded by FR-012)\n",
    )
    .unwrap();
    run(&archive).success();
    let merged = std::fs::read_to_string(feature.join("spec.md")).unwrap();
    assert!(!merged.contains("**FR-008**"), "{merged}");
    assert!(merged.contains("**FR-001**") && merged.contains("**FR-012**"));
}
