---
type: Rust Function
title: sanitize
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/core/feature.rs#L94-L99
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5a7748ef8365056ff10d121354bba94195942b55b3fa94140243c8b6c83b399a
x-okf-rs-body-hash: sha256:fd5d0ddd976008c387299855c50cb05a9d7b936885b4265da7ae36956be725f4
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/feature/generate_branch_name
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn sanitize(s: &str) -> String`

# Called by

- [generate_branch_name](../../../../functions/src/core/feature/generate_branch_name.md)
