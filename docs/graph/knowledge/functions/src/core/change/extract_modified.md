---
type: Rust Function
title: extract_modified
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L143-L177
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e69951f25fd33977613a6c70e8f116d90af40c85d8146061bf26c093822d457d
x-okf-rs-body-hash: sha256:f82178218df29dcf5ddb9ba87f8317b87808e4b0b282fbb04eee9ebdfb5f607e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/change/parse_delta_spec
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_modified(content: &str) -> Vec<DeltaModification>`

# Called by

- [parse_delta_spec](../../../../functions/src/core/change/parse_delta_spec.md)
