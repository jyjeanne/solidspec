---
type: Rust Function
title: create_branch_and_read_current
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/core/git.rs#L108-L117
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5c55c7089edf3fcf0b6afce10502ecf03913bea8cdf58ac79030ab97228c7ff4
x-okf-rs-body-hash: sha256:92100121c21f304ca786843374220637e2c48a8800e0470c8f51df71f44f7237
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

`fn create_branch_and_read_current()`

# Calls

- [init_repo](../../../../functions/src/core/git/init_repo.md)
- [create_branch](../../../../functions/src/core/git/create_branch.md)
- [current_branch](../../../../functions/src/core/git/current_branch.md)
