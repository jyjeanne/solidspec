---
type: Rust Function
title: setup_constitution
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L632-L639
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:18ee20a457e40531956be3796ef9366b92c83a5d8809dcf483f2f0a96605c607
x-okf-rs-body-hash: sha256:65f01398a2bdd69ae21f6c4d74144b9bb1ff337f7589931a448c47e001042244
x-okf-rs-relationships:
  called_by:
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
---

# Signature

`fn setup_constitution(project_root: &Path)`

# Called by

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
