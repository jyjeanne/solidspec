---
type: Rust Function
title: register_all_schema_spcx_commands
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L694-L701
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6cd00b720d25d9b73451d94920f7e21ae1c9dceb15c3055fa1b852abc68f6c0c
x-okf-rs-body-hash: sha256:4303bd43a4202b6a7362132e0ffa3e765981761445dd91886a545fa79c850013
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_all_schema_spcx_commands_covers_every_builtin_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/per_schema_spcx_bodies_actually_differ_by_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/other_agents_get_flat_per_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_removes_per_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/default_schema_named_outside_the_7_builtins_still_gets_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_removes_custom_named_default_schema_spcx_commands_too
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn register_all_schema_spcx_commands( project_root: &Path, agent: &AgentConfig, default_schema_name: &str, ) -> Result<()>`

# Calls

- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)

# Called by

- [register_all_schema_spcx_commands_covers_every_builtin_schema](../../../../functions/src/agents/registry/register_all_schema_spcx_commands_covers_every_builtin_schema.md)
- [per_schema_spcx_bodies_actually_differ_by_schema](../../../../functions/src/agents/registry/per_schema_spcx_bodies_actually_differ_by_schema.md)
- [other_agents_get_flat_per_schema_spcx_commands](../../../../functions/src/agents/registry/other_agents_get_flat_per_schema_spcx_commands.md)
- [unregister_removes_per_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_removes_per_schema_spcx_commands.md)
- [default_schema_named_outside_the_7_builtins_still_gets_spcx_commands](../../../../functions/src/agents/registry/default_schema_named_outside_the_7_builtins_still_gets_spcx_commands.md)
- [unregister_removes_custom_named_default_schema_spcx_commands_too](../../../../functions/src/agents/registry/unregister_removes_custom_named_default_schema_spcx_commands_too.md)
