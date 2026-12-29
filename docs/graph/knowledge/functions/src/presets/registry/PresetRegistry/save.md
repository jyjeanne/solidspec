---
type: Rust Method
title: save
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L41-L45
x-okf-rs-fingerprint: sha256:fb64ccc6e9d9d198e5b84a419a9487eb9ad8614e93b04b2531e60960ace9f5a8
x-okf-rs-body-hash: sha256:5ad0b2b77e0e583b6e41099b115c0b3eed70c9f56772080d7b8283af28cbd7b7
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/remove_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn save(&self, path: &Path) -> Result<()>`

# Called by

- [add_preset](../../../../../functions/src/presets/manager/add_preset.md)
- [remove_preset](../../../../../functions/src/presets/manager/remove_preset.md)
