---
type: Rust Method
title: get
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L64-L66
x-okf-rs-fingerprint: sha256:f67b50ece0ca2767ddeeba9744dc33d8ce874751f0158e80a8100c1be740af5f
x-okf-rs-body-hash: sha256:d25c1ddad3b1bc1c85c91e402c400eb99cd916dd9c46ddbebdad033b56772346
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/info_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/add_preset_copies_files_and_registers
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/remove_deletes_files_and_registry
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/save_and_reload
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn get(&self, id: &str) -> Option<PresetEntry>`

# Called by

- [info_preset](../../../../../functions/src/presets/manager/info_preset.md)
- [add_preset_copies_files_and_registers](../../../../../functions/src/presets/manager/add_preset_copies_files_and_registers.md)
- [remove_deletes_files_and_registry](../../../../../functions/src/presets/manager/remove_deletes_files_and_registry.md)
- [save_and_reload](../../../../../functions/src/presets/registry/save_and_reload.md)
