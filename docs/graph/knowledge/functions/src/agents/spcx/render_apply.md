---
type: Rust Function
title: render_apply
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L186-L227
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8627907e67cff1dc96482e11f828bb74f418574ad88e4eb3f0a370e6858864bb
x-okf-rs-body-hash: sha256:2635a05c7cb0f16f784800b8b3abd06a551b2bd09f9510ca36882cebd512b6f5
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_apply(short: &str, phases: &[&ArtifactNode], nothing_after: bool) -> String`

# Called by

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
