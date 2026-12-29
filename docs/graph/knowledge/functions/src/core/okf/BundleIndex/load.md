---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L184-L198
x-okf-rs-fingerprint: sha256:a9e6ee949889d9fe5b6b5ed3907eedce9a4b7db2cbe0c118d376e60cc53f0d31
x-okf-rs-body-hash: sha256:a24b2decf4b57de9a7daabf369fb5e53b9d2a7abceae8404e991e77181eab19b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/analyzer/structural_cross_check
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/bundle_index_knows_generated_files_and_symbols
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/bundle_index_load_returns_none_when_bundle_missing
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(bundle_dir: &Path) -> Result<Option<Self>>`

# Called by

- [structural_cross_check](../../../../../functions/src/core/analyzer/structural_cross_check.md)
- [bundle_index_knows_generated_files_and_symbols](../../../../../functions/src/core/okf/bundle_index_knows_generated_files_and_symbols.md)
- [refresh_if_present_regenerates_an_existing_bundle_in_place](../../../../../functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place.md)
- [deleted_symbols_kept_without_git_history_are_reported_and_prunable](../../../../../functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable.md)
- [bundle_index_load_returns_none_when_bundle_missing](../../../../../functions/src/core/okf/bundle_index_load_returns_none_when_bundle_missing.md)
