---
type: Rust Function
title: deep_merge_nested_objects
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/vscode.rs#L89-L108
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:4903d0a01b9581eb09f0daba002e15b8021180a2bf4ceeac8b77c4ce7f3047e6
x-okf-rs-body-hash: sha256:34796dd3785b26f7cafdf322bcd7542404719fe662fe7f7bdaa24de28bfc9fe0
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/vscode/merge_settings
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn deep_merge_nested_objects()`

# Calls

- [merge_settings](../../../../functions/src/core/vscode/merge_settings.md)
- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
