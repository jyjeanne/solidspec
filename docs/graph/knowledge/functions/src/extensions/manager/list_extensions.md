---
type: Rust Function
title: list_extensions
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L74-L78
x-okf-rs-fingerprint: sha256:7f47463c60cbfa58378879cffc4a1aa47da26cda9f0666e4f4063701e9724cfd
x-okf-rs-body-hash: sha256:75ffeea453568562556492e5a642781c8eccacc0085e9e8569dc1a06e47fcb49
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/list
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/list_shows_all
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn list_extensions(project_root: &Path) -> Result<Vec<ExtensionEntry>>`

# Calls

- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [list](../../../../functions/src/extensions/registry/ExtensionRegistry/list.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [list_shows_all](../../../../functions/src/extensions/manager/list_shows_all.md)
