---
type: Rust Function
title: info_preset
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L80-L84
x-okf-rs-fingerprint: sha256:1093bae8c4ea5b238d7697d835295659fdf8b6c7babf478248d09d612b036940
x-okf-rs-body-hash: sha256:c708a5ea28d8294a6a234f5fc7fc7b98791858c369b2678496f18a949a5f0028
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/preset/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/info_returns_entry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/info_missing_returns_none
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn info_preset(project_root: &Path, preset_id: &str) -> Result<Option<PresetEntry>>`

# Calls

- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [get](../../../../functions/src/presets/registry/PresetRegistry/get.md)

# Called by

- [run](../../../../functions/src/cli/preset/run.md)
- [info_returns_entry](../../../../functions/src/presets/manager/info_returns_entry.md)
- [info_missing_returns_none](../../../../functions/src/presets/manager/info_missing_returns_none.md)
