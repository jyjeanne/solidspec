---
type: Rust Function
title: info_extension
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L86-L90
x-okf-rs-fingerprint: sha256:1cac78edd26c560f0d4122218762a0ea751399b3a8cf7ca653e84ca2c842cd7c
x-okf-rs-body-hash: sha256:f25b0e408c580b32c6ddd59483a8d9618196e2fff3134fe9b767d2b4ba1f6db5
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/resolve
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/info_by_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/info_missing_returns_none
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn info_extension(project_root: &Path, name: &str) -> Result<Option<ExtensionEntry>>`

# Calls

- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [resolve](../../../../functions/src/extensions/registry/ExtensionRegistry/resolve.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [info_by_id](../../../../functions/src/extensions/manager/info_by_id.md)
- [info_missing_returns_none](../../../../functions/src/extensions/manager/info_missing_returns_none.md)
