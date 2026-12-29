---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/checklist.rs#L16-L75
x-okf-rs-fingerprint: sha256:7613b1d7d4de7171c2ee8ecdccda95f7747f24ca18bc2e329ab1e12edcb44473
x-okf-rs-body-hash: sha256:988115b7dc69f57ee46f197961b8e29685b6c7788d56e025668b02cea58cf1bb
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/find_last_chk_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/generate_append_items
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/get_preset_priorities
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/load_template
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, append: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [find_last_chk_id](../../../../functions/src/cli/checklist/find_last_chk_id.md)
- [generate_append_items](../../../../functions/src/cli/checklist/generate_append_items.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [get_preset_priorities](../../../../functions/src/presets/manager/get_preset_priorities.md)
- [load_template](../../../../functions/src/templates/resolver/load_template.md)
- [render](../../../../functions/src/templates/render.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
