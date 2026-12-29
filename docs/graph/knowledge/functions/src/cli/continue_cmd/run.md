---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T22:53:43Z"
x-okf-rs-source: src/cli/continue_cmd.rs#L14-L20
x-okf-rs-fingerprint: sha256:3e21dd1a923ae60717d5628872b078d62047eca88171b33cf1e4ccdc75993601
x-okf-rs-body-hash: sha256:c7911dc1e2530e94f739f0d532aa79e4a90fe68b2d4f29c1f9120a7e32e2a093
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/project_default_schema
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, no_agent: bool) -> Result<()>`

# Calls

- [project_default_schema](../../../../functions/src/config/project_default_schema.md)
