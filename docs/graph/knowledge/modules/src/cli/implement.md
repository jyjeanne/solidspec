---
type: Rust Module
title: implement
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/cli/implement.rs#L1-L112
x-okf-rs-fingerprint: sha256:912f1d676dd76324d432a17a7ff8dcb20e3b68565b86c2b917550aa4cc746c0a
x-okf-rs-body-hash: sha256:ee12c5c83ea2c5d93e480a780b9cb7d0e5131dcdbc7b0f253e2607dd8ed4dd03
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
  - target: external/crate-core-feature-task-generator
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
- `crate::core::{feature, task_generator}`
- `crate::extensions`
- `super::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
