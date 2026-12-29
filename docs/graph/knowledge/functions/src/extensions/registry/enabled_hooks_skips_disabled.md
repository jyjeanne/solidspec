---
type: Rust Function
title: enabled_hooks_skips_disabled
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L334-L345
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2a1e5eee96c9fa34c8c07db4292a7bdaa511b033e9666ebbdc9f5bac7a3ddcc8
x-okf-rs-body-hash: sha256:10b4c7f974d904d647f0e83b7b88c96872cf22229a5867b04b067bd992fa7ada
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/disable
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/enabled_hooks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn enabled_hooks_skips_disabled()`

# Calls

- [disable](../../../../functions/src/extensions/registry/ExtensionRegistry/disable.md)
- [enabled_hooks](../../../../functions/src/extensions/registry/ExtensionRegistry/enabled_hooks.md)
