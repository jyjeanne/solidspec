---
type: Rust Function
title: gate_evaluation_passes_when_no_violations
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/constitution.rs#L256-L261
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9561c1043c9591fb83fc6ce3fd19d1056a4e0de76d03b4d007b83bc279f4f5d2
x-okf-rs-body-hash: sha256:478d7020b58f01337a67ce83d1272baa02dfe303816586d57932fe54220ac08a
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

`fn gate_evaluation_passes_when_no_violations()`

# Calls

- [parse_constitution](../../../../functions/src/core/constitution/parse_constitution.md)
- [check_plan_compliance](../../../../functions/src/core/constitution/check_plan_compliance.md)
