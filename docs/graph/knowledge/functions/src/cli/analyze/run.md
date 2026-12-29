---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T22:26:12Z"
x-okf-rs-source: src/cli/analyze.rs#L6-L64
x-okf-rs-fingerprint: sha256:66ec9560c79e5d9adf2b28efb4fb598d11495f4b355229f14e2216386b769efb
x-okf-rs-body-hash: sha256:d97ce2ea20a7c846f30feced1189cd517d670c0af8784ba2f75ad5f69d909773
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/format_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [format_report](../../../../functions/src/core/analyzer/format_report.md)
