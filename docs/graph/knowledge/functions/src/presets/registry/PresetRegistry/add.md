---
type: Rust Method
title: add
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L47-L56
x-okf-rs-fingerprint: sha256:bcba6f4545dc3c5d5998e2c032313cde8544526d3e3bad6c27c427f1653c1ffa
x-okf-rs-body-hash: sha256:607f3eb78bc86b165e55cedea705d43fcb1bababbc01f22ba979b418fc3a51de
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn add(&mut self, entry: PresetEntry) -> Result<()>`

# Called by

- [add_preset](../../../../../functions/src/presets/manager/add_preset.md)
