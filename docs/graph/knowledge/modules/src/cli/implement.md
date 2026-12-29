---
type: Rust Module
title: implement
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/implement.rs#L1-L113
x-okf-rs-fingerprint: sha256:35515f28e5a35c445ad4c47de1199309d4be7af9f6375f638ae8a16d1c780304
x-okf-rs-body-hash: sha256:f04d2446dcbd85b37f55ea2a847a292b6217a69157e8af5451d2fb1d8a48e7f4
x-okf-rs-relationships:
  imports:
  - target: external/std-path-path
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-feature
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-extensions
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/implement/run.md)
- [mark_task_done](../../../functions/src/cli/implement/mark_task_done.md)
- [mark_task_done_updates_checkbox](../../../functions/src/cli/implement/mark_task_done_updates_checkbox.md)
- [mark_nonexistent_task_is_noop](../../../functions/src/cli/implement/mark_nonexistent_task_is_noop.md)

# Imports

- `std::path::Path`
- `anyhow::{Context, Result}`
- `crate::config`
- `crate::core::feature`
- `crate::extensions`
- `super::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
