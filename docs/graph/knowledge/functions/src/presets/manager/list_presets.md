---
type: Rust Function
title: list_presets
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L66-L70
x-okf-rs-fingerprint: sha256:f492ff5df9034a6a6d091389866b9d98a8a360b9e5dc7070a32ce5bc27c93dc5
x-okf-rs-body-hash: sha256:67cc91b845377fa222c3152af616297f96bb66001aca6bb56fa147bc569cd650
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/list
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/preset/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/list_returns_sorted_by_priority
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn list_presets(project_root: &Path) -> Result<Vec<PresetEntry>>`

# Calls

- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [list](../../../../functions/src/presets/registry/PresetRegistry/list.md)

# Called by

- [run](../../../../functions/src/cli/preset/run.md)
- [list_returns_sorted_by_priority](../../../../functions/src/presets/manager/list_returns_sorted_by_priority.md)
