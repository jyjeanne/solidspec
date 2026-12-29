---
type: Rust Function
title: render_finalise
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L229-L256
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:c825f0091d7f97a67d66c0e04ff4a61337e842504f3e4e8d9b3c37611e0eb53b
x-okf-rs-body-hash: sha256:60e5e79942fcb8f1f8bca1a46bafdf5f4b849bc9622a2e436162e3b63f4d76e6
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/spcx/cli_command_for
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_finalise(schema_name: &str, phases: &[&ArtifactNode]) -> String`

# Calls

- [cli_command_for](../../../../functions/src/agents/spcx/cli_command_for.md)

# Called by

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
