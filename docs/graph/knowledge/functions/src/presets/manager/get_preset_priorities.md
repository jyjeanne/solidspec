---
type: Rust Function
title: get_preset_priorities
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L87-L91
x-okf-rs-fingerprint: sha256:3c25357e6014635b13fb8702786942764c7b28dab881f12d5d830350dbe5eee1
x-okf-rs-body-hash: sha256:9c92ed0daa51c70ff5f2f148944c85ad37b71187e2d0ee59db61b312793d693d
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/sorted_priorities
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run_for_existing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/priorities_for_resolver
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn get_preset_priorities(project_root: &Path) -> Result<Vec<(String, u32)>>`

# Calls

- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [sorted_priorities](../../../../functions/src/presets/registry/PresetRegistry/sorted_priorities.md)

# Called by

- [run](../../../../functions/src/cli/checklist/run.md)
- [run](../../../../functions/src/cli/intent/run.md)
- [generate](../../../../functions/src/cli/plan/generate.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [run_for_existing](../../../../functions/src/cli/specify/run_for_existing.md)
- [priorities_for_resolver](../../../../functions/src/presets/manager/priorities_for_resolver.md)
