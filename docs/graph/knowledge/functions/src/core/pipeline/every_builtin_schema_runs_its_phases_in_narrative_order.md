---
type: Rust Function
title: every_builtin_schema_runs_its_phases_in_narrative_order
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L426-L494
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2ae901479a89855ca77ce718244800c58c3e58f894ea3f261d27f69fd77cda6a
x-okf-rs-body-hash: sha256:d9a334b343a1a8279393a563c1050092140b5ade594271c9be8d09c57c9121a7
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/phases_for_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/custom_artifacts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/names
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn every_builtin_schema_runs_its_phases_in_narrative_order()`

# Calls

- [phases_for_graph](../../../../functions/src/core/pipeline/phases_for_graph.md)
- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [custom_artifacts](../../../../functions/src/core/pipeline/custom_artifacts.md)
- [names](../../../../functions/src/core/schema/names.md)
