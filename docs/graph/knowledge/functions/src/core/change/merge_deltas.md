---
type: Rust Function
title: merge_deltas
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L222-L281
x-okf-rs-fingerprint: sha256:c2bffcce2fab4ec9195f1f7e6982010736e556d371f08188c76af5a76a9fafe1
x-okf-rs-body-hash: sha256:70f31186b827c63585e59f28dcde7ab44676ef02c508beb4505d3ed3c27ea494
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/change/archive_change
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas_rejects_requirements_the_spec_does_not_define
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas_adds_new_requirements
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas_removes_requirements
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas_modifies_existing
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn merge_deltas(main_spec: &str, delta: &DeltaSpec) -> Result<String>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [archive_change](../../../../functions/src/core/change/archive_change.md)
- [merge_deltas_rejects_requirements_the_spec_does_not_define](../../../../functions/src/core/change/merge_deltas_rejects_requirements_the_spec_does_not_define.md)
- [merge_deltas_adds_new_requirements](../../../../functions/src/core/change/merge_deltas_adds_new_requirements.md)
- [merge_deltas_removes_requirements](../../../../functions/src/core/change/merge_deltas_removes_requirements.md)
- [merge_deltas_modifies_existing](../../../../functions/src/core/change/merge_deltas_modifies_existing.md)
