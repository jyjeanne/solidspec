---
type: Rust Function
title: supports_cli
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L470-L472
x-okf-rs-fingerprint: sha256:82dfd673d2d7a43a178eb922b77043a23e97121ebf3e1bea0c7740225ed41eaa
x-okf-rs-body-hash: sha256:000b6d907f0a71995db0b80c8d25c09149151862717c176a3b31bf1f7609a391
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/resolve_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/supports_cli_false_for_no_binary
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/supports_cli_false_for_unknown
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/retry_agent_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/check_agent_availability
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn supports_cli(agent_id: &str) -> bool`

# Calls

- [resolve_agent_cli](../../../../functions/src/agents/invoker/resolve_agent_cli.md)

# Called by

- [supports_cli_false_for_no_binary](../../../../functions/src/agents/invoker/supports_cli_false_for_no_binary.md)
- [supports_cli_false_for_unknown](../../../../functions/src/agents/invoker/supports_cli_false_for_unknown.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [retry_agent_phase](../../../../functions/src/cli/pipeline/retry_agent_phase.md)
- [check_agent_availability](../../../../functions/src/cli/pipeline/check_agent_availability.md)
