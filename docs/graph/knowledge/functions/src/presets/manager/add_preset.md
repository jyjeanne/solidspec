---
type: Rust Function
title: add_preset
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L9-L46
x-okf-rs-fingerprint: sha256:a156078a0746319c177e99eb71aac2e99c5ad1f3e9d483fe50b0ff3eb4bd5688
x-okf-rs-body-hash: sha256:0e91568b78ba090b07f6d483517c07328ce8d3cf4f094970e78a15b1f179ce03
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/manifest/PresetManifest/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/copy_dir_recursive
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/registry/PresetRegistry/add
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/preset/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/add_preset_copies_files_and_registers
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/add_same_preset_twice_errors
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/remove_deletes_files_and_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/list_returns_sorted_by_priority
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/search_filters_by_keyword
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/info_returns_entry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/priorities_for_resolver
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn add_preset(project_root: &Path, source_dir: &Path, priority: u32) -> Result<String>`

# Calls

- [load](../../../../functions/src/presets/manifest/PresetManifest/load.md)
- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [copy_dir_recursive](../../../../functions/src/presets/manager/copy_dir_recursive.md)
- [add](../../../../functions/src/presets/registry/PresetRegistry/add.md)
- [save](../../../../functions/src/presets/registry/PresetRegistry/save.md)

# Called by

- [run](../../../../functions/src/cli/preset/run.md)
- [add_preset_copies_files_and_registers](../../../../functions/src/presets/manager/add_preset_copies_files_and_registers.md)
- [add_same_preset_twice_errors](../../../../functions/src/presets/manager/add_same_preset_twice_errors.md)
- [remove_deletes_files_and_registry](../../../../functions/src/presets/manager/remove_deletes_files_and_registry.md)
- [list_returns_sorted_by_priority](../../../../functions/src/presets/manager/list_returns_sorted_by_priority.md)
- [search_filters_by_keyword](../../../../functions/src/presets/manager/search_filters_by_keyword.md)
- [info_returns_entry](../../../../functions/src/presets/manager/info_returns_entry.md)
- [priorities_for_resolver](../../../../functions/src/presets/manager/priorities_for_resolver.md)
