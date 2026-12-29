---
type: Rust Function
title: wait_with_timeout
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L372-L391
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:05a62b81690dadb4f6228ce5966d98cfaed3ff088c37b90884653f4c0ad98cf9
x-okf-rs-body-hash: sha256:0de98d86b5c016085d088958af81539709d031e82a9ac9a771434b20c8faa3fd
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

`fn wait_with_timeout( mut child: std::process::Child, agent_name: &str, timeout_secs: u64, ) -> Result<std::process::ExitStatus>`

# Called by

- [run_agent_cli](../../../../functions/src/agents/invoker/run_agent_cli.md)
- [run_agent_cli_capture](../../../../functions/src/agents/invoker/run_agent_cli_capture.md)
