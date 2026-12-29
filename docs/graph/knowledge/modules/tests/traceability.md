---
type: Rust Module
title: traceability
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:08:58Z"
x-okf-rs-source: tests/traceability.rs#L1-L373
x-okf-rs-fingerprint: sha256:5db639616809dab479a714749e2b9da4e9937beabebced901cd580914c871c85
x-okf-rs-body-hash: sha256:782a7c47b7d594be79f458a5f10bdae7746b3925c94643382e6ac61bda6552f4
x-okf-rs-relationships:
  imports:
  - target: external/assert-cmd-command
    resolved_by: tree-sitter
    confidence: exact
  - target: external/predicates-prelude
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  - target: external/common-first-feature-dir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [solidspec](../../functions/tests/traceability/solidspec.md)
- [init_project](../../functions/tests/traceability/init_project.md)
- [write](../../functions/tests/traceability/write.md)
- [setup_full_idsd_feature](../../functions/tests/traceability/setup_full_idsd_feature.md)
- [idsd_pipeline_scaffold_creates_all_artifacts](../../functions/tests/traceability/idsd_pipeline_scaffold_creates_all_artifacts.md)
- [analyze_prints_traceability_chain_tree](../../functions/tests/traceability/analyze_prints_traceability_chain_tree.md)
- [trace_tree_shows_task_to_test_links](../../functions/tests/traceability/trace_tree_shows_task_to_test_links.md)
- [orphaned_requirement_produces_high_finding](../../functions/tests/traceability/orphaned_requirement_produces_high_finding.md)
- [analyze_shows_intent_coverage_with_intent_md](../../functions/tests/traceability/analyze_shows_intent_coverage_with_intent_md.md)
- [evidence_update_reflects_in_intent_md_status](../../functions/tests/traceability/evidence_update_reflects_in_intent_md_status.md)
- [sdd_pipeline_produces_no_idsd_artifacts](../../functions/tests/traceability/sdd_pipeline_produces_no_idsd_artifacts.md)
- [analyze_without_intent_md_omits_idsd_metrics](../../functions/tests/traceability/analyze_without_intent_md_omits_idsd_metrics.md)

# Imports

- `assert_cmd::Command`
- `predicates::prelude::*`
- `tempfile::TempDir`
- `common::first_feature_dir`

# Member of

- [solidspec](../../packages/solidspec.md)
