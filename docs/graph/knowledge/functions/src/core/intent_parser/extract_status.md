---
type: Rust Function
title: extract_status
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L130-L139
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d1d0db4c5d738f6b88584bb450ec2ff1a156c2ea12e6ac4a1c9cb6d8633b7b52
x-okf-rs-body-hash: sha256:6815e990695cdc802ea1d257148abc2eb53b045999c4b90333cc197105a00848
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/intent_parser/parse_intent_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_status(content: &str) -> IntentStatus`

# Calls

- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)

# Called by

- [parse_intent_content](../../../../functions/src/core/intent_parser/parse_intent_content.md)
