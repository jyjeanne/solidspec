---
type: Rust Function
title: disable_already_disabled_noop
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L277-L285
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6a7c3fe21fa6aa5bace1239e55e2a1f6c04a38dd3f48535c8ca31f196734d027
x-okf-rs-body-hash: sha256:ddc3fa049ea7c499383455c23727bf053cdf98510e17311ace1567dfcd5a0300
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
---

# Signature

`fn disable_already_disabled_noop()`

# Calls

- [create_ext_source](../../../../functions/src/extensions/manager/create_ext_source.md)
- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
- [disable_extension](../../../../functions/src/extensions/manager/disable_extension.md)
