---
type: Rust Module
title: upgrade
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/cli/upgrade.rs#L1-L158
x-okf-rs-fingerprint: sha256:49c80eaefbbd5f84b8586785e94ae1107734578a69cb0e5989c47d5ff738f50c
x-okf-rs-body-hash: sha256:b2798bb9dcd553852b6a23a7d7a4f8b5a6d9bbde4e94af300b739f9a21dea5ec
x-okf-rs-relationships:
  imports:
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-agents-registry-as-agent-registry
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-templates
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

- [run](../../../functions/src/cli/upgrade/run.md)
- [setup_project](../../../functions/src/cli/upgrade/setup_project.md)
- [upgrade_refreshes_templates](../../../functions/src/cli/upgrade/upgrade_refreshes_templates.md)
- [upgrade_preserves_constitution](../../../functions/src/cli/upgrade/upgrade_preserves_constitution.md)
- [upgrade_preserves_overrides](../../../functions/src/cli/upgrade/upgrade_preserves_overrides.md)
- [upgrade_preserves_specs](../../../functions/src/cli/upgrade/upgrade_preserves_specs.md)

# Imports

- `anyhow::{Context, Result}`
- `crate::agents::registry as agent_registry`
- `crate::config`
- `crate::templates`
- `super::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
