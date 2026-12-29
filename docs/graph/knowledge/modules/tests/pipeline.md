---
type: Rust Module
title: pipeline
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: tests/pipeline.rs#L1-L842
x-okf-rs-fingerprint: sha256:9ae617531311072d1c663a66c71e83990a9da92de96e33b91d0d856e6c456928
x-okf-rs-body-hash: sha256:1b935c7f9d3532ded858048c03e976e46ca2a6bc0410d9a36945bda8f8d2bea8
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
  - target: external/common-first-feature-dir-project-with-fake-agent
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [setup_project](../../functions/tests/pipeline/setup_project.md)
- [full_pipeline_scaffold_generates_all_artifacts](../../functions/tests/pipeline/full_pipeline_scaffold_generates_all_artifacts.md)
- [pipeline_status_shows_artifact_table](../../functions/tests/pipeline/pipeline_status_shows_artifact_table.md)
- [pipeline_dry_run_output_contains_dry_run_marker](../../functions/tests/pipeline/pipeline_dry_run_output_contains_dry_run_marker.md)
- [pipeline_idsd_generates_intent_before_spec](../../functions/tests/pipeline/pipeline_idsd_generates_intent_before_spec.md)
- [pipeline_new_ignores_stale_feature_env_var](../../functions/tests/pipeline/pipeline_new_ignores_stale_feature_env_var.md)
- [pipeline_intent_apex_uses_single_feature_dir](../../functions/tests/pipeline/pipeline_intent_apex_uses_single_feature_dir.md)
- [pipeline_sdd_unchanged_no_intent_md](../../functions/tests/pipeline/pipeline_sdd_unchanged_no_intent_md.md)
- [pipeline_dry_run_respects_custom_schema_generates_override](../../functions/tests/pipeline/pipeline_dry_run_respects_custom_schema_generates_override.md)
- [pipeline_refreshes_an_existing_knowledge_graph_after_implement](../../functions/tests/pipeline/pipeline_refreshes_an_existing_knowledge_graph_after_implement.md)
- [pipeline_never_creates_a_knowledge_graph_that_did_not_already_exist](../../functions/tests/pipeline/pipeline_never_creates_a_knowledge_graph_that_did_not_already_exist.md)
- [pipeline_refreshes_the_knowledge_graph_after_apex_too](../../functions/tests/pipeline/pipeline_refreshes_the_knowledge_graph_after_apex_too.md)
- [pipeline_refreshes_the_knowledge_graph_after_tdd_refactor_too](../../functions/tests/pipeline/pipeline_refreshes_the_knowledge_graph_after_tdd_refactor_too.md)
- [continue_adds_a_missing_intent_to_the_same_feature](../../functions/tests/pipeline/continue_adds_a_missing_intent_to_the_same_feature.md)
- [agent_cli_receives_the_whole_multi_line_prompt](../../functions/tests/pipeline/agent_cli_receives_the_whole_multi_line_prompt.md)
- [failed_agent_is_logged_as_failed_and_exits_non_zero](../../functions/tests/pipeline/failed_agent_is_logged_as_failed_and_exits_non_zero.md)
- [tasks_refuses_to_replace_an_existing_file_without_force](../../functions/tests/pipeline/tasks_refuses_to_replace_an_existing_file_without_force.md)
- [continue_retries_failed_agent_phases_but_not_hand_edited_ones](../../functions/tests/pipeline/continue_retries_failed_agent_phases_but_not_hand_edited_ones.md)
- [plan_and_tests_keep_existing_files_without_force](../../functions/tests/pipeline/plan_and_tests_keep_existing_files_without_force.md)

# Imports

- `assert_cmd::Command`
- `predicates::prelude::*`
- `tempfile::TempDir`
- `common::{first_feature_dir, project_with_fake_agent}`

# Member of

- [solidspec](../../packages/solidspec.md)
