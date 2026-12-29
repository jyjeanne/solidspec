---
type: Rust Function
title: generate_append_items
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/checklist.rs#L87-L101
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8641a5b9a412a0b1fa3e537cbb5d73f4a36e6e8c87dc26f9dcea80da69c11488
x-okf-rs-body-hash: sha256:db3665ec202e3ced791bcd1ba2976cf2e20e737937960e96c7b8dba080f40489
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/append_items_start_from_given_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/append_continues_from_last_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/checklist_items_match_format
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn generate_append_items(start_id: u32) -> String`

# Called by

- [run](../../../../functions/src/cli/checklist/run.md)
- [append_items_start_from_given_id](../../../../functions/src/cli/checklist/append_items_start_from_given_id.md)
- [append_continues_from_last_id](../../../../functions/src/cli/checklist/append_continues_from_last_id.md)
- [checklist_items_match_format](../../../../functions/src/cli/checklist/checklist_items_match_format.md)
