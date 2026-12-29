---
type: Rust Function
title: collect_evidence
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/evidence.rs#L35-L137
x-okf-rs-fingerprint: sha256:b657c1ad89b4e93604c6ffd37662e2dcb69a4a89f569acd7afbc840bbf36ef3b
x-okf-rs-body-hash: sha256:adf5d8f055660abdfe20728c35ad5545d68199e353ddc4681bffd1e0a9e2b6d2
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
  - target: functions/src/cli/evidence/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/baseline_all_not_implemented
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/satisfied_criterion_detected
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/satisfaction_rate_100_gives_satisfied_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/low_satisfaction_gives_drifted_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/no_tests_dir_returns_baseline
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn collect_evidence(feature_dir: &Path) -> Result<EvidenceReport>`

# Calls

- [parse_intent](../../../../functions/src/core/intent_parser/parse_intent.md)
- [is_test_file](../../../../functions/src/core/test_generator/is_test_file.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [run](../../../../functions/src/cli/evidence/run.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [baseline_all_not_implemented](../../../../functions/src/core/evidence/baseline_all_not_implemented.md)
- [satisfied_criterion_detected](../../../../functions/src/core/evidence/satisfied_criterion_detected.md)
- [satisfaction_rate_100_gives_satisfied_status](../../../../functions/src/core/evidence/satisfaction_rate_100_gives_satisfied_status.md)
- [low_satisfaction_gives_drifted_status](../../../../functions/src/core/evidence/low_satisfaction_gives_drifted_status.md)
- [no_tests_dir_returns_baseline](../../../../functions/src/core/evidence/no_tests_dir_returns_baseline.md)
