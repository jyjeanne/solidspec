---
type: Rust Function
title: write_scaffold
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/cli/plan.rs#L32-L40
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:84153f09c14849f2907007abe4a9d84762c607ed8fd3e53f8afb8a9f55784f52
x-okf-rs-body-hash: sha256:fb28c283b55ef29b850a0da26e731c792658793b90d39934d00e805aee0353ae
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_scaffold(path: &std::path::Path, content: &str, force: bool, label: &str) -> Result<()>`

# Called by

- [generate](../../../../functions/src/cli/plan/generate.md)
