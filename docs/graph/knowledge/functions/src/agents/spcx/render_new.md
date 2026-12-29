---
type: Rust Function
title: render_new
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L154-L184
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5cd055cb36ccf01daa8240cf0dbd01cb53f8db6a46eb44390b464d0c59c17714
x-okf-rs-body-hash: sha256:68076beddca6e6e91d459398fd23ea150661581d90e01929faceda9f80bb16a7
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/cli_command_for
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_new(schema_name: &str, short: &str, phases: &[&ArtifactNode]) -> String`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [cli_command_for](../../../../functions/src/agents/spcx/cli_command_for.md)

# Called by

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
