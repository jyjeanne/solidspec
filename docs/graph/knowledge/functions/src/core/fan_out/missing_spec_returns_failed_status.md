---
type: Rust Function
title: missing_spec_returns_failed_status
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L922-L937
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:89048d578c6c91d963eb96a017a084db3fae68c4847f07355d4e0b2a636328e9
x-okf-rs-body-hash: sha256:0723b1d4b2472df09ddd8b800e031c9156aa0f3a57aea5e019cd87542e726aa9
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/make_lane
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/run_lane_no_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn missing_spec_returns_failed_status()`

# Calls

- [make_lane](../../../../functions/src/core/fan_out/make_lane.md)
- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
