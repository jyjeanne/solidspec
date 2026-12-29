---
type: Rust Function
title: agent_failure_unresolved
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L115-L162
x-okf-rs-fingerprint: sha256:d81f75bdb346159bdef091207974a1f3d61100bbdd40f34591c305b5113494dc
x-okf-rs-body-hash: sha256:a7f6f2ac18a1a080dc0b13993434be02ebd9dc32399314fd5196e7a933b72682
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/schema_artifact_id
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/should_retry_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn agent_failure_unresolved(phase: &str, feature_dir: &Path, graph: &ArtifactGraph) -> bool`

# Calls

- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
- [schema_artifact_id](../../../../functions/src/core/pipeline/schema_artifact_id.md)

# Called by

- [should_retry_agent](../../../../functions/src/cli/pipeline/should_retry_agent.md)
