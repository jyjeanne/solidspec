---
type: Rust Function
title: create_branch
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L39-L63
x-okf-rs-fingerprint: sha256:fbd469f25e0ef077928bd8bf2fa5ec3ad60f8f9100317aaabf892f68aa3d8259
x-okf-rs-body-hash: sha256:4b7fc903b36d9915603cc8f780a0a2044f71901e2105ef07b6ac1731835c4361
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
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

`pub fn create_branch(repo_path: &Path, branch_name: &str) -> Result<()>`

# Called by

- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [create_branch_and_read_current](../../../../functions/src/core/git/create_branch_and_read_current.md)
- [current_branch_works_from_subdirectory](../../../../functions/src/core/git/current_branch_works_from_subdirectory.md)
