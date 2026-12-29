---
type: Rust Function
title: tasks_requires_spec_and_plan
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L765-L770
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2245b297f6942e796dd2f063140a663372bbecb2a34ededd8465f8212629d4d8
x-okf-rs-body-hash: sha256:a4a2a555a711b079157c190fed1f922c2c7d7ecccf3b0de2be59793a046b7f29
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/spec_driven_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn tasks_requires_spec_and_plan()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
