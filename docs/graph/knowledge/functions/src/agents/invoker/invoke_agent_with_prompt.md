---
type: Rust Function
title: invoke_agent_with_prompt
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L450-L467
x-okf-rs-fingerprint: sha256:1b1386f65eb0ffbbd71fd9bba18ece39cf5f87e95067a48fe79ec031c40e9911
x-okf-rs-body-hash: sha256:b0892c40497f87b2cc3fb24b1b8b8ea98861621203c8f7d40a5f7e4d615aa24f
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/resolve_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/run_agent_cli_capture
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/invoke_agent_with_prompt_unknown_agent_returns_not_available
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/invoke_agent_with_prompt_no_cli_agent_returns_not_available
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/run_lane_with_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn invoke_agent_with_prompt( agent_id: &str, prompt: &str, project_root: &Path, timeout_secs: u64, ) -> InvokeResult`

# Calls

- [resolve_agent_cli](../../../../functions/src/agents/invoker/resolve_agent_cli.md)
- [run_agent_cli_capture](../../../../functions/src/agents/invoker/run_agent_cli_capture.md)

# Called by

- [invoke_agent_with_prompt_unknown_agent_returns_not_available](../../../../functions/src/agents/invoker/invoke_agent_with_prompt_unknown_agent_returns_not_available.md)
- [invoke_agent_with_prompt_no_cli_agent_returns_not_available](../../../../functions/src/agents/invoker/invoke_agent_with_prompt_no_cli_agent_returns_not_available.md)
- [run_lane_with_agent](../../../../functions/src/core/fan_out/run_lane_with_agent.md)
