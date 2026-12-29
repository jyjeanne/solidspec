---
type: Rust Module
title: apex
generated:
  by: okf-rs/0.9.0
  at: "2026-06-09T18:52:26Z"
x-okf-rs-source: src/cli/apex.rs#L1-L122
x-okf-rs-fingerprint: sha256:c66dc36af6a5a0b77f521bd2662729326d0ef0ab844cb93b87968126b93b399b
x-okf-rs-body-hash: sha256:8545ff67916d07bb1fc647901be570ed61577b33308ce075d3d8a5c4086032d3
x-okf-rs-relationships:
  imports:
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-apex-feature
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/apex/run.md)
- [feature_slug](../../../functions/src/cli/apex/feature_slug.md)
- [feature_slug_strips_numeric_prefix](../../../functions/src/cli/apex/feature_slug_strips_numeric_prefix.md)
- [feature_slug_leaves_non_numeric_prefix_intact](../../../functions/src/cli/apex/feature_slug_leaves_non_numeric_prefix_intact.md)
- [feature_slug_leaves_plain_name_intact](../../../functions/src/cli/apex/feature_slug_leaves_plain_name_intact.md)
- [run_fails_without_project_root](../../../functions/src/cli/apex/run_fails_without_project_root.md)

# Imports

- `anyhow::{Context, Result}`
- `crate::config`
- `crate::core::{apex, feature}`
- `super::*`

# Member of

- [solidspec](../../../packages/solidspec.md)
