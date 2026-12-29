---
type: Rust Function
title: should_retry_agent
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L324-L333
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8d4438027e82f50b4a639fe78d55b60535cf8012ba3aed4dec334424727902eb
x-okf-rs-body-hash: sha256:d00976bd648c4ab5544b5e787d28add16acf5cb1467155e39d93324bec57baaf
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/agent_failure_unresolved
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn should_retry_agent( phase: &str, feature_dir: &std::path::Path, agent_mode: &AgentMode, graph: &crate::core::artifact_graph::ArtifactGraph, ) -> bool`

# Calls

- [agent_failure_unresolved](../../../../functions/src/core/pipeline/agent_failure_unresolved.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
