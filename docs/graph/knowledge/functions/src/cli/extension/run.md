---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/extension.rs#L49-L117
x-okf-rs-fingerprint: sha256:7fc8a6c95eb9fbe777332df8b62b842bb8349e489506af963ebebfb12ca23c4e
x-okf-rs-body-hash: sha256:d63260dc8064187db0b5abaa8f80446ea980da9d32b5b94b6d6c30addaf4f5cd
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/remove_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/enable_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/disable_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/list_extensions
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/search_extensions
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/info_extension
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(cmd: ExtensionCommands) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
- [remove_extension](../../../../functions/src/extensions/manager/remove_extension.md)
- [enable_extension](../../../../functions/src/extensions/manager/enable_extension.md)
- [disable_extension](../../../../functions/src/extensions/manager/disable_extension.md)
- [list_extensions](../../../../functions/src/extensions/manager/list_extensions.md)
- [search_extensions](../../../../functions/src/extensions/manager/search_extensions.md)
- [info_extension](../../../../functions/src/extensions/manager/info_extension.md)
