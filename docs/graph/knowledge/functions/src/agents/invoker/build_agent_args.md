---
type: Rust Function
title: build_agent_args
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L350-L368
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a2dda4dc8682ea60a234070cf05e8a4d54c399fdc393912206ad35e78e2824f4
x-okf-rs-body-hash: sha256:c47a9f167d7839297755d75367465116434844a8bcffa463272b03424743986b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/invoker/run_agent_cli
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/run_agent_cli_capture
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn build_agent_args(cmd: &mut Command, agent: &AgentConfig, prompt: &str)`

# Called by

- [run_agent_cli](../../../../functions/src/agents/invoker/run_agent_cli.md)
- [run_agent_cli_capture](../../../../functions/src/agents/invoker/run_agent_cli_capture.md)
