---
type: Rust Function
title: generate_bundle_for
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L935-L939
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b708fe31c5207ec450b19f197ae1e204b25e264209a7dc2e6eed841421a6ffad
x-okf-rs-body-hash: sha256:bcb919c687069870072c8ab2372fa23d47d0a639896b37bed3daab7f24cc96c3
x-okf-rs-relationships:
  called_by:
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
  - target: functions/src/core/analyzer/format_report_includes_structural_section_with_a_bundle
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn generate_bundle_for(project_root: &Path) -> std::path::PathBuf`

# Called by

- [structural_cross_check_flags_unknown_backtick_symbol](../../../../functions/src/core/analyzer/structural_cross_check_flags_unknown_backtick_symbol.md)
- [structural_cross_check_accepts_a_real_symbol](../../../../functions/src/core/analyzer/structural_cross_check_accepts_a_real_symbol.md)
- [structural_cross_check_ignores_bare_config_filenames_in_backticks](../../../../functions/src/core/analyzer/structural_cross_check_ignores_bare_config_filenames_in_backticks.md)
- [structural_cross_check_flags_existing_file_missing_from_a_stale_bundle](../../../../functions/src/core/analyzer/structural_cross_check_flags_existing_file_missing_from_a_stale_bundle.md)
- [structural_cross_check_ignores_files_that_do_not_exist_yet](../../../../functions/src/core/analyzer/structural_cross_check_ignores_files_that_do_not_exist_yet.md)
- [format_report_includes_structural_section_with_a_bundle](../../../../functions/src/core/analyzer/format_report_includes_structural_section_with_a_bundle.md)
