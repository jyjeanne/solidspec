---
type: Rust Function
title: detect_completion_finds_existing_files
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L788-L798
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:adcb66401165837a684081e9e12a6ea64325052fbc454e3218e37970882880ec
x-okf-rs-body-hash: sha256:e5817f3b4b8fdee4be2a0499d9257d1d3323ca46164fe0cd1e069d7ccf13f5da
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

`fn detect_completion_finds_existing_files()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
