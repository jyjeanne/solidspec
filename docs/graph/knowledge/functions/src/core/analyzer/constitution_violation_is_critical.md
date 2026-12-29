---
type: Rust Function
title: constitution_violation_is_critical
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L694-L708
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:681ae64f3f6c38a2ce0120533532b4cde0cc1f33f9abbcfa37b033c092fa4f40
x-okf-rs-body-hash: sha256:e997de50c5da3f9d449dd7e4ecb418b6aebbdf8d30f85bd2e79d555b9fc0cd1c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/analyzer/setup_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn constitution_violation_is_critical()`

# Calls

- [setup_constitution](../../../../functions/src/core/analyzer/setup_constitution.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
