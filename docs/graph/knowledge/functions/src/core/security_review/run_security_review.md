---
type: Rust Function
title: run_security_review
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L170-L213
x-okf-rs-fingerprint: sha256:e00c869522a92f167e7d9aff985005dded012172d97491b10aaf4e01d701b161
x-okf-rs-body-hash: sha256:75bffc1539e1d04ecc652635c8e7d00ddfcfb3607546843844bbb2c77058da00
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/security_review/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/missing_plan_returns_error
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/clean_plan_with_no_sensitive_topics_has_no_findings
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/auth_without_mitigation_raises_high_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/auth_with_documented_mitigation_has_no_authn_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/sql_without_parameterization_raises_critical_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/payment_data_without_encryption_raises_critical_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/sql_with_documented_parameterization_has_no_injection_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/sqlite_mention_alone_does_not_trigger_injection_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/tokenized_payment_data_has_no_cryptographic_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/structured_logging_documented_has_no_logging_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/spec_missing_is_tolerated_plan_only_still_runs
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run_security_review(feature_dir: &Path) -> Result<SecurityReviewReport>`

# Called by

- [run](../../../../functions/src/cli/security_review/run.md)
- [missing_plan_returns_error](../../../../functions/src/core/security_review/missing_plan_returns_error.md)
- [clean_plan_with_no_sensitive_topics_has_no_findings](../../../../functions/src/core/security_review/clean_plan_with_no_sensitive_topics_has_no_findings.md)
- [auth_without_mitigation_raises_high_finding](../../../../functions/src/core/security_review/auth_without_mitigation_raises_high_finding.md)
- [auth_with_documented_mitigation_has_no_authn_finding](../../../../functions/src/core/security_review/auth_with_documented_mitigation_has_no_authn_finding.md)
- [sql_without_parameterization_raises_critical_finding](../../../../functions/src/core/security_review/sql_without_parameterization_raises_critical_finding.md)
- [payment_data_without_encryption_raises_critical_finding](../../../../functions/src/core/security_review/payment_data_without_encryption_raises_critical_finding.md)
- [sql_with_documented_parameterization_has_no_injection_finding](../../../../functions/src/core/security_review/sql_with_documented_parameterization_has_no_injection_finding.md)
- [sqlite_mention_alone_does_not_trigger_injection_finding](../../../../functions/src/core/security_review/sqlite_mention_alone_does_not_trigger_injection_finding.md)
- [tokenized_payment_data_has_no_cryptographic_finding](../../../../functions/src/core/security_review/tokenized_payment_data_has_no_cryptographic_finding.md)
- [structured_logging_documented_has_no_logging_finding](../../../../functions/src/core/security_review/structured_logging_documented_has_no_logging_finding.md)
- [spec_missing_is_tolerated_plan_only_still_runs](../../../../functions/src/core/security_review/spec_missing_is_tolerated_plan_only_still_runs.md)
