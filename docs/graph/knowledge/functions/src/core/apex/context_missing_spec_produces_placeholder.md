---
type: Rust Function
title: context_missing_spec_produces_placeholder
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L674-L681
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d6e534dd42633d7cee085a41b03d02821480993e5b3f3a95b29c8f5d5321e2fe
x-okf-rs-body-hash: sha256:9b8f397c94f20aedaea06127d5d2e87e4a752665b1a3e489282cebb643256c23
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/write_plan
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/write_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn context_missing_spec_produces_placeholder()`

# Calls

- [write_plan](../../../../functions/src/core/apex/write_plan.md)
- [write_tasks](../../../../functions/src/core/apex/write_tasks.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
