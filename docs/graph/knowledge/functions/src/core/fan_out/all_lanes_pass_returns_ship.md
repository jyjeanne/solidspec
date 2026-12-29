---
type: Rust Function
title: all_lanes_pass_returns_ship
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1247-L1257
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:c478efafe1a805b7e17a71e95290eee848acf25cbed74f380ab821440e9b243b
x-okf-rs-body-hash: sha256:67fd39bb3306e5845d80e5aa2241dff24c22d1b50874eb5599fc639d14a9aa5e
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/aggregate_results
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/make_done_result
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn all_lanes_pass_returns_ship()`

# Calls

- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [make_done_result](../../../../functions/src/core/fan_out/make_done_result.md)
