---
type: Rust Function
title: detect_agents
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L114-L132
x-okf-rs-fingerprint: sha256:d7b4b62daa5cb87f21995812fbcea0075d04b2774394333065da607b73a9a6cd
x-okf-rs-body-hash: sha256:0860241d660ca9a068a4971ed6bc278fc17cc1a95bd50eb9d7b84e14a28b6ab4
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/find_binary
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/detect_claude_when_dir_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/detect_multiple_agents
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/empty_repo_detects_nothing
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn detect_agents(project_root: &Path) -> Vec<DetectedAgent>`

# Calls

- [find_binary](../../../../functions/src/agents/registry/find_binary.md)

# Called by

- [register_all](../../../../functions/src/agents/registry/register_all.md)
- [detect_claude_when_dir_exists](../../../../functions/src/agents/registry/detect_claude_when_dir_exists.md)
- [detect_multiple_agents](../../../../functions/src/agents/registry/detect_multiple_agents.md)
- [empty_repo_detects_nothing](../../../../functions/src/agents/registry/empty_repo_detects_nothing.md)
