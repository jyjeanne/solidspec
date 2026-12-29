---
type: Rust Method
title: enable
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L92-L99
x-okf-rs-fingerprint: sha256:946e54a33d4bcc3e2fdbc37f8a6d910e0c7ffacbe1258fae72615cf3f9c4561c
x-okf-rs-body-hash: sha256:1bbfb7577367c81a6f4c133d38bf0ead2babc5a0b005949df63affb823e97a33
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/enable_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/enable_disable_toggle
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn enable(&mut self, id: &str) -> Result<()>`

# Called by

- [enable_extension](../../../../../functions/src/extensions/manager/enable_extension.md)
- [enable_disable_toggle](../../../../../functions/src/extensions/registry/enable_disable_toggle.md)
