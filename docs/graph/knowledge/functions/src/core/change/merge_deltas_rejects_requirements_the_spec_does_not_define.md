---
type: Rust Function
title: merge_deltas_rejects_requirements_the_spec_does_not_define
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L556-L565
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:3a8b58b19b2eeda385b3b4b4a5158f10bf5cd308aaca7c02ba88b75a81a14a73
x-okf-rs-body-hash: sha256:7d99c1ab019567a28d6a15f8b72334de46eab0e834877d3bae34be02b3aafbc6
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/parse_delta_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn merge_deltas_rejects_requirements_the_spec_does_not_define()`

# Calls

- [parse_delta_spec](../../../../functions/src/core/change/parse_delta_spec.md)
- [merge_deltas](../../../../functions/src/core/change/merge_deltas.md)
