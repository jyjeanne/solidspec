---
type: Rust Function
title: penalty_weight
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L186-L194
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b6f61fed35451e3d777a8f3bd81cb243e79c9af4e4ba73aad42081d3affa0da4
x-okf-rs-body-hash: sha256:52f3e9446e6022ff2bd66aef884970cf0467ecc73f0a8efd2019a7b2ca8de715
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/apply_penalty_formula
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn penalty_weight(severity: &Severity) -> f64`

# Called by

- [apply_penalty_formula](../../../../functions/src/core/fan_out/apply_penalty_formula.md)
