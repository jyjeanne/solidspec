---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/cli/specify.rs#L11-L82
x-okf-rs-fingerprint: sha256:1796ca43f02594d3df87d2dc2c4b39f78b8b403e81176cda161eb72476138b76
x-okf-rs-body-hash: sha256:afc82b154d1f1c0defd4196ee87ae15d36901b69ad6139b1950c8080af74f2ab
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/next_feature_number
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/format_feature_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/generate_branch_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/is_git_repo
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/create_branch
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/is_intent_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/get_preset_priorities
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_name: &str) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [next_feature_number](../../../../functions/src/core/feature/next_feature_number.md)
- [format_feature_id](../../../../functions/src/core/feature/format_feature_id.md)
- [generate_branch_name](../../../../functions/src/core/feature/generate_branch_name.md)
- [is_git_repo](../../../../functions/src/core/git/is_git_repo.md)
- [create_branch](../../../../functions/src/core/git/create_branch.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [is_intent_schema](../../../../functions/src/core/schema/is_intent_schema.md)
- [get_preset_priorities](../../../../functions/src/presets/manager/get_preset_priorities.md)
