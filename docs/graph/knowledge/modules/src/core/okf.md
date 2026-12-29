---
type: Rust Module
title: okf
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L1-L390
x-okf-rs-fingerprint: sha256:4343506a8fa2dfeaa174a11401a4c2204386d6ac01c2a3e9ef063f81ae7d08be
x-okf-rs-body-hash: sha256:2932b0fc79721f7ae0c2ef29a0250b02a0a0f292d1a244c09198af3fb0310185
x-okf-rs-relationships:
  imports:
  - target: external/std-collections-btreemap-hashset
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-path-path
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/okf-parser-conceptkind
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [GenerateReport](../../../classes/src/core/okf/GenerateReport.md)
- [generate](../../../functions/src/core/okf/generate.md)
- [generate_with](../../../functions/src/core/okf/generate_with.md)
- [validate](../../../functions/src/core/okf/validate.md)
- [refresh_if_present](../../../functions/src/core/okf/refresh_if_present.md)
- [validation_should_fail](../../../functions/src/core/okf/validation_should_fail.md)
- [BundleIndex](../../../classes/src/core/okf/BundleIndex.md)
- [load](../../../functions/src/core/okf/BundleIndex/load.md)
- [has_file](../../../functions/src/core/okf/BundleIndex/has_file.md)
- [has_symbol](../../../functions/src/core/okf/BundleIndex/has_symbol.md)
- [write_sample_project](../../../functions/src/core/okf/write_sample_project.md)
- [bundle_index_load_returns_none_when_bundle_missing](../../../functions/src/core/okf/bundle_index_load_returns_none_when_bundle_missing.md)
- [bundle_index_knows_generated_files_and_symbols](../../../functions/src/core/okf/bundle_index_knows_generated_files_and_symbols.md)
- [refresh_if_present_is_none_without_a_bundle](../../../functions/src/core/okf/refresh_if_present_is_none_without_a_bundle.md)
- [refresh_if_present_regenerates_an_existing_bundle_in_place](../../../functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place.md)
- [generate_writes_a_bundle_with_expected_concepts](../../../functions/src/core/okf/generate_writes_a_bundle_with_expected_concepts.md)
- [generate_is_incremental_on_a_second_run](../../../functions/src/core/okf/generate_is_incremental_on_a_second_run.md)
- [generate_preserves_hand_edited_bundle_bodies](../../../functions/src/core/okf/generate_preserves_hand_edited_bundle_bodies.md)
- [deleted_symbols_kept_without_git_history_are_reported_and_prunable](../../../functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable.md)
- [deleted_symbols_kept_after_an_incomplete_scan_are_reported](../../../functions/src/core/okf/deleted_symbols_kept_after_an_incomplete_scan_are_reported.md)
- [validate_reports_no_issues_for_a_freshly_generated_bundle](../../../functions/src/core/okf/validate_reports_no_issues_for_a_freshly_generated_bundle.md)

# Imports

- `std::collections::{BTreeMap, HashSet}`
- `std::path::Path`
- `anyhow::{Context, Result}`
- `okf_parser::ConceptKind`
- `super::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../../packages/solidspec.md)
