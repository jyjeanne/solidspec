---
type: Rust Method
title: default
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L71-L75
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1eda73677c2225f910e0b10a34075880f18b18a306adeacfaa3a54da68b73150
x-okf-rs-body-hash: sha256:7933e620a3cfd8c0bb319373a711f32798027d33f2b50651b2e527c5e9f1a0c2
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/default_override_dir
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn default() -> Self`

# Calls

- [default_override_dir](../../../../../functions/src/config/default_override_dir.md)

# Called by

- [new](../../../../../functions/src/config/RootConfig/new.md)
