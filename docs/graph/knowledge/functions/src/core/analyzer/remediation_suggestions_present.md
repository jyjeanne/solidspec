---
type: Rust Function
title: remediation_suggestions_present
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L746-L759
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5dbd23a9ea0869c5c3aea1b3c05f601666b843d012294932fdba81d4b95f4d80
x-okf-rs-body-hash: sha256:ea3df9a0ce9f16e8964b6bf01569d7d674ef3ca089a57089e7b8bab34a807fdc
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/analyzer/setup_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn remediation_suggestions_present()`

# Calls

- [setup_constitution](../../../../functions/src/core/analyzer/setup_constitution.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
