---
type: Rust Method
title: disable
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L101-L108
x-okf-rs-fingerprint: sha256:f414e0f87e2bb38350d060db6644191c5961b0bccbaf01f8b15132bfc9948f6a
x-okf-rs-body-hash: sha256:fd06f17b8b45034e1ef9226a40642cb92af22828572748c6dd7001a43abf955e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/disable_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/enable_disable_toggle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/disable_already_disabled_is_noop
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/enabled_hooks_skips_disabled
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn disable(&mut self, id: &str) -> Result<()>`

# Called by

- [disable_extension](../../../../../functions/src/extensions/manager/disable_extension.md)
- [enable_disable_toggle](../../../../../functions/src/extensions/registry/enable_disable_toggle.md)
- [disable_already_disabled_is_noop](../../../../../functions/src/extensions/registry/disable_already_disabled_is_noop.md)
- [enabled_hooks_skips_disabled](../../../../../functions/src/extensions/registry/enabled_hooks_skips_disabled.md)
