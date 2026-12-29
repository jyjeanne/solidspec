---
type: Rust Function
title: retry_agent_phase
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L337-L349
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d7441652fc77143c84bf5aa8b3a37fa704e01791258eeaaf5739e984e8617da8
x-okf-rs-body-hash: sha256:a815383e4601272bd59e4d1ea413991eed866a6cf3e971fceb030c7bb94f2fe7
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/supports_cli
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/invoke_or_handoff
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn retry_agent_phase( agent: &str, phase: &str, feature_dir_name: &str, project_root: &std::path::Path, auto: bool, ) -> Result<String>`

# Calls

- [supports_cli](../../../../functions/src/agents/invoker/supports_cli.md)
- [invoke_or_handoff](../../../../functions/src/cli/pipeline/invoke_or_handoff.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
