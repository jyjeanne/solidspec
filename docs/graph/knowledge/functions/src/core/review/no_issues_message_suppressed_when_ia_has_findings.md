---
type: Rust Function
title: no_issues_message_suppressed_when_ia_has_findings
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review.rs#L487-L506
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:ef0a02c007e488f4022c262c20ca228a119a3416cb54cccd58c6e5f8f68444b4
x-okf-rs-body-hash: sha256:2a19670f702648fe457e6cd9df091dfee06319f2754c42a8ee9b986b69e8246c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/report/format_review_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn no_issues_message_suppressed_when_ia_has_findings()`

# Calls

- [preflight_review](../../../../functions/src/core/review/preflight_review.md)
- [format_review_report](../../../../functions/src/core/review/report/format_review_report.md)
