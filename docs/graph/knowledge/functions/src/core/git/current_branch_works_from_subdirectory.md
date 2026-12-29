---
type: Rust Function
title: current_branch_works_from_subdirectory
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L126-L142
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e0ba2518e809d0e1799e8bddabe4c6aefa693764d9820605c6fc2de858fddc25
x-okf-rs-body-hash: sha256:6613feaba08ecadaeb42c35f673da3ceaeaca61a048b12eb5c4c15adbcc60830
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/git/init_repo
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/create_branch
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/current_branch
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn current_branch_works_from_subdirectory()`

# Calls

- [init_repo](../../../../functions/src/core/git/init_repo.md)
- [create_branch](../../../../functions/src/core/git/create_branch.md)
- [current_branch](../../../../functions/src/core/git/current_branch.md)
