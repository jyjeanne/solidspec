---
type: Rust Function
title: check_agent_availability
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L363-L393
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:76236fd038b7664c90103347ca43aeb6a820b51bbd6a18b2546bb51d57761350
x-okf-rs-body-hash: sha256:c392f77f9afd9720368e895fe01299208941af23123bfd5e1d2bb7aeffddcb18
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/PipelineConfig/agent_for_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/supports_cli
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn check_agent_availability( phases: &[&str], pipeline_config: &config::PipelineConfig, default_agent: &str, ) -> AgentMode`

# Calls

- [agent_for_phase](../../../../functions/src/config/PipelineConfig/agent_for_phase.md)
- [supports_cli](../../../../functions/src/agents/invoker/supports_cli.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
