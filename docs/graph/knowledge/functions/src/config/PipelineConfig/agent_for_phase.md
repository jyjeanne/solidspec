---
type: Rust Method
title: agent_for_phase
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L152-L165
x-okf-rs-fingerprint: sha256:22e702db5b280b31b68a680135db3711757c596e0f1812c2ea0e1f0f25815629
x-okf-rs-body-hash: sha256:f9c38ad79ba76d79ee1a6e20f7368f061a5e3f1f999e143aec240e8aa79f07cf
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/check_agent_availability
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn agent_for_phase(&self, phase: &str, default_agent: &str) -> String`

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
- [check_agent_availability](../../../../functions/src/cli/pipeline/check_agent_availability.md)
