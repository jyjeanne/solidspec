---
type: Rust Function
title: analyze_feature
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L73-L283
x-okf-rs-fingerprint: sha256:6c5852bdd87342ae3f8b2d3a4a54f3f4472e2667eb77c574f5a9b75ec9bb5fd5
x-okf-rs-body-hash: sha256:ad6aac8243fcf31e8c184197c0aa68092ff1fe8072c1fe3257d6385633e0791f
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/load_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/check_plan_compliance
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/count_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/build_trace_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/compute_drift
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/collect_evidence
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/analyze/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/fully_traced_artifacts_high_score
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/missing_plan_is_high_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/orphan_tasks_medium_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/constitution_violation_is_critical
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_does_not_modify_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/remediation_suggestions_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check_is_none_without_a_bundle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check_flags_unknown_backtick_symbol
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check_accepts_a_real_symbol
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check_ignores_bare_config_filenames_in_backticks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check_flags_existing_file_missing_from_a_stale_bundle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/structural_cross_check_ignores_files_that_do_not_exist_yet
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/format_report_omits_structural_section_without_a_bundle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/format_report_includes_structural_section_with_a_bundle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/missing_spec_returns_error
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn analyze_feature(feature_dir: &Path, project_root: &Path) -> Result<AnalysisReport>`

# Calls

- [parse_spec](../../../../functions/src/core/spec_parser/parse_spec.md)
- [load_constitution](../../../../functions/src/core/constitution/load_constitution.md)
- [check_plan_compliance](../../../../functions/src/core/constitution/check_plan_compliance.md)
- [count_tasks](../../../../functions/src/core/task_generator/count_tasks.md)
- [structural_cross_check](../../../../functions/src/core/analyzer/structural_cross_check.md)
- [build_trace_graph](../../../../functions/src/core/artifact_graph/build_trace_graph.md)
- [compute_drift](../../../../functions/src/core/analyzer/compute_drift.md)
- [collect_evidence](../../../../functions/src/core/evidence/collect_evidence.md)

# Called by

- [run](../../../../functions/src/cli/analyze/run.md)
- [fully_traced_artifacts_high_score](../../../../functions/src/core/analyzer/fully_traced_artifacts_high_score.md)
- [missing_plan_is_high_finding](../../../../functions/src/core/analyzer/missing_plan_is_high_finding.md)
- [orphan_tasks_medium_finding](../../../../functions/src/core/analyzer/orphan_tasks_medium_finding.md)
- [constitution_violation_is_critical](../../../../functions/src/core/analyzer/constitution_violation_is_critical.md)
- [analyze_does_not_modify_files](../../../../functions/src/core/analyzer/analyze_does_not_modify_files.md)
- [remediation_suggestions_present](../../../../functions/src/core/analyzer/remediation_suggestions_present.md)
- [structural_cross_check_is_none_without_a_bundle](../../../../functions/src/core/analyzer/structural_cross_check_is_none_without_a_bundle.md)
- [structural_cross_check_flags_unknown_backtick_symbol](../../../../functions/src/core/analyzer/structural_cross_check_flags_unknown_backtick_symbol.md)
- [structural_cross_check_accepts_a_real_symbol](../../../../functions/src/core/analyzer/structural_cross_check_accepts_a_real_symbol.md)
- [structural_cross_check_ignores_bare_config_filenames_in_backticks](../../../../functions/src/core/analyzer/structural_cross_check_ignores_bare_config_filenames_in_backticks.md)
- [structural_cross_check_flags_existing_file_missing_from_a_stale_bundle](../../../../functions/src/core/analyzer/structural_cross_check_flags_existing_file_missing_from_a_stale_bundle.md)
- [structural_cross_check_ignores_files_that_do_not_exist_yet](../../../../functions/src/core/analyzer/structural_cross_check_ignores_files_that_do_not_exist_yet.md)
- [format_report_omits_structural_section_without_a_bundle](../../../../functions/src/core/analyzer/format_report_omits_structural_section_without_a_bundle.md)
- [format_report_includes_structural_section_with_a_bundle](../../../../functions/src/core/analyzer/format_report_includes_structural_section_with_a_bundle.md)
- [missing_spec_returns_error](../../../../functions/src/core/analyzer/missing_spec_returns_error.md)
