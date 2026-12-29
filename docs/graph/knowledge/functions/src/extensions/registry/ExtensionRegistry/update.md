---
type: Rust Method
title: update
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L81-L90
x-okf-rs-fingerprint: sha256:4c641228d8df29e3027c9d696616a65d98cf272af7c73f39e30f9413813305aa
x-okf-rs-body-hash: sha256:a1b59aa588338bae7151501d4d57fa3a8360885d312d66ec05d3c179ace0c84b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/registry/update_preserves_timestamp
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/update_nonexistent_errors
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn update(&mut self, entry: ExtensionEntry) -> Result<()>`

# Called by

- [update_preserves_timestamp](../../../../../functions/src/extensions/registry/update_preserves_timestamp.md)
- [update_nonexistent_errors](../../../../../functions/src/extensions/registry/update_nonexistent_errors.md)
