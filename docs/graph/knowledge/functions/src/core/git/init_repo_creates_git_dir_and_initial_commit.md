---
type: Rust Function
title: init_repo_creates_git_dir_and_initial_commit
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L85-L105
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9e2f6446a0c48880798ca2da4f96e9ff10af9699b442761afb0bf77f82a5c2c7
x-okf-rs-body-hash: sha256:81aa4566b1750142038c9e22a461ce2827da6abf557236f7f6097a257334fe1a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/git/init_repo
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/is_git_repo
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn init_repo_creates_git_dir_and_initial_commit()`

# Calls

- [init_repo](../../../../functions/src/core/git/init_repo.md)
- [is_git_repo](../../../../functions/src/core/git/is_git_repo.md)
