---
type: Rust Function
title: with_claude_dir
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/init.rs#L20-L22
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d4886e0adcbb8feb4648b0c41c4defa1763fb8d26ed20b1a42088d2f39be1799
x-okf-rs-body-hash: sha256:e80d5e39ed9de954198871120997733046cf95cf1c4ff79fbc75d5c7c45696d6
x-okf-rs-relationships:
  called_by:
  - target: functions/tests/init/init_without_schema_defaults_to_minimal_and_persists_it
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_with_schema_flag_persists_the_chosen_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_with_unknown_schema_fails_before_writing_any_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_registers_spcx_commands_matching_the_chosen_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_registers_namespaced_spcx_commands_for_every_builtin_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_on_empty_directory_skips_knowledge_graph_generation
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_on_existing_codebase_generates_knowledge_graph_and_mcp_config
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_on_existing_codebase_preserves_other_mcp_servers_already_configured
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/go_and_continue_use_the_projects_stored_default_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_leaves_an_unparseable_mcp_config_untouched
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/rerunning_init_preserves_the_existing_config
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_does_not_replace_a_config_it_cannot_parse
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/a_custom_schema_works_from_init_to_the_pipeline
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn with_claude_dir(dir: &std::path::Path)`

# Called by

- [init_without_schema_defaults_to_minimal_and_persists_it](../../../functions/tests/init/init_without_schema_defaults_to_minimal_and_persists_it.md)
- [init_with_schema_flag_persists_the_chosen_schema](../../../functions/tests/init/init_with_schema_flag_persists_the_chosen_schema.md)
- [init_with_unknown_schema_fails_before_writing_any_files](../../../functions/tests/init/init_with_unknown_schema_fails_before_writing_any_files.md)
- [init_registers_spcx_commands_matching_the_chosen_schema](../../../functions/tests/init/init_registers_spcx_commands_matching_the_chosen_schema.md)
- [init_registers_namespaced_spcx_commands_for_every_builtin_schema](../../../functions/tests/init/init_registers_namespaced_spcx_commands_for_every_builtin_schema.md)
- [init_on_empty_directory_skips_knowledge_graph_generation](../../../functions/tests/init/init_on_empty_directory_skips_knowledge_graph_generation.md)
- [init_on_existing_codebase_generates_knowledge_graph_and_mcp_config](../../../functions/tests/init/init_on_existing_codebase_generates_knowledge_graph_and_mcp_config.md)
- [init_on_existing_codebase_preserves_other_mcp_servers_already_configured](../../../functions/tests/init/init_on_existing_codebase_preserves_other_mcp_servers_already_configured.md)
- [go_and_continue_use_the_projects_stored_default_schema](../../../functions/tests/init/go_and_continue_use_the_projects_stored_default_schema.md)
- [init_leaves_an_unparseable_mcp_config_untouched](../../../functions/tests/init/init_leaves_an_unparseable_mcp_config_untouched.md)
- [rerunning_init_preserves_the_existing_config](../../../functions/tests/init/rerunning_init_preserves_the_existing_config.md)
- [init_does_not_replace_a_config_it_cannot_parse](../../../functions/tests/init/init_does_not_replace_a_config_it_cannot_parse.md)
- [a_custom_schema_works_from_init_to_the_pipeline](../../../functions/tests/init/a_custom_schema_works_from_init_to_the_pipeline.md)
