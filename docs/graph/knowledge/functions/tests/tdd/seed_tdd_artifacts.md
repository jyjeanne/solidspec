---
type: Rust Function
title: seed_tdd_artifacts
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: tests/tdd.rs#L1411-L1417
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5ddffc5aaa84e99711d99276a6efe7e6a031e72de0a97fe9688094deacd34c59
x-okf-rs-body-hash: sha256:ca15a8106e48ec8e1a9381459047a9e58a7c86475b0a462e6f4b9512f8209aa7
x-okf-rs-relationships:
  called_by:
  - target: functions/tests/tdd/pipeline_tdd_skips_tdd_tests_when_red_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_tdd_skips_tdd_refactor_when_refactor_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_force_reruns_tdd_tests_when_red_report_exists
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn seed_tdd_artifacts(feature_dir: &std::path::Path)`

# Called by

- [pipeline_tdd_skips_tdd_tests_when_red_report_exists](../../../functions/tests/tdd/pipeline_tdd_skips_tdd_tests_when_red_report_exists.md)
- [pipeline_tdd_skips_tdd_refactor_when_refactor_report_exists](../../../functions/tests/tdd/pipeline_tdd_skips_tdd_refactor_when_refactor_report_exists.md)
- [pipeline_force_reruns_tdd_tests_when_red_report_exists](../../../functions/tests/tdd/pipeline_force_reruns_tdd_tests_when_red_report_exists.md)
