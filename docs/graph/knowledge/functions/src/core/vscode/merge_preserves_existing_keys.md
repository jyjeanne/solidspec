---
type: Rust Function
title: merge_preserves_existing_keys
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/vscode.rs#L72-L86
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a0728bd92debe152500d0a0d21961327596629e736d4f436477d05df96a75684
x-okf-rs-body-hash: sha256:eaea5b592f9603593adb45c313a383451791858e9115c2c17e0ef3607d498d69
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

`fn merge_preserves_existing_keys()`

# Calls

- [merge_settings](../../../../functions/src/core/vscode/merge_settings.md)
- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
