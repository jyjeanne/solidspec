---
type: Rust Function
title: status_as_str_roundtrip
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L309-L319
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d495ec554da45a445ebd08d9f745526f1f4292e11f6356241510170f912e449f
x-okf-rs-body-hash: sha256:c57806db72d8a51b5e0aa4067f4de950115112c441eb899e953d0c11290e4112
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn status_as_str_roundtrip()`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
