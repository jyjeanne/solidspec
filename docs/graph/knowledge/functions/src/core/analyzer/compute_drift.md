---
type: Rust Function
title: compute_drift
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L432-L532
x-okf-rs-fingerprint: sha256:2f3911944fd5bcbddc9ebe7d94df0e379df27c2a63d7abfc52189c181d4e6b18
x-okf-rs-body-hash: sha256:877c04da36d849996532fb343f187b507983df12f2b5562743e1f5e1dd6f5c2e
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/parse_intent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/is_test_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_zero_at_baseline_all_not_implemented
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_zero_when_no_test_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_detects_unsatisfied_criteria
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_score_100_when_all_criteria_uncovered
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_none_when_no_intent_md
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn compute_drift(feature_dir: &Path) -> Option<IntentDrift>`

# Calls

- [parse_intent](../../../../functions/src/core/intent_parser/parse_intent.md)
- [is_test_file](../../../../functions/src/core/test_generator/is_test_file.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [run](../../../../functions/src/cli/status/run.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [drift_zero_at_baseline_all_not_implemented](../../../../functions/src/core/analyzer/drift_zero_at_baseline_all_not_implemented.md)
- [drift_zero_when_no_test_files](../../../../functions/src/core/analyzer/drift_zero_when_no_test_files.md)
- [drift_detects_unsatisfied_criteria](../../../../functions/src/core/analyzer/drift_detects_unsatisfied_criteria.md)
- [drift_score_100_when_all_criteria_uncovered](../../../../functions/src/core/analyzer/drift_score_100_when_all_criteria_uncovered.md)
- [drift_none_when_no_intent_md](../../../../functions/src/core/analyzer/drift_none_when_no_intent_md.md)
