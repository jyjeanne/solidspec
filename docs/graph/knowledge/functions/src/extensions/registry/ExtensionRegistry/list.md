---
type: Rust Method
title: list
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L110-L112
x-okf-rs-fingerprint: sha256:286732700c595ff364d2dbf478e5d121a2a0e71cef139a34300ae62cddeb146c
x-okf-rs-body-hash: sha256:d8eea119355dc033dc73cc75500f94a123881b7756955eebd5e93b66fefcdd7d
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/list_extensions
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/corrupted_registry_starts_fresh
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/load_empty_registry
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn list(&self) -> Vec<ExtensionEntry>`

# Called by

- [list_extensions](../../../../../functions/src/extensions/manager/list_extensions.md)
- [corrupted_registry_starts_fresh](../../../../../functions/src/extensions/registry/corrupted_registry_starts_fresh.md)
- [load_empty_registry](../../../../../functions/src/extensions/registry/load_empty_registry.md)
