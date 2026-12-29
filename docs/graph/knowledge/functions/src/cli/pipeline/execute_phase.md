---
type: Rust Function
title: execute_phase
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L435-L607
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:becbb9e802598f8ac9cb6ec29b8eeafbd4adcf77570e46d0856f7ae06b1a6fc9
x-okf-rs-body-hash: sha256:29fc0faf4acae536b6e3678fea2d26bb4d0f548bbda62024e15c9545777ed1b2
x-okf-rs-relationships:
  calls:
  - target: functions/src/cli/specify/run_for_existing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/invoke_or_handoff
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/refresh_knowledge_graph
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn execute_phase( phase: &str, feature_dir_name: &str, feature_dir: &std::path::Path, project_root: &std::path::Path, agent: &str, new_desc: Option<&str>, auto: bool, force: bool, agent_mode: &AgentMode, schema: &str, ) -> Result<String>`

# Calls

- [run_for_existing](../../../../functions/src/cli/specify/run_for_existing.md)
- [invoke_or_handoff](../../../../functions/src/cli/pipeline/invoke_or_handoff.md)
- [refresh_knowledge_graph](../../../../functions/src/cli/pipeline/refresh_knowledge_graph.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
