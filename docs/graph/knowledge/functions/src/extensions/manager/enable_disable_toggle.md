---
type: Rust Function
title: enable_disable_toggle
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L260-L274
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:0f7dc5358d2130e6b0f8e729b67fda96f2552219278ccf8d8058c20244f32f0f
x-okf-rs-body-hash: sha256:8c0923903aede1b41093736c507f7a2e76c7273166718ac0f4f37763b4f3dae1
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manager/create_ext_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/disable_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/load_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/enable_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn enable_disable_toggle()`

# Calls

- [create_ext_source](../../../../functions/src/extensions/manager/create_ext_source.md)
- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
- [disable_extension](../../../../functions/src/extensions/manager/disable_extension.md)
- [load_registry](../../../../functions/src/extensions/manager/load_registry.md)
- [enable_extension](../../../../functions/src/extensions/manager/enable_extension.md)
- [get](../../../../functions/src/extensions/registry/ExtensionRegistry/get.md)
