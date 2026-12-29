---
type: Rust Function
title: adjust_script_paths
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L42-L44
x-okf-rs-fingerprint: sha256:58f38ed85e125e8e7526aa4e0a6509ecc0cef2b8dfccabeb2a53fe69f20cc931
x-okf-rs-body-hash: sha256:ab702f132ca30fbbc3b6560536e84329c5548f9938a0af8c0d017e183aab28e2
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/formats/adjust_script_paths_replaces
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/already_adjusted_paths_not_double_adjusted
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn adjust_script_paths(content: &str) -> String`

# Called by

- [adjust_script_paths_replaces](../../../../functions/src/agents/formats/adjust_script_paths_replaces.md)
- [already_adjusted_paths_not_double_adjusted](../../../../functions/src/agents/formats/already_adjusted_paths_not_double_adjusted.md)
- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
