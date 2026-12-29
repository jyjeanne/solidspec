---
type: Rust Function
title: append_continues_from_last_id
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/checklist.rs#L127-L133
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f7b806f73d39c9c12a2af639d341c462e788ad3a40640395434090d8e1500baa
x-okf-rs-body-hash: sha256:37b97db6ed0ea4877ff944036b267b7398b30b8aa4680fce65af134625a9ee64
x-okf-rs-relationships:
  calls:
  - target: functions/src/cli/checklist/find_last_chk_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/generate_append_items
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn append_continues_from_last_id()`

# Calls

- [find_last_chk_id](../../../../functions/src/cli/checklist/find_last_chk_id.md)
- [generate_append_items](../../../../functions/src/cli/checklist/generate_append_items.md)
