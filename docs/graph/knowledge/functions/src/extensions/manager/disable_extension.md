---
type: Rust Function
title: disable_extension
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L66-L72
x-okf-rs-fingerprint: sha256:f752b4fa5ba9b7dbaa0da59af58367a2d418b17e4fad0ad9780bc650e140420f
x-okf-rs-body-hash: sha256:f59f3a873afccc2c6569de1ed53b3d3a33b82383972f8170b49f3272702d7cdf
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/disable
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/enable_disable_toggle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/disable_already_disabled_noop
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn disable_extension(project_root: &Path, ext_id: &str) -> Result<()>`

# Calls

- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [disable](../../../../functions/src/extensions/registry/ExtensionRegistry/disable.md)
- [save](../../../../functions/src/extensions/registry/ExtensionRegistry/save.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [enable_disable_toggle](../../../../functions/src/extensions/manager/enable_disable_toggle.md)
- [disable_already_disabled_noop](../../../../functions/src/extensions/manager/disable_already_disabled_noop.md)
