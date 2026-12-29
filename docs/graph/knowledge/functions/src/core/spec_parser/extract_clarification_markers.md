---
type: Rust Function
title: extract_clarification_markers
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/spec_parser.rs#L119-L135
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5a14bea458497a326aedf927697b298e766af2821e7365259e89f4102816287d
x-okf-rs-body-hash: sha256:7885b366bc1301f3cf0e9f8a083a5111affe785b6034eb15239f4226fe26f6a3
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_clarification_markers(content: &str) -> Vec<ClarificationMarker>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [parse_spec_content](../../../../functions/src/core/spec_parser/parse_spec_content.md)
