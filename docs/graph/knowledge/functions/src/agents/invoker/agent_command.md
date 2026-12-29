---
type: Rust Function
title: agent_command
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L246-L255
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5cb9fd7b556b315eaf2bb4454f24fd2e8d6f2d355f0ca902955700348447084f
x-okf-rs-body-hash: sha256:4a5b2577ac86f5e6c93b759b5b3278a139bc70ad471a354a3746086662763636
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/resolve_npm_shim
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/run_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/run_agent_cli_capture
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn agent_command(binary_path: &Path) -> Command`

# Calls

- [resolve_npm_shim](../../../../functions/src/agents/invoker/resolve_npm_shim.md)

# Called by

- [run_agent_cli](../../../../functions/src/agents/invoker/run_agent_cli.md)
- [run_agent_cli_capture](../../../../functions/src/agents/invoker/run_agent_cli_capture.md)
