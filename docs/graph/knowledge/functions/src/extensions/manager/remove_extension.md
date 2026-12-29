---
type: Rust Function
title: remove_extension
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L41-L54
x-okf-rs-fingerprint: sha256:da3b85c0793ac534bb5af47db67b5a1284b27d7efa695dc25ec8c10b4ef2ff08
x-okf-rs-body-hash: sha256:8128b9e065f2dbc275b1da16a651a84b648331a9688c30e3758ca3b6300cb9c9
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/remove
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/remove_cleans_up
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/remove_nonexistent_errors
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn remove_extension(project_root: &Path, ext_id: &str) -> Result<()>`

# Calls

- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [remove](../../../../functions/src/extensions/registry/ExtensionRegistry/remove.md)
- [save](../../../../functions/src/extensions/registry/ExtensionRegistry/save.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [remove_cleans_up](../../../../functions/src/extensions/manager/remove_cleans_up.md)
- [remove_nonexistent_errors](../../../../functions/src/extensions/manager/remove_nonexistent_errors.md)
