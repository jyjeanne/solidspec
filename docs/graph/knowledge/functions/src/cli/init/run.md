---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L14-L143
x-okf-rs-fingerprint: sha256:8e66ed5db632d483137773c8fadefb70d5f96f71d8fa466dc9c94045b52428f6
x-okf-rs-body-hash: sha256:976e81a917ef8aa902e3334eea200bb6356e10a3e388b495ee446d3a00a956bf
x-okf-rs-relationships:
  calls:
  - target: functions/src/cli/init/resolve_project_dir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/has_existing_codebase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/resolve_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/create_directory_structure
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/set_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/RootConfig/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/templates/copy_embedded_templates
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/generate_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/generate_agent_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/InitOptions/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/git/is_git_repo
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/git/init_repo
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/generate_knowledge_graph_and_mcp_config
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/load_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run( name: Option<String>, here: bool, no_git: bool, _force: bool, agent: Option<String>, schema_name: Option<String>, ) -> Result<()>`

# Calls

- [resolve_project_dir](../../../../functions/src/cli/init/resolve_project_dir.md)
- [has_existing_codebase](../../../../functions/src/cli/init/has_existing_codebase.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [resolve_schema](../../../../functions/src/core/schema/resolve_schema.md)
- [create_directory_structure](../../../../functions/src/cli/init/create_directory_structure.md)
- [set_schema](../../../../functions/src/config/RootConfig/set_schema.md)
- [new](../../../../functions/src/config/RootConfig/new.md)
- [save](../../../../functions/src/config/RootConfig/save.md)
- [copy_embedded_templates](../../../../functions/src/templates/copy_embedded_templates.md)
- [copy_embedded_scripts](../../../../functions/src/templates/copy_embedded_scripts.md)
- [generate_constitution](../../../../functions/src/cli/init/generate_constitution.md)
- [generate_agent_file](../../../../functions/src/cli/init/generate_agent_file.md)
- [register_all](../../../../functions/src/agents/registry/register_all.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [save](../../../../functions/src/config/InitOptions/save.md)
- [is_git_repo](../../../../functions/src/core/git/is_git_repo.md)
- [init_repo](../../../../functions/src/core/git/init_repo.md)
- [generate_knowledge_graph_and_mcp_config](../../../../functions/src/cli/init/generate_knowledge_graph_and_mcp_config.md)
- [load_registry](../../../../functions/src/extensions/manager/load_registry.md)
- [fire_hooks](../../../../functions/src/extensions/hooks/fire_hooks.md)
