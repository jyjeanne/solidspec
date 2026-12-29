---
type: Rust Module
title: intent
generated:
  by: okf-rs/0.9.0
  at: "2026-06-09T16:08:12Z"
x-okf-rs-source: src/cli/intent.rs#L1-L138
x-okf-rs-fingerprint: sha256:ebfcdd9fd1871fecfafa07ddf6d69a4f56d0b6aac260aad50a1c52eed79eedc5
x-okf-rs-body-hash: sha256:f4106e20e70693f7be0d116300f62cd84387f9cf2ed7db9bb00ec0c3f6c866f4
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
  - target: external/crate-core-feature-git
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

- [run](../../../functions/src/cli/intent/run.md)
- [build_template_vars](../../../functions/src/cli/intent/build_template_vars.md)

# Imports

- `std::collections::HashMap`
- `anyhow::{Context, Result}`
- `crate::config`
- `crate::core::{feature, git}`
- `crate::presets::manager as preset_manager`
- `crate::templates`
- `crate::templates::resolver`

# Member of

- [solidspec](../../../packages/solidspec.md)
