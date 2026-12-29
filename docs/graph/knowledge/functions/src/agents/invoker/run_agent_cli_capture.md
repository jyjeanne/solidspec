---
type: Rust Function
title: run_agent_cli_capture
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L398-L443
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:ddc02444436aef3fb5012c1677775b9b7b91533ccec2f28773ff709a08c36e6a
x-okf-rs-body-hash: sha256:9ce120181e7b7c7cbbd2ff7750a26d94d0200b27200ad0fc149c5fa4f0bf0da1
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/agent_command
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/build_agent_args
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/wait_with_timeout
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/invoke_agent_with_prompt
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn run_agent_cli_capture( agent: &AgentConfig, binary_path: &Path, prompt: &str, working_dir: &Path, timeout_secs: u64, ) -> Result<String>`

# Calls

- [agent_command](../../../../functions/src/agents/invoker/agent_command.md)
- [build_agent_args](../../../../functions/src/agents/invoker/build_agent_args.md)
- [wait_with_timeout](../../../../functions/src/agents/invoker/wait_with_timeout.md)

# Called by

- [invoke_agent_with_prompt](../../../../functions/src/agents/invoker/invoke_agent_with_prompt.md)
