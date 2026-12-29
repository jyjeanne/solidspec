---
type: Rust Function
title: persona_for_phase
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/agents/personas.rs#L14-L27
x-okf-rs-fingerprint: sha256:108ba8dc02852e04f7510b520cb35bfd5020bb74c3343c4358adea9925b87954
x-okf-rs-body-hash: sha256:fb0d9f98f1bf3c20fcdf53f43b97166e30ac4196bb69866a14060cc1deb61082
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/personas/persona_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/personas/all_phases_have_personas
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/personas/unknown_phase_returns_default
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/personas/review_persona_is_adversarial
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/personas/implement_persona_emphasizes_incremental
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/personas/security_review_persona_is_owasp_focused
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn persona_for_phase(phase: &str) -> &'static Persona`

# Called by

- [persona_prompt](../../../../functions/src/agents/personas/persona_prompt.md)
- [all_phases_have_personas](../../../../functions/src/agents/personas/all_phases_have_personas.md)
- [unknown_phase_returns_default](../../../../functions/src/agents/personas/unknown_phase_returns_default.md)
- [review_persona_is_adversarial](../../../../functions/src/agents/personas/review_persona_is_adversarial.md)
- [implement_persona_emphasizes_incremental](../../../../functions/src/agents/personas/implement_persona_emphasizes_incremental.md)
- [security_review_persona_is_owasp_focused](../../../../functions/src/agents/personas/security_review_persona_is_owasp_focused.md)
