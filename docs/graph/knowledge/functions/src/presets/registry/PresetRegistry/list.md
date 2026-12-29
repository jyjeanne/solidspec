---
type: Rust Method
title: list
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L68-L72
x-okf-rs-fingerprint: sha256:503c6a8f003bf81082e094de27e7c27109290e3081d39ada8d67915d2c24f6d7
x-okf-rs-body-hash: sha256:1e4bef39dfddbb7aa696cf3d25e3b8b8188db356e8bb7941925d57bea89bae3b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/list_presets
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn list(&self) -> Vec<PresetEntry>`

# Called by

- [list_presets](../../../../../functions/src/presets/manager/list_presets.md)
