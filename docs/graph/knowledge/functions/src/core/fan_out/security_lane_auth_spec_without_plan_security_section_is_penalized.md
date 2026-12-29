---
type: Rust Function
title: security_lane_auth_spec_without_plan_security_section_is_penalized
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L873-L898
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:98d495edf64fd7ab4b8d6e1ce48e2c47a8eb5b521d0e4b15a041f4ca803d1639
x-okf-rs-body-hash: sha256:cd2c80b74b8b44ac1c60bec61ef257f43f7055ad56b04baac62763eed5149021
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

`fn security_lane_auth_spec_without_plan_security_section_is_penalized()`

# Calls

- [make_lane](../../../../functions/src/core/fan_out/make_lane.md)
- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
