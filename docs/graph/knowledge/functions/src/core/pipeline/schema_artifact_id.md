---
type: Rust Function
title: schema_artifact_id
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L54-L56
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:ffa280343ce9c68f65a8d0999eb36472b46ef117ce7b67ff1e01203307b4a2ac
x-okf-rs-body-hash: sha256:781c48251e08dbd5197e45ff94c772942099d98876c717ba84589f46f34856c4
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/agent_failure_unresolved
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/phases_for_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/is_custom_artifact
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn schema_artifact_id(phase: &str) -> &str`

# Called by

- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
- [agent_failure_unresolved](../../../../functions/src/core/pipeline/agent_failure_unresolved.md)
- [phases_for_graph](../../../../functions/src/core/pipeline/phases_for_graph.md)
- [is_custom_artifact](../../../../functions/src/core/pipeline/is_custom_artifact.md)
