---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/review.rs#L6-L50
x-okf-rs-fingerprint: sha256:27cd94243c8dd0ce893b7dcfd34d4b8d071c4d5a32e78276ef45a865b6b974d8
x-okf-rs-body-hash: sha256:5aad877492b50bc4d9528a0ce353ee9bdbcddfff27822dd8b8eb0435c99b3199
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/report/format_review_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [preflight_review](../../../../functions/src/core/review/preflight_review.md)
- [format_review_report](../../../../functions/src/core/review/report/format_review_report.md)
