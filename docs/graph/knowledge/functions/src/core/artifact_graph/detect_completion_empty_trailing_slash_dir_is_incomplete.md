---
type: Rust Function
title: detect_completion_empty_trailing_slash_dir_is_incomplete
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L801-L813
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:59a5e9549fd7b9c741fa16cb353df7a82c396618eda0b8212ff5f5984786da3f
x-okf-rs-body-hash: sha256:5b284f155d64726aa7daea317f73efdd22c879bff317ef4774909166f7ff9a42
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/spec_driven_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn detect_completion_empty_trailing_slash_dir_is_incomplete()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
