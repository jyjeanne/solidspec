---
type: Rust Function
title: detect_completion_nonempty_trailing_slash_dir_is_complete
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L816-L829
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:95e4bb53f186e5cb7dfffdd24e45f3a2cc812ddcdfdc363e43eaf21ea368775a
x-okf-rs-body-hash: sha256:9f0e1ec1543dbc3d4c3e285853fa5eb9d3de8b606cf5291b56572d0818456463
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

`fn detect_completion_nonempty_trailing_slash_dir_is_complete()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
