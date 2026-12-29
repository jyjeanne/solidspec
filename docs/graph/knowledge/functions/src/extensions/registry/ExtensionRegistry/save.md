---
type: Rust Method
title: save
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L51-L55
x-okf-rs-fingerprint: sha256:fb64ccc6e9d9d198e5b84a419a9487eb9ad8614e93b04b2531e60960ace9f5a8
x-okf-rs-body-hash: sha256:e3bcbff51a00360a1366c4e9c9a76631cc952cd6cc25fb3fb959bb6b915f6a40
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/remove_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/enable_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/disable_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn save(&self, path: &Path) -> Result<()>`

# Called by

- [add_extension_dev](../../../../../functions/src/extensions/manager/add_extension_dev.md)
- [remove_extension](../../../../../functions/src/extensions/manager/remove_extension.md)
- [enable_extension](../../../../../functions/src/extensions/manager/enable_extension.md)
- [disable_extension](../../../../../functions/src/extensions/manager/disable_extension.md)
