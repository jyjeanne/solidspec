---
type: Rust Function
title: unregister_apex_skill
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L420-L427
x-okf-rs-fingerprint: sha256:97886a62efa94b76d0ca05d15d14a382def00355c11da5eca69cd12f27fb2e0f
x-okf-rs-body-hash: sha256:db22c1e39687bcda0e4141c1390155d04f46b5812d8db18e7dc63b0dc351d83b
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/apex_skill_dir
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_apex_skill_removes_directory
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_apex_skill_is_idempotent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn unregister_apex_skill(agent_id: &str, project_root: &Path) -> Result<()>`

# Calls

- [apex_skill_dir](../../../../functions/src/agents/registry/apex_skill_dir.md)

# Called by

- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
- [unregister_apex_skill_removes_directory](../../../../functions/src/agents/registry/unregister_apex_skill_removes_directory.md)
- [unregister_apex_skill_is_idempotent](../../../../functions/src/agents/registry/unregister_apex_skill_is_idempotent.md)
