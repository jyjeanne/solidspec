---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/tdd_refactor.rs#L6-L56
x-okf-rs-fingerprint: sha256:f46a8a4d350df02b69894f98ca1cdff9b5d406e1000f21a25f2663c55d9b7ab1
x-okf-rs-body-hash: sha256:101dd56b75b882763e54dd3a7c4cd1dcad20acd95c3ea52b75a9eaf21fdcbe23
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/refactor_finished
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/scaffold_refactor_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, dry_run: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [refactor_finished](../../../../functions/src/core/tdd/refactor_finished.md)
- [scaffold_refactor_report](../../../../functions/src/core/tdd/scaffold_refactor_report.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
