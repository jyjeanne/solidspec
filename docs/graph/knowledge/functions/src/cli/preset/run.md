---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/preset.rs#L39-L98
x-okf-rs-fingerprint: sha256:742cbe440c802de5ec52e210bca9f2190eb9dc927275dc193c06d580c7881040
x-okf-rs-body-hash: sha256:bb459db936fee41a44a364c9e4860ba87865ea58a6154f59b0ffe0c8954bbd47
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/remove_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/list_presets
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/search_presets
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/info_preset
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(cmd: PresetCommands) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [add_preset](../../../../functions/src/presets/manager/add_preset.md)
- [remove_preset](../../../../functions/src/presets/manager/remove_preset.md)
- [list_presets](../../../../functions/src/presets/manager/list_presets.md)
- [search_presets](../../../../functions/src/presets/manager/search_presets.md)
- [info_preset](../../../../functions/src/presets/manager/info_preset.md)
