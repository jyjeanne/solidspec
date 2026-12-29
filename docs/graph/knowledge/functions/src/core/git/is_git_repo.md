---
type: Rust Function
title: is_git_repo
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L8-L10
x-okf-rs-fingerprint: sha256:1e08376d2150059d6d2578bead96346a05fb646b7233c71d0d94cc1270739ccb
x-okf-rs-body-hash: sha256:7879d50869947ff17070d7ef13e117ed864a001e522fee30e684899088bcd568
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/check/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/is_git_repo_false_for_plain_dir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/init_repo_creates_git_dir_and_initial_commit
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_git_repo(path: &Path) -> bool`

# Called by

- [run](../../../../functions/src/cli/check/run.md)
- [run](../../../../functions/src/cli/init/run.md)
- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [is_git_repo_false_for_plain_dir](../../../../functions/src/core/git/is_git_repo_false_for_plain_dir.md)
- [init_repo_creates_git_dir_and_initial_commit](../../../../functions/src/core/git/init_repo_creates_git_dir_and_initial_commit.md)
