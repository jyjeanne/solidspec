---
type: Rust Function
title: validation_should_fail
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L162-L164
x-okf-rs-fingerprint: sha256:6c5483d1c4b903c1a1664ab14e24a55e9558c52b6db0cf123100e4c4b1ddb5a9
x-okf-rs-body-hash: sha256:d15401ab8adbee3d88f666cff745b22edf1c4c3ae2cc558a3af01218da5cdb82
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/okf/validate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/validate_reports_no_issues_for_a_freshly_generated_bundle
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn validation_should_fail(report: &okf_validator::ValidationReport, ci: bool) -> bool`

# Called by

- [validate](../../../../functions/src/cli/okf/validate.md)
- [validate_reports_no_issues_for_a_freshly_generated_bundle](../../../../functions/src/core/okf/validate_reports_no_issues_for_a_freshly_generated_bundle.md)
