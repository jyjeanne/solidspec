---
type: Rust Function
title: glob_matches
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L272-L300
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:3274fdfa5c50819844a0a9b8f2eb977d950f21614e0277c662e780ecade57a07
x-okf-rs-body-hash: sha256:8c99386a984c2e4a6b5547e16d1cce97f905960e9a5fdf44065c50649b40dabf
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/artifact_graph/ArtifactGraph/generates_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/glob_matches_star_patterns
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn glob_matches(name: &str, pattern: &str) -> bool`

# Called by

- [generates_present](../../../../functions/src/core/artifact_graph/ArtifactGraph/generates_present.md)
- [glob_matches_star_patterns](../../../../functions/src/core/artifact_graph/glob_matches_star_patterns.md)
