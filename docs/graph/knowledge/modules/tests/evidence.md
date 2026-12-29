---
type: Rust Module
title: evidence
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: tests/evidence.rs#L1-L211
x-okf-rs-fingerprint: sha256:4a5791bd4a8ac835cedf273a6a0565ac8cc0c59b901e7204b4a5a359ac4b2ca7
x-okf-rs-body-hash: sha256:62021e275cbb8ce8215ff48a6d54a4110721b98f56f40b6365a7b9591838f6e4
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
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [setup_project](../../functions/tests/evidence/setup_project.md)
- [write_intent](../../functions/tests/evidence/write_intent.md)
- [write_implemented_test](../../functions/tests/evidence/write_implemented_test.md)
- [evidence_fails_without_intent_md](../../functions/tests/evidence/evidence_fails_without_intent_md.md)
- [evidence_prints_criteria_table_and_writes_report](../../functions/tests/evidence/evidence_prints_criteria_table_and_writes_report.md)
- [evidence_report_contains_criteria_table](../../functions/tests/evidence/evidence_report_contains_criteria_table.md)
- [evidence_update_rewrites_intent_status](../../functions/tests/evidence/evidence_update_rewrites_intent_status.md)
- [status_shows_evidence_artifact_in_idsd_schema](../../functions/tests/evidence/status_shows_evidence_artifact_in_idsd_schema.md)
- [evidence_counts_implemented_javascript_and_generic_tests](../../functions/tests/evidence/evidence_counts_implemented_javascript_and_generic_tests.md)

# Imports

- `assert_cmd::Command`
- `predicates::prelude::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../packages/solidspec.md)
