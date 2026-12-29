---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T18:49:51Z"
x-okf-rs-source: src/cli/security_review.rs#L6-L52
x-okf-rs-fingerprint: sha256:3cd5da80adc90923612fd510616b541fc4b6efe9954b65e66d66d0c9cfadb4b4
x-okf-rs-body-hash: sha256:97481c7372dc92831fc37408a92cef23e7cb8f731cedbdb37a1bdbf8e991b22e
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/run_security_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/format_security_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, dry_run: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
- [format_security_review](../../../../functions/src/core/security_review/format_security_review.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
