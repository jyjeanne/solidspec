---
type: Rust Function
title: update_intent_status
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/evidence.rs#L140-L160
x-okf-rs-fingerprint: sha256:e0826b853bf5204ae75206e083fcf6c4ccbc200a897d45aaa4248537f586a902
x-okf-rs-body-hash: sha256:86b8b8aa598f05910f903801d9b8eeed3eea037940db289e1abbb04160411804
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/evidence/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/update_intent_status_rewrites_status_line
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/update_intent_status_preserves_trailing_newline
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn update_intent_status(intent_path: &Path, new_status: &IntentStatus) -> Result<()>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [run](../../../../functions/src/cli/evidence/run.md)
- [update_intent_status_rewrites_status_line](../../../../functions/src/core/evidence/update_intent_status_rewrites_status_line.md)
- [update_intent_status_preserves_trailing_newline](../../../../functions/src/core/evidence/update_intent_status_preserves_trailing_newline.md)
