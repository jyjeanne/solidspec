---
type: Rust Function
title: persona_prompt
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/agents/personas.rs#L166-L179
x-okf-rs-fingerprint: sha256:a8df599f5312a99fbb648aa617110acde560bcd8a4a65313dfc93d0db2b1deac
x-okf-rs-body-hash: sha256:cf7a3687bab62ea57cb01ce73d523b9c20b7b21c4bba0e2539f1250afb8037f8
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/personas/persona_for_phase
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/build_phase_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/personas/persona_prompts_are_nonempty
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn persona_prompt(phase: &str) -> String`

# Calls

- [persona_for_phase](../../../../functions/src/agents/personas/persona_for_phase.md)

# Called by

- [build_phase_prompt](../../../../functions/src/agents/invoker/build_phase_prompt.md)
- [persona_prompts_are_nonempty](../../../../functions/src/agents/personas/persona_prompts_are_nonempty.md)
