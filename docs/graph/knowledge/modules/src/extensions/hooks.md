---
type: Rust Module
title: hooks
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/extensions/hooks.rs#L1-L139
x-okf-rs-fingerprint: sha256:80c926a949feab6032afef0cbf1e3a02126980bb7687e441759de7e308effb80
x-okf-rs-body-hash: sha256:f91c7ef0718d42da961fd0faae0af080428fa4d220d0e110078f828e6aa38f04
x-okf-rs-relationships:
  imports:
  - target: external/std-path-path
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-process-command
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super-registry-extensionregistry
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-extensions-registry-extensionentry-hookentry
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-collections-hashmap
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

- [fire_hooks](../../../functions/src/extensions/hooks/fire_hooks.md)
- [fire_hooks_skips_missing_file](../../../functions/src/extensions/hooks/fire_hooks_skips_missing_file.md)
- [fire_hooks_skips_disabled_extensions](../../../functions/src/extensions/hooks/fire_hooks_skips_disabled_extensions.md)

# Imports

- `std::path::Path`
- `std::process::Command`
- `super::registry::ExtensionRegistry`
- `super::*`
- `crate::extensions::registry::{ExtensionEntry, HookEntry}`
- `std::collections::HashMap`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
