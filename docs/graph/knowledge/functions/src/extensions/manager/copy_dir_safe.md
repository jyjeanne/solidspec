---
type: Rust Function
title: copy_dir_safe
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L138-L165
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b2d82f5fd6334eda2630b8579621ec45d8f0ad6a043b52cddf64bc9b675d8100
x-okf-rs-body-hash: sha256:692ffe54bcb9f83eea902f1683f1d588895908ccb0abfae32a3973c838cd8950
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manager/copy_dir_safe
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/copy_dir_safe
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn copy_dir_safe(src: &Path, dst: &Path) -> Result<()>`

# Calls

- [copy_dir_safe](../../../../functions/src/extensions/manager/copy_dir_safe.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)

# Called by

- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
- [copy_dir_safe](../../../../functions/src/extensions/manager/copy_dir_safe.md)
