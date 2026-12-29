---
type: Rust Module
title: checklist
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/checklist.rs#L1-L143
x-okf-rs-fingerprint: sha256:dc4b6a0a39e4cd6bd31e8676a1991f4890db1fcbfc6f21d56bcfb3942803ce87
x-okf-rs-body-hash: sha256:ee60a6aae10ef21831d50d45ab4cf0f2c2b44e8fab1f87be3cba3b89b4efa07a
x-okf-rs-relationships:
  imports:
  - target: external/std-collections-hashmap
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-sync-lazylock
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/regex-regex
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-feature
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
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/checklist/run.md)
- [find_last_chk_id](../../../functions/src/cli/checklist/find_last_chk_id.md)
- [generate_append_items](../../../functions/src/cli/checklist/generate_append_items.md)
- [find_last_chk_id_from_content](../../../functions/src/cli/checklist/find_last_chk_id_from_content.md)
- [find_last_chk_id_empty](../../../functions/src/cli/checklist/find_last_chk_id_empty.md)
- [append_items_start_from_given_id](../../../functions/src/cli/checklist/append_items_start_from_given_id.md)
- [append_continues_from_last_id](../../../functions/src/cli/checklist/append_continues_from_last_id.md)
- [checklist_items_match_format](../../../functions/src/cli/checklist/checklist_items_match_format.md)

# Imports

- `std::collections::HashMap`
- `std::sync::LazyLock`
- `anyhow::{Context, Result}`
- `regex::Regex`
- `crate::config`
- `crate::core::feature`
- `crate::presets::manager as preset_manager`
- `crate::templates`
- `crate::templates::resolver`
- `super::*`

# Member of

- [solidspec](../../../packages/solidspec.md)
