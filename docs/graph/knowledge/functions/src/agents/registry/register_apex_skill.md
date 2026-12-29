---
type: Rust Function
title: register_apex_skill
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L404-L412
x-okf-rs-fingerprint: sha256:7758a58162282b75c423df625b7941eeafe7adee079a61996d3556bd54922fc0
x-okf-rs-body-hash: sha256:43a34160c920637265a2304b7b6146b7a908d1059ba39e3fec12340ee90ff74d
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/apex_skill_dir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/extract_skill
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_apex_skill_creates_files_for_claude
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_apex_skill_returns_false_for_unsupported_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_apex_skill_removes_directory
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_removes_apex_skill_directory
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn register_apex_skill(agent_id: &str, project_root: &Path) -> Result<bool>`

# Calls

- [apex_skill_dir](../../../../functions/src/agents/registry/apex_skill_dir.md)
- [extract_skill](../../../../functions/src/core/apex/extract_skill.md)

# Called by

- [register_all](../../../../functions/src/agents/registry/register_all.md)
- [register_apex_skill_creates_files_for_claude](../../../../functions/src/agents/registry/register_apex_skill_creates_files_for_claude.md)
- [register_apex_skill_returns_false_for_unsupported_agent](../../../../functions/src/agents/registry/register_apex_skill_returns_false_for_unsupported_agent.md)
- [unregister_apex_skill_removes_directory](../../../../functions/src/agents/registry/unregister_apex_skill_removes_directory.md)
- [unregister_removes_apex_skill_directory](../../../../functions/src/agents/registry/unregister_removes_apex_skill_directory.md)
