---
type: Rust Function
title: filter_phases
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L315-L352
x-okf-rs-fingerprint: sha256:810c70ad709bc4edd1d3f7335e1b928a712ab64da732cf678f1d2712478af743
x-okf-rs-body-hash: sha256:40188da0aeeb97c0ac038404f3c90bbd25c83728004f45d54278fa08bf7e0def
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/phases_for_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn filter_phases( all: &[&'static str], from: Option<&str>, to: Option<&str>, ) -> Result<Vec<&'static str>>`

# Calls

- [phases_for_graph](../../../../functions/src/core/pipeline/phases_for_graph.md)
- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
