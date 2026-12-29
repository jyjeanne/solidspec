---
type: Rust Function
title: invoke_or_handoff
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L610-L671
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:ec17a4d0f10cc497db7f38f792b7747c58d6afe44054399340efb19d35761adc
x-okf-rs-body-hash: sha256:d97b4001affded289c28ad7ecda74d0594cdc1ea4e6231dc81d87d569a842084
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/invoke_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/text/truncate_at_boundary
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/retry_agent_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/execute_phase
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn invoke_or_handoff( agent_id: &str, phase: &str, feature_dir_name: &str, project_root: &std::path::Path, description: Option<&str>, auto: bool, ) -> Result<()>`

# Calls

- [invoke_agent](../../../../functions/src/agents/invoker/invoke_agent.md)
- [truncate_at_boundary](../../../../functions/src/core/text/truncate_at_boundary.md)

# Called by

- [retry_agent_phase](../../../../functions/src/cli/pipeline/retry_agent_phase.md)
- [execute_phase](../../../../functions/src/cli/pipeline/execute_phase.md)
