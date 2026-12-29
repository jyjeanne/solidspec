---
type: Rust Function
title: run_agent_cli
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L314-L345
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:25ea7046a7344c047a668d911bc95aa8135e9de105ad2e90a27e47c45c349034
x-okf-rs-body-hash: sha256:a91bef63028fbb0174aa4d4aec4d432eed866d01787ec223bdcdf0a134bf0c10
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
  - target: functions/src/agents/invoker/invoke_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn run_agent_cli( agent: &AgentConfig, binary_path: &Path, prompt: &str, working_dir: &Path, ) -> Result<String>`

# Calls

- [agent_command](../../../../functions/src/agents/invoker/agent_command.md)
- [build_agent_args](../../../../functions/src/agents/invoker/build_agent_args.md)
- [wait_with_timeout](../../../../functions/src/agents/invoker/wait_with_timeout.md)

# Called by

- [invoke_agent](../../../../functions/src/agents/invoker/invoke_agent.md)
