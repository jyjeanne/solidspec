---
type: Rust Function
title: fire_hooks
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/extensions/hooks.rs#L7-L81
x-okf-rs-fingerprint: sha256:891f690fa14aa819f26b8eadeb60842147acae7b3f3ffb3d5c31b95d9ad0bca1
x-okf-rs-body-hash: sha256:e8f85ca7dd339e496c370d45f9ad9256fe2abbd3932d3fb7ba5fbf7cd6732266
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/enabled_hooks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/implement/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tasks/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks_skips_missing_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks_skips_disabled_extensions
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn fire_hooks(trigger: &str, project_root: &Path, registry: &ExtensionRegistry)`

# Calls

- [enabled_hooks](../../../../functions/src/extensions/registry/ExtensionRegistry/enabled_hooks.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)

# Called by

- [run](../../../../functions/src/cli/implement/run.md)
- [run](../../../../functions/src/cli/init/run.md)
- [run](../../../../functions/src/cli/tasks/run.md)
- [fire_hooks_skips_missing_file](../../../../functions/src/extensions/hooks/fire_hooks_skips_missing_file.md)
- [fire_hooks_skips_disabled_extensions](../../../../functions/src/extensions/hooks/fire_hooks_skips_disabled_extensions.md)
