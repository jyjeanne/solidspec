---
type: Rust Function
title: all
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L24-L36
x-okf-rs-fingerprint: sha256:a55a80b81d0461dac4b40ab4a2c2eb214211cf3075e34eec118fcd5969225ba8
x-okf-rs-body-hash: sha256:663d6f825adb87974d4cd30a6cb59a7fa9002b3a65ba36f683be8cbada8b06ff
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/upgrade/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/upgrade/setup_project
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_templates
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/all_embedded_templates_are_nonempty
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_templates_creates_files
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn all() -> Vec<(&'static str, &'static str)>`

# Called by

- [run](../../../functions/src/cli/upgrade/run.md)
- [setup_project](../../../functions/src/cli/upgrade/setup_project.md)
- [copy_embedded_templates](../../../functions/src/templates/copy_embedded_templates.md)
- [all_embedded_templates_are_nonempty](../../../functions/src/templates/all_embedded_templates_are_nonempty.md)
- [copy_embedded_templates_creates_files](../../../functions/src/templates/copy_embedded_templates_creates_files.md)
