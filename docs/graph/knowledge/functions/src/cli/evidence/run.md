---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-06-09T16:08:12Z"
x-okf-rs-source: src/cli/evidence.rs#L6-L66
x-okf-rs-fingerprint: sha256:6dc58e177698147efae0306b32fe0d7d19f2cc0118d201d844d18d65e9c25f9b
x-okf-rs-body-hash: sha256:e7a207b4e3ed360f85704692be97523cb4453bd2790b742c496ca0fe4db5d861
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/collect_evidence
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/format_evidence_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/update_intent_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, update: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [collect_evidence](../../../../functions/src/core/evidence/collect_evidence.md)
- [format_evidence_report](../../../../functions/src/core/evidence/format_evidence_report.md)
- [update_intent_status](../../../../functions/src/core/evidence/update_intent_status.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
