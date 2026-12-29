---
type: Rust Function
title: powershell_scripts
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L65-L73
x-okf-rs-fingerprint: sha256:1874a809bcb0565b498b659dcf535cfabcdc5308e9a76e5a65f219c295cbf446
x-okf-rs-body-hash: sha256:9f1af9e0dd4d7aef98a3814721b9c9481fba6f7ecb4bf7f3f2f3fd3bbadea0bb
x-okf-rs-relationships:
  called_by:
  - target: functions/src/templates/copy_embedded_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/all_powershell_scripts_are_nonempty
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_scripts_creates_files
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn powershell_scripts() -> Vec<(&'static str, &'static str)>`

# Called by

- [copy_embedded_scripts](../../../functions/src/templates/copy_embedded_scripts.md)
- [all_powershell_scripts_are_nonempty](../../../functions/src/templates/all_powershell_scripts_are_nonempty.md)
- [copy_embedded_scripts_creates_files](../../../functions/src/templates/copy_embedded_scripts_creates_files.md)
