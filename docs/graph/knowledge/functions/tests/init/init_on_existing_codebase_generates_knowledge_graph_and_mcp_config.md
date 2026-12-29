---
type: Rust Function
title: init_on_existing_codebase_generates_knowledge_graph_and_mcp_config
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/init.rs#L151-L181
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d91d49a0665aee4f8cd1ee3ecf2e90a98e83a84b1d41dd59a17035336d57382b
x-okf-rs-body-hash: sha256:cb4acae60512e873606358770198f4c3d0acf3255c34fc858f6bbdba15626a27
x-okf-rs-relationships:
  calls:
  - target: functions/tests/init/with_claude_dir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn init_on_existing_codebase_generates_knowledge_graph_and_mcp_config()`

# Calls

- [with_claude_dir](../../../functions/tests/init/with_claude_dir.md)
- [from_str](../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
