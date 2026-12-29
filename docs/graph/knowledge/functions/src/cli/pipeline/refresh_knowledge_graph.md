---
type: Rust Function
title: refresh_knowledge_graph
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L415-L432
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:7b743371b79cae63dfaff966c8750a3f6241f90db1b7e628c7680e7a6729ba00
x-okf-rs-body-hash: sha256:17b88622b874e7e9b82b40a47979f96622df9a7d122b5a03a288d0689f6694fe
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/refresh_if_present
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/execute_phase
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn refresh_knowledge_graph(project_root: &std::path::Path)`

# Calls

- [refresh_if_present](../../../../functions/src/core/okf/refresh_if_present.md)

# Called by

- [execute_phase](../../../../functions/src/cli/pipeline/execute_phase.md)
