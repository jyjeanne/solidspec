---
type: Rust Module
title: init
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/init.rs#L1-L369
x-okf-rs-fingerprint: sha256:4456a7cd6515a1ac767ff35f3bad805047ac35ec658dbe91bf5147d7486e5f60
x-okf-rs-body-hash: sha256:05f6f880f9e0132a6a43b78251518aa300fa1bb11d675b0a12aa35b8eece45ea
x-okf-rs-relationships:
  imports:
  - target: external/predicates-prelude
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  - target: external/common-solidspec
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [with_claude_dir](../../functions/tests/init/with_claude_dir.md)
- [init_without_schema_defaults_to_minimal_and_persists_it](../../functions/tests/init/init_without_schema_defaults_to_minimal_and_persists_it.md)
- [init_with_schema_flag_persists_the_chosen_schema](../../functions/tests/init/init_with_schema_flag_persists_the_chosen_schema.md)
- [init_with_unknown_schema_fails_before_writing_any_files](../../functions/tests/init/init_with_unknown_schema_fails_before_writing_any_files.md)
- [init_registers_spcx_commands_matching_the_chosen_schema](../../functions/tests/init/init_registers_spcx_commands_matching_the_chosen_schema.md)
- [init_registers_namespaced_spcx_commands_for_every_builtin_schema](../../functions/tests/init/init_registers_namespaced_spcx_commands_for_every_builtin_schema.md)
- [init_on_empty_directory_skips_knowledge_graph_generation](../../functions/tests/init/init_on_empty_directory_skips_knowledge_graph_generation.md)
- [init_on_existing_codebase_generates_knowledge_graph_and_mcp_config](../../functions/tests/init/init_on_existing_codebase_generates_knowledge_graph_and_mcp_config.md)
- [init_on_existing_codebase_preserves_other_mcp_servers_already_configured](../../functions/tests/init/init_on_existing_codebase_preserves_other_mcp_servers_already_configured.md)
- [go_and_continue_use_the_projects_stored_default_schema](../../functions/tests/init/go_and_continue_use_the_projects_stored_default_schema.md)
- [init_leaves_an_unparseable_mcp_config_untouched](../../functions/tests/init/init_leaves_an_unparseable_mcp_config_untouched.md)
- [rerunning_init_preserves_the_existing_config](../../functions/tests/init/rerunning_init_preserves_the_existing_config.md)
- [init_does_not_replace_a_config_it_cannot_parse](../../functions/tests/init/init_does_not_replace_a_config_it_cannot_parse.md)
- [a_custom_schema_works_from_init_to_the_pipeline](../../functions/tests/init/a_custom_schema_works_from_init_to_the_pipeline.md)

# Imports

- `predicates::prelude::*`
- `tempfile::TempDir`
- `common::solidspec`

# Member of

- [solidspec](../../packages/solidspec.md)
