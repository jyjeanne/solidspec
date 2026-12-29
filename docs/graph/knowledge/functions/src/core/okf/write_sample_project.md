---
type: Rust Function
title: write_sample_project
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L217-L223
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6c9717d5f5e8818e93f83eca4a718fccf1c819e7df49ed209d1f2892fa9b6d95
x-okf-rs-body-hash: sha256:4bd7fcc2f59bae722f4a182de6e4a696f8b5c6a5d04b3573ffe0976574172959
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/okf/bundle_index_knows_generated_files_and_symbols
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/refresh_if_present_is_none_without_a_bundle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/generate_writes_a_bundle_with_expected_concepts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/generate_is_incremental_on_a_second_run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/generate_preserves_hand_edited_bundle_bodies
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/validate_reports_no_issues_for_a_freshly_generated_bundle
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_sample_project(dir: &Path)`

# Called by

- [bundle_index_knows_generated_files_and_symbols](../../../../functions/src/core/okf/bundle_index_knows_generated_files_and_symbols.md)
- [refresh_if_present_is_none_without_a_bundle](../../../../functions/src/core/okf/refresh_if_present_is_none_without_a_bundle.md)
- [refresh_if_present_regenerates_an_existing_bundle_in_place](../../../../functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place.md)
- [generate_writes_a_bundle_with_expected_concepts](../../../../functions/src/core/okf/generate_writes_a_bundle_with_expected_concepts.md)
- [generate_is_incremental_on_a_second_run](../../../../functions/src/core/okf/generate_is_incremental_on_a_second_run.md)
- [generate_preserves_hand_edited_bundle_bodies](../../../../functions/src/core/okf/generate_preserves_hand_edited_bundle_bodies.md)
- [validate_reports_no_issues_for_a_freshly_generated_bundle](../../../../functions/src/core/okf/validate_reports_no_issues_for_a_freshly_generated_bundle.md)
