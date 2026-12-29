---
type: Rust Function
title: cross_reference_gaps_found
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L648-L653
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d9ae2a6cdcbd7f1ee58b6057600d32bffbcc75f5319fa409199f8572b996c6a4
x-okf-rs-body-hash: sha256:7145b176759519f1091486081abea18e65d00dbe0f20bf43fe638b401b0fd7db
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/check_cross_references
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn cross_reference_gaps_found()`

# Calls

- [parse_spec_content](../../../../../functions/src/core/spec_parser/parse_spec_content.md)
- [check_cross_references](../../../../../functions/src/core/review/checks/check_cross_references.md)
