---
type: Rust Function
title: compliance_footer
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/agents/guardrails.rs#L42-L44
x-okf-rs-fingerprint: sha256:e7a3259aee2d93813ccf42b2b605a75ae60259ad0160bf33f36df3ba1b78b4ed
x-okf-rs-body-hash: sha256:75f149a551542f4a23080ae89484148f38d19c3f70d21ce5830eacf33c39603a
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/guardrails/compliance_footer_contains_both_sections
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/build_phase_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn compliance_footer() -> String`

# Called by

- [compliance_footer_contains_both_sections](../../../../functions/src/agents/guardrails/compliance_footer_contains_both_sections.md)
- [build_phase_prompt](../../../../functions/src/agents/invoker/build_phase_prompt.md)
- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
