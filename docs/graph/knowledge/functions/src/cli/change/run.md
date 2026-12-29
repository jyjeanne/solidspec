---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/cli/change.rs#L37-L113
x-okf-rs-fingerprint: sha256:c2de7f9908632f8bd8a7c890c8e0d0b614ab9af297006aa2f7f98194cbd72245
x-okf-rs-body-hash: sha256:2a3e9b005136d6a10b6ef3dea8aa97926229ca5a3672189614c469e336a0b358
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/create_change
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/list_changes
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/archive_change
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(command: ChangeCommands) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [create_change](../../../../functions/src/core/change/create_change.md)
- [list_changes](../../../../functions/src/core/change/list_changes.md)
- [archive_change](../../../../functions/src/core/change/archive_change.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
