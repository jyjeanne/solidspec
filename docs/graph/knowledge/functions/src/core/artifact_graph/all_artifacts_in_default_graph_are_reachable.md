---
type: Rust Function
title: all_artifacts_in_default_graph_are_reachable
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L832-L845
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:62a2e2a885f8ec5a6d461e99f7a03656cf42a72bde470226bdaa45faac3f4451
x-okf-rs-body-hash: sha256:b8f7ed558e3a1ff45de8dc391d17862b8cad8e4acd9b3afcfbde9c92857c3c6d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/spec_driven_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn all_artifacts_in_default_graph_are_reachable()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
