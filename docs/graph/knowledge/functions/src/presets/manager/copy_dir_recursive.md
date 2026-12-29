---
type: Rust Function
title: copy_dir_recursive
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L93-L122
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:59d201e34179705a65e22b50f605f1df45a16f1735c5b8735e367e97e2c4f347
x-okf-rs-body-hash: sha256:9419a5f3e3bf22adaa40bf945d6ee3735f7495cc722bf4d14a77e20f16946f32
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/manager/copy_dir_recursive
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/copy_dir_recursive
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()>`

# Calls

- [copy_dir_recursive](../../../../functions/src/presets/manager/copy_dir_recursive.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)

# Called by

- [add_preset](../../../../functions/src/presets/manager/add_preset.md)
- [copy_dir_recursive](../../../../functions/src/presets/manager/copy_dir_recursive.md)
