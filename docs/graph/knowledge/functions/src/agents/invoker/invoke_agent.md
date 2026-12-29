---
type: Rust Function
title: invoke_agent
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L218-L239
x-okf-rs-fingerprint: sha256:929441e822f0bcfb0300316442182adacd1bcbab1b15f8eed227a6dde206a25d
x-okf-rs-body-hash: sha256:f2f2f7cb02016ec3bf9c75353c978583f0032b29f61b5da8cf96490270c25f1d
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/resolve_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/build_phase_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/run_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/invoke_unknown_agent_returns_not_available
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/invoke_no_cli_agent_returns_not_available
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/invoke_or_handoff
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn invoke_agent( agent_id: &str, phase: &str, feature_dir_name: &str, project_root: &Path, description: Option<&str>, project_context: Option<&str>, ) -> InvokeResult`

# Calls

- [resolve_agent_cli](../../../../functions/src/agents/invoker/resolve_agent_cli.md)
- [build_phase_prompt](../../../../functions/src/agents/invoker/build_phase_prompt.md)
- [run_agent_cli](../../../../functions/src/agents/invoker/run_agent_cli.md)

# Called by

- [invoke_unknown_agent_returns_not_available](../../../../functions/src/agents/invoker/invoke_unknown_agent_returns_not_available.md)
- [invoke_no_cli_agent_returns_not_available](../../../../functions/src/agents/invoker/invoke_no_cli_agent_returns_not_available.md)
- [invoke_or_handoff](../../../../functions/src/cli/pipeline/invoke_or_handoff.md)
