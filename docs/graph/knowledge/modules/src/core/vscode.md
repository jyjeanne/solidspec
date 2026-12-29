---
type: Rust Module
title: vscode
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/vscode.rs#L1-L141
x-okf-rs-fingerprint: sha256:5e3f33c62a50cbc69d5d37752da9088dfe275a5bb6aac83df346789af9f851a2
x-okf-rs-body-hash: sha256:a4126365697155f553ab7b4e55ac1aabf7849d70a824ef0a6a525297e0fd1036
x-okf-rs-relationships:
  imports:
  - target: external/std-path-path
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/serde-json-value
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  - target: external/serde-json-json
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [merge_settings](../../../functions/src/core/vscode/merge_settings.md)
- [deep_merge](../../../functions/src/core/vscode/deep_merge.md)
- [merge_into_empty_creates_file](../../../functions/src/core/vscode/merge_into_empty_creates_file.md)
- [merge_preserves_existing_keys](../../../functions/src/core/vscode/merge_preserves_existing_keys.md)
- [deep_merge_nested_objects](../../../functions/src/core/vscode/deep_merge_nested_objects.md)
- [arrays_replaced_not_merged](../../../functions/src/core/vscode/arrays_replaced_not_merged.md)
- [non_json_existing_file_errors](../../../functions/src/core/vscode/non_json_existing_file_errors.md)

# Imports

- `std::path::Path`
- `anyhow::Result`
- `serde_json::Value`
- `super::*`
- `serde_json::json`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
