---
type: Rust Method
title: add
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L57-L63
x-okf-rs-fingerprint: sha256:42baa55dacb5ef9717183e9ffd90dd4013ebaad6eedb0ab768986db1a3a754d0
x-okf-rs-body-hash: sha256:144904b3d5fe0e1a367201df8c10e25d6b7a4bc7839da8b300a4545cfbea705b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn add(&mut self, entry: ExtensionEntry) -> Result<()>`

# Called by

- [add_extension_dev](../../../../../functions/src/extensions/manager/add_extension_dev.md)
