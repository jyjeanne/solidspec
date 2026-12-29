---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T22:53:43Z"
x-okf-rs-source: src/cli/go.rs#L14-L29
x-okf-rs-fingerprint: sha256:112e2d5e4cc004930785ad90f182fb6cc09b57eeafb69fb554c47e1e56ae1a10
x-okf-rs-body-hash: sha256:da30b4391d701c4d11146c5f474917d74b7230480f659170e145587391841c39
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/project_default_schema
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(description: &str, no_agent: bool) -> Result<()>`

# Calls

- [project_default_schema](../../../../functions/src/config/project_default_schema.md)
