---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-06-09T18:52:26Z"
x-okf-rs-source: src/cli/apex.rs#L6-L81
x-okf-rs-fingerprint: sha256:f0172e56315010ae186171d40e7b1b140019a9f5fbbeb451ca22092233257940
x-okf-rs-body-hash: sha256:5c136bdf67127c3db6fa68688ce69abd945bdb938366032811bedc42da4e203e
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
- [display](../../../../functions/src/cli/ux/Step/display.md)
- [feature_slug](../../../../functions/src/cli/apex/feature_slug.md)
