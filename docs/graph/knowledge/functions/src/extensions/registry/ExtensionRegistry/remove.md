---
type: Rust Method
title: remove
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L65-L69
x-okf-rs-fingerprint: sha256:d030e480079bf0ef61ed5adc2bb0d9f11525eafe2433985cff151a7f861ef5ee
x-okf-rs-body-hash: sha256:fc0d17b9c5446e87d041d8ef3b5bea45ca36a96e4b6af829b5b48be4e1e230db
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/remove_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn remove(&mut self, id: &str) -> Result<ExtensionEntry>`

# Called by

- [remove_extension](../../../../../functions/src/extensions/manager/remove_extension.md)
