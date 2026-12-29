---
type: Rust Method
title: sorted_priorities
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L75-L83
x-okf-rs-fingerprint: sha256:beacd2d57db6de6f237e9c1b8353cccc06d586e94362b6e460bc60eeb5c25399
x-okf-rs-body-hash: sha256:42922bd54a2358a4ec71e9db8c28e3ff0b213d33dd3544e4b036576f61dcc5f2
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/get_preset_priorities
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/registry/sorted_priorities_for_resolver
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn sorted_priorities(&self) -> Vec<(String, u32)>`

# Called by

- [get_preset_priorities](../../../../../functions/src/presets/manager/get_preset_priorities.md)
- [sorted_priorities_for_resolver](../../../../../functions/src/presets/registry/sorted_priorities_for_resolver.md)
