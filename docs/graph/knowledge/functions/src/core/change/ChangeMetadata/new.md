---
type: Rust Method
title: new
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L82-L90
x-okf-rs-fingerprint: sha256:00682a1b05b3f90506a1ef55ecd30b1b755f3059280096608318d234bcca9284
x-okf-rs-body-hash: sha256:4d964bab3f40ba6425960c2385a5655180a03e121e2f3a3a4d1d4fbeb5f80fc8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/change/create_change
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn new(slug: &str, title: &str) -> Self`

# Called by

- [create_change](../../../../../functions/src/core/change/create_change.md)
