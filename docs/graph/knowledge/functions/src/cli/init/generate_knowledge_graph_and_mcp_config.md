---
type: Rust Function
title: generate_knowledge_graph_and_mcp_config
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L161-L186
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:69a5bfb04d0e02f74793c4d98652a52dcab3b2ac2b9e0b3c6592593baf1a3f08
x-okf-rs-body-hash: sha256:9d743dcb2dc754f45bb6dd6cb14b9523954d6332b8f135b4134b45c60dcb1800
x-okf-rs-relationships:
  calls:
  - target: functions/src/cli/init/write_okf_mcp_config
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn generate_knowledge_graph_and_mcp_config(project_dir: &Path)`

# Calls

- [write_okf_mcp_config](../../../../functions/src/cli/init/write_okf_mcp_config.md)

# Called by

- [run](../../../../functions/src/cli/init/run.md)
