---
type: Rust Function
title: add_dev_installs_extension
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L204-L216
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:ae4c7787e033813bd25770f06f635a409d98c558f8fc71f7bdc492cb34eef8aa
x-okf-rs-body-hash: sha256:de1dd363ccef5257198ba1d4953637e648a1b51ae835e6b4160e0e060892fcc1
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manager/create_ext_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn add_dev_installs_extension()`

# Calls

- [create_ext_source](../../../../functions/src/extensions/manager/create_ext_source.md)
- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
