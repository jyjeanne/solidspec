---
type: Rust Function
title: first_feature_dir_after_specify
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: tests/tdd.rs#L1402-L1409
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:62648aed21535671977c4f9fa2afc8250a9c25fdf86a92911a1d5da7acd7b24a
x-okf-rs-body-hash: sha256:5d1dc7b485a186b37b81002681f19f1b8254e3d3e499cc513d72e30a9934e3c8
x-okf-rs-relationships:
  calls:
  - target: functions/tests/common/first_feature_dir
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/tests/tdd/pipeline_tdd_skips_tdd_tests_when_red_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_tdd_skips_tdd_refactor_when_refactor_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_dry_run_from_tdd_tests_skips_earlier_phases
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_dry_run_only_tdd_tests_shows_one_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_force_reruns_tdd_tests_when_red_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_dry_run_shows_handoff_label_for_tdd_phases
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/pipeline_tdd_phase_numbers_are_correct
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/status_tdd_tests_shows_done_when_tests_dir_nonempty_and_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/status_tdd_tests_not_done_when_tests_dir_is_empty
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/status_tdd_refactor_shows_done_when_report_exists
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn first_feature_dir_after_specify(dir: &std::path::Path, name: &str) -> std::path::PathBuf`

# Calls

- [first_feature_dir](../../../functions/tests/common/first_feature_dir.md)

# Called by

- [pipeline_tdd_skips_tdd_tests_when_red_report_exists](../../../functions/tests/tdd/pipeline_tdd_skips_tdd_tests_when_red_report_exists.md)
- [pipeline_tdd_skips_tdd_refactor_when_refactor_report_exists](../../../functions/tests/tdd/pipeline_tdd_skips_tdd_refactor_when_refactor_report_exists.md)
- [pipeline_dry_run_from_tdd_tests_skips_earlier_phases](../../../functions/tests/tdd/pipeline_dry_run_from_tdd_tests_skips_earlier_phases.md)
- [pipeline_dry_run_only_tdd_tests_shows_one_phase](../../../functions/tests/tdd/pipeline_dry_run_only_tdd_tests_shows_one_phase.md)
- [pipeline_force_reruns_tdd_tests_when_red_report_exists](../../../functions/tests/tdd/pipeline_force_reruns_tdd_tests_when_red_report_exists.md)
- [pipeline_dry_run_shows_handoff_label_for_tdd_phases](../../../functions/tests/tdd/pipeline_dry_run_shows_handoff_label_for_tdd_phases.md)
- [pipeline_tdd_phase_numbers_are_correct](../../../functions/tests/tdd/pipeline_tdd_phase_numbers_are_correct.md)
- [status_tdd_tests_shows_done_when_tests_dir_nonempty_and_report_exists](../../../functions/tests/tdd/status_tdd_tests_shows_done_when_tests_dir_nonempty_and_report_exists.md)
- [status_tdd_tests_not_done_when_tests_dir_is_empty](../../../functions/tests/tdd/status_tdd_tests_not_done_when_tests_dir_is_empty.md)
- [status_tdd_refactor_shows_done_when_report_exists](../../../functions/tests/tdd/status_tdd_refactor_shows_done_when_report_exists.md)
