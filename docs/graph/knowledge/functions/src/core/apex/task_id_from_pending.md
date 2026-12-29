---
type: Rust Function
title: task_id_from_pending
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L396-L405
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:3ccd6d2ea8ce3eec8e49cf633c6293bdd1e85792c1010bed0c5f1e0d6e70a176
x-okf-rs-body-hash: sha256:d0c458f5c387ff1229eddb5e17d8421ff19dbadbc6f988542da2f0bf630875c6
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn task_id_from_pending(line: &str) -> Option<String>`

# Called by

- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
