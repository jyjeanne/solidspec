---
type: Rust Function
title: dev_flag_set_in_registry
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L229-L237
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a8722c3fb21b80cc3d6e460951e1d60d41b39d5b2308b4455ac9f86c7a3f400e
x-okf-rs-body-hash: sha256:bfd683a267255302b7d1ad7e855d14467640bf5abdb824db8228700af4329f4a
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manager/create_ext_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_extension_dev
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

`fn dev_flag_set_in_registry()`

# Calls

- [create_ext_source](../../../../functions/src/extensions/manager/create_ext_source.md)
- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
- [load_registry](../../../../functions/src/extensions/manager/load_registry.md)
- [get](../../../../functions/src/extensions/registry/ExtensionRegistry/get.md)
