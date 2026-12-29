---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-06-09T21:07:17Z"
x-okf-rs-source: src/cli/tdd_tests.rs#L6-L50
x-okf-rs-fingerprint: sha256:aea90f442eeec995321a87bd66488e29a2a8aecb673238023c4667ebb47c70db
x-okf-rs-body-hash: sha256:22140ea355c8e0a9c3e4d3405f82d4866944196f1510fc6216f80c443fcdfe85
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/scaffold_red_report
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
- [scaffold_red_report](../../../../functions/src/core/tdd/scaffold_red_report.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
