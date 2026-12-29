---
type: Rust Function
title: extract_list_items
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L165-L188
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d29968bac9b6bff7a11a5ed17e5fb3cf46a37625cfd8838b03e54ad3e0ce1d43
x-okf-rs-body-hash: sha256:b6a4a397eaaefdc29c5d636ecbb14c4656bf74accc4326f939c98b8a119d9381
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/intent_parser/parse_intent_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_list_items(content: &str, section: &str) -> Vec<String>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [parse_intent_content](../../../../functions/src/core/intent_parser/parse_intent_content.md)
