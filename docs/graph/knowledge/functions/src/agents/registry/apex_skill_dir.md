---
type: Rust Function
title: apex_skill_dir
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L393-L400
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:843de403ed76974f43b2bdb8a4a10511662c14cfc2e728b4884caece973e87c6
x-okf-rs-body-hash: sha256:9e14b9d61e03fa771221c7cd69caafc32b4b019b89eeaf6fabff096cb6dee8f0
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/registry/register_apex_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_apex_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/apex_skill_dir_returns_correct_paths
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn apex_skill_dir(agent_id: &str, project_root: &Path) -> Option<PathBuf>`

# Called by

- [register_apex_skill](../../../../functions/src/agents/registry/register_apex_skill.md)
- [unregister_apex_skill](../../../../functions/src/agents/registry/unregister_apex_skill.md)
- [apex_skill_dir_returns_correct_paths](../../../../functions/src/agents/registry/apex_skill_dir_returns_correct_paths.md)
