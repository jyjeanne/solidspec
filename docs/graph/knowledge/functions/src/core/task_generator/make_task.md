---
type: Rust Function
title: make_task
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L213-L222
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f3f8b40d40e5355168ec1177aa7240571c187373e4f99e8690b5b638c5c47d4f
x-okf-rs-body-hash: sha256:4edd95ccab548be27f1e3102a8a25a458d0831fb205d5d1787ea8c2baf6a5275
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/task_generator/generate_tasks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn make_task(counter: &mut u32, parallel: bool, story: Option<&str>, desc: &str) -> Task`

# Called by

- [generate_tasks](../../../../functions/src/core/task_generator/generate_tasks.md)
