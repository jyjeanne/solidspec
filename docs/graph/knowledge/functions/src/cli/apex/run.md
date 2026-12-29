---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/cli/apex.rs#L6-L80
x-okf-rs-fingerprint: sha256:2f03347457d88ae0fc19e3ddbb3422d75e999573e9c1271895872e2564d94e30
x-okf-rs-body-hash: sha256:384ee2cac85f74fdce71bdf026c49f5dd8aa1bfbde5b5a2ebd9616ac453d0a07
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/find_latest_execute_log
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/count_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/apex/feature_slug
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, sync: bool, context_only: bool, dry_run: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [find_latest_execute_log](../../../../functions/src/core/apex/find_latest_execute_log.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
- [count_tasks](../../../../functions/src/core/task_generator/count_tasks.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
- [feature_slug](../../../../functions/src/cli/apex/feature_slug.md)
