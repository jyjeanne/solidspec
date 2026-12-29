---
type: Rust Method
title: has_file
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L202-L204
x-okf-rs-fingerprint: sha256:e03532fe131fc9e6dc06636687de12a63a71e709cfde4effb38e00f7bb484ef3
x-okf-rs-body-hash: sha256:4f99303590e829e3ce51035c717b87a576b8d2005a690fd00c370642ab30d1a2
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/analyzer/structural_cross_check
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/bundle_index_knows_generated_files_and_symbols
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn has_file(&self, path: &str) -> bool`

# Called by

- [structural_cross_check](../../../../../functions/src/core/analyzer/structural_cross_check.md)
- [bundle_index_knows_generated_files_and_symbols](../../../../../functions/src/core/okf/bundle_index_knows_generated_files_and_symbols.md)
