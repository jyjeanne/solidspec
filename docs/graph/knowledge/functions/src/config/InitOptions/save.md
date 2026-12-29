---
type: Rust Method
title: save
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L371-L379
x-okf-rs-fingerprint: sha256:a9256439fd2d30fc46a999cb58ca04e911c508ab7a05dd51267b1fef829ee7de
x-okf-rs-body-hash: sha256:9ef1719019ee20ad04e5103f610deac4364a6d79cebdee8ebbed4e215f665335
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn save(&self, path: &Path) -> Result<()>`

# Called by

- [run](../../../../functions/src/cli/init/run.md)
