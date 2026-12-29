---
type: Rust Function
title: enable_extension
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L57-L63
x-okf-rs-fingerprint: sha256:dcec4e43e6b2a32c5d55e12dbe058b94a909cd56b0b4ba3fdd298867c466aaac
x-okf-rs-body-hash: sha256:4fd9deeb431403e0d049f7cabee1e9cfa0f6aec8ee32fa08559e3dbfebde1d19
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/enable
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
---

# Signature

`pub fn enable_extension(project_root: &Path, ext_id: &str) -> Result<()>`

# Calls

- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [enable](../../../../functions/src/extensions/registry/ExtensionRegistry/enable.md)
- [save](../../../../functions/src/extensions/registry/ExtensionRegistry/save.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [enable_disable_toggle](../../../../functions/src/extensions/manager/enable_disable_toggle.md)
