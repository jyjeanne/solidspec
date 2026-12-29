---
type: Rust Function
title: check_placeholders
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L62-L80
x-okf-rs-fingerprint: sha256:76e029e1f753425b0abd5e4c1f587b20248c952d63da0d66cbe8a870071476dc
x-okf-rs-body-hash: sha256:444316972d8b1fa33d1f2a4c48a455c023ef9abe78f4aafb4821647fb337da4a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/placeholder_detection
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_placeholders(content: &str, file_name: &str) -> Vec<ReviewFinding>`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
- [placeholder_detection](../../../../../functions/src/core/review/checks/placeholder_detection.md)
