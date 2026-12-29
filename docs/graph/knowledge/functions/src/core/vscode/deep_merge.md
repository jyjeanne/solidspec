---
type: Rust Function
title: deep_merge
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/vscode.rs#L34-L50
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6a4ad22b9031e4bf7f0091777e5585b8e9520aad6f45a8304b4dd6c7ee09d501
x-okf-rs-body-hash: sha256:6267b20276b90818dfb1f958e4ae1f29a76a4dfb7d579f95de30ff890a94c775
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/vscode/deep_merge
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/vscode/merge_settings
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/vscode/deep_merge
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn deep_merge(base: Value, overlay: Value) -> Value`

# Calls

- [deep_merge](../../../../functions/src/core/vscode/deep_merge.md)

# Called by

- [merge_settings](../../../../functions/src/core/vscode/merge_settings.md)
- [deep_merge](../../../../functions/src/core/vscode/deep_merge.md)
