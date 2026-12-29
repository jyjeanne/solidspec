---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L23-L39
x-okf-rs-fingerprint: sha256:6eeb6ce14b4cc3dafb49454f2e27fc106c007320f1ee8bf391279d84d0e3d3b4
x-okf-rs-body-hash: sha256:10c5cddd2136b72018a4be67d30512cec280accd98a5263aed44dadad71b6f8a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/remove_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/list_presets
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/search_presets
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/info_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/get_preset_priorities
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
  - target: functions/src/presets/registry/load_empty_file
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/load_missing_file
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(path: &Path) -> Result<Self>`

# Calls

- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)

# Called by

- [add_preset](../../../../../functions/src/presets/manager/add_preset.md)
- [remove_preset](../../../../../functions/src/presets/manager/remove_preset.md)
- [list_presets](../../../../../functions/src/presets/manager/list_presets.md)
- [search_presets](../../../../../functions/src/presets/manager/search_presets.md)
- [info_preset](../../../../../functions/src/presets/manager/info_preset.md)
- [get_preset_priorities](../../../../../functions/src/presets/manager/get_preset_priorities.md)
- [add_preset_copies_files_and_registers](../../../../../functions/src/presets/manager/add_preset_copies_files_and_registers.md)
- [remove_deletes_files_and_registry](../../../../../functions/src/presets/manager/remove_deletes_files_and_registry.md)
- [save_and_reload](../../../../../functions/src/presets/registry/save_and_reload.md)
- [load_empty_file](../../../../../functions/src/presets/registry/load_empty_file.md)
- [load_missing_file](../../../../../functions/src/presets/registry/load_missing_file.md)
