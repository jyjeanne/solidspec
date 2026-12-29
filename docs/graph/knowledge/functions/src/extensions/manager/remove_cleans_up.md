---
type: Rust Function
title: remove_cleans_up
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L240-L250
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d428e454cd35a6e912e3075118418accc068957021b20ce953048bbce2922084
x-okf-rs-body-hash: sha256:7bbb38555c2eb25d0a6632e23178599e7ce0780d9162fe29b5be56d8df580e30
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manager/create_ext_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/remove_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/load_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn remove_cleans_up()`

# Calls

- [create_ext_source](../../../../functions/src/extensions/manager/create_ext_source.md)
- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
- [remove_extension](../../../../functions/src/extensions/manager/remove_extension.md)
- [load_registry](../../../../functions/src/extensions/manager/load_registry.md)
- [get](../../../../functions/src/extensions/registry/ExtensionRegistry/get.md)
