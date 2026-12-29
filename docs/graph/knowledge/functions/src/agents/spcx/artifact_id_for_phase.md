---
type: Rust Function
title: artifact_id_for_phase
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L63-L65
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:55a12d42134c3f7c01ea60ba8ed321959f5fdff54de8be1e48e13990d66d0d74
x-okf-rs-body-hash: sha256:dba6c040ea1ef2b24b86e6b1e3f231df7e1ce8e1c13800cdd031ef71103b7be3
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn artifact_id_for_phase(phase: &str) -> &str`

# Called by

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
