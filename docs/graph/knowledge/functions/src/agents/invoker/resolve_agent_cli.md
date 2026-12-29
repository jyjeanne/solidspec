---
type: Rust Function
title: resolve_agent_cli
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L196-L212
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b31b976e74a6076b1bd8915e43361beeac78b1e0d13b21da53f80f2316326742
x-okf-rs-body-hash: sha256:97cd6ec6f251e99740f7a7d94f18da81a6e5a7c8b5e0f21e535c75bb9f385f9f
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/find_binary
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/invoke_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/invoke_agent_with_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/supports_cli
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn resolve_agent_cli(agent_id: &str) -> Result<(&'static AgentConfig, PathBuf), String>`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [find_binary](../../../../functions/src/agents/registry/find_binary.md)

# Called by

- [invoke_agent](../../../../functions/src/agents/invoker/invoke_agent.md)
- [invoke_agent_with_prompt](../../../../functions/src/agents/invoker/invoke_agent_with_prompt.md)
- [supports_cli](../../../../functions/src/agents/invoker/supports_cli.md)
