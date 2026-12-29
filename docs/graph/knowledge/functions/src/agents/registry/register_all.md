---
type: Rust Function
title: register_all
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L604-L650
x-okf-rs-fingerprint: sha256:f556f47c689982ce3ba92f636fbed34042e22335c6749fc68fd6e41735449a27
x-okf-rs-body-hash: sha256:0bbe998e062562b6c690f7c4224c61b669e17ad1a314ac562e8edb4c9dfe5101
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_apex_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/detect_agents
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_all_with_specific_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_with_invalid_agent_returns_error
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_auto_detect
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_also_registers_apex_skill_for_claude
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_registers_per_schema_spcx_commands_too
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/upgrade/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn register_all( project_root: &Path, target_agent: Option<&str>, schema_name: &str, ) -> Result<Vec<String>>`

# Calls

- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
- [register_apex_skill](../../../../functions/src/agents/registry/register_apex_skill.md)
- [detect_agents](../../../../functions/src/agents/registry/detect_agents.md)

# Called by

- [register_all_with_specific_agent](../../../../functions/src/agents/registry/register_all_with_specific_agent.md)
- [register_all_with_invalid_agent_returns_error](../../../../functions/src/agents/registry/register_all_with_invalid_agent_returns_error.md)
- [register_all_auto_detect](../../../../functions/src/agents/registry/register_all_auto_detect.md)
- [register_all_also_registers_apex_skill_for_claude](../../../../functions/src/agents/registry/register_all_also_registers_apex_skill_for_claude.md)
- [register_all_registers_per_schema_spcx_commands_too](../../../../functions/src/agents/registry/register_all_registers_per_schema_spcx_commands_too.md)
- [run](../../../../functions/src/cli/init/run.md)
- [run](../../../../functions/src/cli/upgrade/run.md)
