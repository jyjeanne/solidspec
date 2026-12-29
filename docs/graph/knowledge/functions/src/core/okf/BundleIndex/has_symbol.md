---
type: Rust Method
title: has_symbol
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L207-L209
x-okf-rs-fingerprint: sha256:f9814166e8cda39855f8c15d73d91ed09f7a276060b3570f5abd199e5c6694c1
x-okf-rs-body-hash: sha256:f394d7cfb82e9819548402e4d9cc5e630703a6bd05169abbeedf696b91a10a38
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/analyzer/structural_cross_check
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/bundle_index_knows_generated_files_and_symbols
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn has_symbol(&self, name: &str) -> bool`

# Called by

- [structural_cross_check](../../../../../functions/src/core/analyzer/structural_cross_check.md)
- [bundle_index_knows_generated_files_and_symbols](../../../../../functions/src/core/okf/bundle_index_knows_generated_files_and_symbols.md)
- [refresh_if_present_regenerates_an_existing_bundle_in_place](../../../../../functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place.md)
- [deleted_symbols_kept_without_git_history_are_reported_and_prunable](../../../../../functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable.md)
