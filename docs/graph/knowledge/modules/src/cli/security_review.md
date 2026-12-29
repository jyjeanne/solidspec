---
type: Rust Module
title: security_review
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T18:49:51Z"
x-okf-rs-source: src/cli/security_review.rs#L1-L134
x-okf-rs-fingerprint: sha256:192f7cb555660a0ea4209678bbfb7f36dc2456e607639fe2ea9943454cf3d42e
x-okf-rs-body-hash: sha256:6584b54529511b5ca1f821b581f32c49d7297c964eb3a5095a6845caddb577cd
x-okf-rs-relationships:
  imports:
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-feature-security-review
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-sync-mutex
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/security_review/run.md)
- [init](../../../functions/src/cli/security_review/init.md)
- [fails_outside_project](../../../functions/src/cli/security_review/fails_outside_project.md)
- [fails_when_feature_dir_missing](../../../functions/src/cli/security_review/fails_when_feature_dir_missing.md)
- [writes_report_when_plan_exists](../../../functions/src/cli/security_review/writes_report_when_plan_exists.md)
- [dry_run_does_not_write_file](../../../functions/src/cli/security_review/dry_run_does_not_write_file.md)

# Imports

- `anyhow::{Context, Result}`
- `crate::config`
- `crate::core::{feature, security_review}`
- `super::*`
- `std::sync::Mutex`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
