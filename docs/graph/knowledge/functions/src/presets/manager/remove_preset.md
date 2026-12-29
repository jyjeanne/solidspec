---
type: Rust Function
title: remove_preset
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L49-L63
x-okf-rs-fingerprint: sha256:e6c3c329cd9d73661d5f886d106b06a689c2c82fc26374e1a29de512ba29d625
x-okf-rs-body-hash: sha256:b20a057bc00657728b95ae15c8b9bcd88f3c3e238bb9afcc50445f6f715c15bb
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/remove
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/preset/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/remove_deletes_files_and_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/remove_nonexistent_errors
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn remove_preset(project_root: &Path, preset_id: &str) -> Result<()>`

# Calls

- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [remove](../../../../functions/src/presets/registry/PresetRegistry/remove.md)
- [save](../../../../functions/src/presets/registry/PresetRegistry/save.md)

# Called by

- [run](../../../../functions/src/cli/preset/run.md)
- [remove_deletes_files_and_registry](../../../../functions/src/presets/manager/remove_deletes_files_and_registry.md)
- [remove_nonexistent_errors](../../../../functions/src/presets/manager/remove_nonexistent_errors.md)
