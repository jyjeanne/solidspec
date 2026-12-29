---
type: Rust Function
title: find_binary
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L653-L683
x-okf-rs-fingerprint: sha256:f3e3388b2d5ea953e03061e6f77b3e1b113ae5acc49c7d3be91d4ea958fec560
x-okf-rs-body-hash: sha256:fd626afaccb4f6dfbee5e98d125b0f71f6182c6a591433823b738467a7bbf782
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/invoker/resolve_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/resolve_npm_shim
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/detect_agents
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn find_binary(name: &str) -> Option<PathBuf>`

# Called by

- [resolve_agent_cli](../../../../functions/src/agents/invoker/resolve_agent_cli.md)
- [resolve_npm_shim](../../../../functions/src/agents/invoker/resolve_npm_shim.md)
- [detect_agents](../../../../functions/src/agents/registry/detect_agents.md)
