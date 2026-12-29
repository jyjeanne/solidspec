---
type: Rust Method
title: enabled_hooks
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L154-L165
x-okf-rs-fingerprint: sha256:cf80039b228cdacae2957a8547317eeb33fa8ec7d4ebde3a70c8ec1a10e786c7
x-okf-rs-body-hash: sha256:1c4a951343829eef13f2caf8a258896a2ce82922e2f34277a3aa1860032569aa
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/hooks/fire_hooks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks_skips_disabled_extensions
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/enabled_hooks_skips_disabled
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn enabled_hooks(&self, trigger: &str) -> Vec<(String, HookEntry)>`

# Called by

- [fire_hooks](../../../../../functions/src/extensions/hooks/fire_hooks.md)
- [fire_hooks_skips_disabled_extensions](../../../../../functions/src/extensions/hooks/fire_hooks_skips_disabled_extensions.md)
- [enabled_hooks_skips_disabled](../../../../../functions/src/extensions/registry/enabled_hooks_skips_disabled.md)
