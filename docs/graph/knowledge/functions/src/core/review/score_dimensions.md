---
type: Rust Function
title: score_dimensions
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review.rs#L215-L251
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:34fc39c9af7ae87f5a7fc4037e5a5a2f11f9ed0792c0a6e85fd97860bd60da6a
x-okf-rs-body-hash: sha256:b554dcd7f8795c5086beabeb831ea59e66e86bfe551bb69c5143238d0623d502
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/scoring_penalizes_critical_findings
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn score_dimensions(findings: &[ReviewFinding]) -> Vec<DimensionScore>`

# Called by

- [preflight_review](../../../../functions/src/core/review/preflight_review.md)
- [scoring_penalizes_critical_findings](../../../../functions/src/core/review/scoring_penalizes_critical_findings.md)
