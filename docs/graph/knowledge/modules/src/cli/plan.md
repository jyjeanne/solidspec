---
type: Rust Module
title: plan
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/cli/plan.rs#L1-L300
x-okf-rs-fingerprint: sha256:41efb93cf974725c2b87241a742370c89eca1aea9f10f7581c3a778f0fd048b0
x-okf-rs-body-hash: sha256:d5aa906035051e06e0f4542aad07964f3f974467fd68217950725c049d7f3ef3
x-okf-rs-relationships:
  imports:
  - target: external/std-collections-hashmap
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-constitution-feature-intent-parser-spec-parser
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-presets-manager-as-preset-manager
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-templates
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-templates-resolver
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/plan/run.md)
- [write_scaffold](../../../functions/src/cli/plan/write_scaffold.md)
- [generate](../../../functions/src/cli/plan/generate.md)

# Imports

- `std::collections::HashMap`
- `anyhow::{Context, Result}`
- `crate::config`
- `crate::core::{constitution, feature, intent_parser, spec_parser}`
- `crate::presets::manager as preset_manager`
- `crate::templates`
- `crate::templates::resolver`

# Member of

- [solidspec](../../../packages/solidspec.md)
