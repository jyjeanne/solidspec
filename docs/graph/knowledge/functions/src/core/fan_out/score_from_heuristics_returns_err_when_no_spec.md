---
type: Rust Function
title: score_from_heuristics_returns_err_when_no_spec
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L940-L950
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f4e9e9d241caa3cb9eef2e256e0244cccde2cadfde5d7069ee6fd5201d8599c6
x-okf-rs-body-hash: sha256:15c4162a7565bb36c446ccdc45e66c199988a49f0799e678506fd2a872ee40aa
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/make_lane
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/score_from_heuristics
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn score_from_heuristics_returns_err_when_no_spec()`

# Calls

- [make_lane](../../../../functions/src/core/fan_out/make_lane.md)
- [score_from_heuristics](../../../../functions/src/core/fan_out/score_from_heuristics.md)
