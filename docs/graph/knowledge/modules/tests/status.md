---
type: Rust Module
title: status
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: tests/status.rs#L1-L253
x-okf-rs-fingerprint: sha256:09f645fe776d328520d299d839e699f709ead72d7d93c1fa60a24d3947bd311d
x-okf-rs-body-hash: sha256:c9a1f5b90af4d4a55106e27daac03f705fb8423e719352b9260321da846d6d6c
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

- [status_shows_artifacts_after_pipeline_scaffold](../../functions/tests/status/status_shows_artifacts_after_pipeline_scaffold.md)
- [status_with_minimal_schema](../../functions/tests/status/status_with_minimal_schema.md)
- [status_fails_in_non_solidspec_dir](../../functions/tests/status/status_fails_in_non_solidspec_dir.md)
- [status_warns_instead_of_panicking_on_cyclic_schema](../../functions/tests/status/status_warns_instead_of_panicking_on_cyclic_schema.md)
- [unchecked_tasks_keep_implement_open_and_do_not_suggest_ship](../../functions/tests/status/unchecked_tasks_keep_implement_open_and_do_not_suggest_ship.md)
- [ship_is_not_suggested_before_apex_or_tdd_phases_are_done](../../functions/tests/status/ship_is_not_suggested_before_apex_or_tdd_phases_are_done.md)
- [an_empty_refactor_report_does_not_finish_the_tdd_workflow](../../functions/tests/status/an_empty_refactor_report_does_not_finish_the_tdd_workflow.md)

# Imports

- `assert_cmd::Command`
- `predicates::prelude::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../packages/solidspec.md)
