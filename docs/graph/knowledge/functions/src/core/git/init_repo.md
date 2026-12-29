---
type: Rust Function
title: init_repo
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L12-L37
x-okf-rs-fingerprint: sha256:08386c9e06f2f80b430979dcef5bbc798c7527beba925764f119a54d8675bab0
x-okf-rs-body-hash: sha256:cc4a462cbbf370c52185a7a8346177a8ddd963ba58ff749c4d2ce292568229c0
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/init_repo_creates_git_dir_and_initial_commit
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/create_branch_and_read_current
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/current_branch_works_from_subdirectory
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn init_repo(path: &Path) -> Result<()>`

# Called by

- [run](../../../../functions/src/cli/init/run.md)
- [init_repo_creates_git_dir_and_initial_commit](../../../../functions/src/core/git/init_repo_creates_git_dir_and_initial_commit.md)
- [create_branch_and_read_current](../../../../functions/src/core/git/create_branch_and_read_current.md)
- [current_branch_works_from_subdirectory](../../../../functions/src/core/git/current_branch_works_from_subdirectory.md)
