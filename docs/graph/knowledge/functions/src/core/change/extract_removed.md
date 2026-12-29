---
type: Rust Function
title: extract_removed
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L179-L203
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e76fc1ae9dd620d8b365ab4888a3c0b55f06ce3d107d5a78c4f4dcd9aea9555e
x-okf-rs-body-hash: sha256:16c367f05b5eb4317712d89eba08b6050210640fda9578733cdf12f343a06429
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/change/parse_delta_spec
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_removed(content: &str) -> Vec<String>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [parse_delta_spec](../../../../functions/src/core/change/parse_delta_spec.md)
