---
type: Rust Function
title: current_branch
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L65-L71
x-okf-rs-fingerprint: sha256:b15df37842f71d3db69fa5c37a24ec67c5da87f1efeac378dc286a7f0c0bf68f
x-okf-rs-body-hash: sha256:27575b21b76cac361849191045379e42249c69a734cc381ebd4004f572e7cde2
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/create_branch_and_read_current
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/current_branch_returns_none_for_non_git
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/current_branch_works_from_subdirectory
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn current_branch(repo_path: &Path) -> Option<String>`

# Called by

- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [create_branch_and_read_current](../../../../functions/src/core/git/create_branch_and_read_current.md)
- [current_branch_returns_none_for_non_git](../../../../functions/src/core/git/current_branch_returns_none_for_non_git.md)
- [current_branch_works_from_subdirectory](../../../../functions/src/core/git/current_branch_works_from_subdirectory.md)
