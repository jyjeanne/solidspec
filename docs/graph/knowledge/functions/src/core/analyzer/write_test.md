---
type: Rust Function
title: write_test
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L782-L786
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:de76bce9a994f04d343a568b1a346d53df2f0dd1b5df6c7d1a1cbb3493631a09
x-okf-rs-body-hash: sha256:3202e9e9e9b8b3f5bc2874bb1c1321c81c68f4cbf458df3ad2341b0d35e109bd
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/analyzer/drift_zero_at_baseline_all_not_implemented
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_detects_unsatisfied_criteria
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/drift_score_100_when_all_criteria_uncovered
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_test(dir: &Path, name: &str, content: &str)`

# Called by

- [drift_zero_at_baseline_all_not_implemented](../../../../functions/src/core/analyzer/drift_zero_at_baseline_all_not_implemented.md)
- [drift_detects_unsatisfied_criteria](../../../../functions/src/core/analyzer/drift_detects_unsatisfied_criteria.md)
- [drift_score_100_when_all_criteria_uncovered](../../../../functions/src/core/analyzer/drift_score_100_when_all_criteria_uncovered.md)
