---
type: Rust Function
title: merge_into_empty_creates_file
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/vscode.rs#L59-L69
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:67bf00a16a0a78c8fb74f8ba04ccb1155adc672fb50f855dfee4fe0843cd1fa9
x-okf-rs-body-hash: sha256:c1148b426bba3e342f60d4df272ab4fdca3329420a2f009b24e453b14e9e8a26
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

`fn merge_into_empty_creates_file()`

# Calls

- [merge_settings](../../../../functions/src/core/vscode/merge_settings.md)
- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
