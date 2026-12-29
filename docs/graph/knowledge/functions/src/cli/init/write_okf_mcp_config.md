---
type: Rust Function
title: write_okf_mcp_config
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L195-L234
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:60d134129b9d6202c5320ba8d00e31e48a3b0b217b9fd413862320459e01f37b
x-okf-rs-body-hash: sha256:70175b7dec96e701283f09eac5170bf2ea2129954f7e6427c96f876fb8021c8d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/init/generate_knowledge_graph_and_mcp_config
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_okf_mcp_config(project_dir: &Path) -> Result<()>`

# Calls

- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)

# Called by

- [generate_knowledge_graph_and_mcp_config](../../../../functions/src/cli/init/generate_knowledge_graph_and_mcp_config.md)
