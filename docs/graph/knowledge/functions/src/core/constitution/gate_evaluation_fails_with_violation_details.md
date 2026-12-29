---
type: Rust Function
title: gate_evaluation_fails_with_violation_details
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/constitution.rs#L264-L271
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8911d8019841ab76d651c717b7ba55676e2fd1a0eebdebdc856728918b51be9f
x-okf-rs-body-hash: sha256:9907b094cbb730ea5f5028220364404a6c212a34bf487703185fdd69d9d98995
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/constitution/parse_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/check_plan_compliance
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn gate_evaluation_fails_with_violation_details()`

# Calls

- [parse_constitution](../../../../functions/src/core/constitution/parse_constitution.md)
- [check_plan_compliance](../../../../functions/src/core/constitution/check_plan_compliance.md)
