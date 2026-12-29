---
type: Rust Function
title: fire_hooks_skips_disabled_extensions
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/extensions/hooks.rs#L115-L138
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:cbcdc3a38da9c1fdad78ab17d147400ceb932a621005d9c2d68dd40cf341841d
x-okf-rs-body-hash: sha256:09a730e1a7098a2e5d2cc754737f8a764c3fc02ea25687ade793e3a7a65eaacb
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/enabled_hooks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn fire_hooks_skips_disabled_extensions()`

# Calls

- [enabled_hooks](../../../../functions/src/extensions/registry/ExtensionRegistry/enabled_hooks.md)
- [fire_hooks](../../../../functions/src/extensions/hooks/fire_hooks.md)
