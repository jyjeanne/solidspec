---
type: Rust Function
title: deleted_symbols_kept_without_git_history_are_reported_and_prunable
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L330-L352
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:49f105ace750c55f696336e54d7f4a9aec5b03db7786c3f9fa163fa3247edded
x-okf-rs-body-hash: sha256:b6dbf0593a7ae80126c6c5dd6fbcba0ea741d563522d446112d03b9fd56a5d61
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/generate_with
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/BundleIndex/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/BundleIndex/has_symbol
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn deleted_symbols_kept_without_git_history_are_reported_and_prunable()`

# Calls

- [generate_with](../../../../functions/src/core/okf/generate_with.md)
- [load](../../../../functions/src/core/okf/BundleIndex/load.md)
- [has_symbol](../../../../functions/src/core/okf/BundleIndex/has_symbol.md)
