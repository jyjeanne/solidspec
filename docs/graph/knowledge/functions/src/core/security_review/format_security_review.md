---
type: Rust Function
title: format_security_review
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L216-L284
x-okf-rs-fingerprint: sha256:c732b0b8d58d60529957caaaa1ee970d5a5578d61a3633d7110e2fbe43465f96
x-okf-rs-body-hash: sha256:a4a0bab57a9695c1da0ce584d19fbe64c2936731e77466ce5f099c1cdc562281
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/security_review/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/format_report_renders_markdown_with_severity_sections
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/format_report_clean_says_no_concerns_detected
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_security_review(report: &SecurityReviewReport) -> String`

# Called by

- [run](../../../../functions/src/cli/security_review/run.md)
- [format_report_renders_markdown_with_severity_sections](../../../../functions/src/core/security_review/format_report_renders_markdown_with_severity_sections.md)
- [format_report_clean_says_no_concerns_detected](../../../../functions/src/core/security_review/format_report_clean_says_no_concerns_detected.md)
