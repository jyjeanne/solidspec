---
type: Rust Function
title: validate_reports_no_issues_for_a_freshly_generated_bundle
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L376-L389
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:352b4611c36c304b388bd2796eb365916059e242e5a5edfdbb9d227153171599
x-okf-rs-body-hash: sha256:122787cf1509ec92ad325c188beae390ad1075f05bb4c575e54ba4a21745e528
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/write_sample_project
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/validation_should_fail
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn validate_reports_no_issues_for_a_freshly_generated_bundle()`

# Calls

- [write_sample_project](../../../../functions/src/core/okf/write_sample_project.md)
- [validation_should_fail](../../../../functions/src/core/okf/validation_should_fail.md)
