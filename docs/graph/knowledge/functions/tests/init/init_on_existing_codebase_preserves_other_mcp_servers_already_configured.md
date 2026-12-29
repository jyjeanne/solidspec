---
type: Rust Function
title: init_on_existing_codebase_preserves_other_mcp_servers_already_configured
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/init.rs#L184-L211
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:66b5c1ab08e32dbd6a680eacacc3b529553629f43cf0eaea74839f5f39bb08fd
x-okf-rs-body-hash: sha256:502e161ce17ab3ae7c3df81a520460562a74b9e73c1eb2ec20631d6046189b64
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

`fn init_on_existing_codebase_preserves_other_mcp_servers_already_configured()`

# Calls

- [with_claude_dir](../../../functions/tests/init/with_claude_dir.md)
- [from_str](../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
