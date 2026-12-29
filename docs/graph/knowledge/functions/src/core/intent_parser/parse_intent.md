---
type: Rust Function
title: parse_intent
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L90-L97
x-okf-rs-fingerprint: sha256:af340b06ed43456e281f4f7303b07ce6458168db62cb8f684b3bbb3f60a98ccc
x-okf-rs-body-hash: sha256:c11a3773be75dcd230e3ec165401d6ae115594b0e4784742246c0129a863d614
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/parse_intent_content
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/compute_drift
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/collect_evidence
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/review_intent_alignment
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn parse_intent(path: &Path) -> Result<IntentSpec>`

# Calls

- [parse_intent_content](../../../../functions/src/core/intent_parser/parse_intent_content.md)

# Called by

- [generate](../../../../functions/src/cli/plan/generate.md)
- [compute_drift](../../../../functions/src/core/analyzer/compute_drift.md)
- [collect_evidence](../../../../functions/src/core/evidence/collect_evidence.md)
- [review_intent_alignment](../../../../functions/src/core/review/checks/review_intent_alignment.md)
