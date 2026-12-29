---
type: Rust Function
title: should_not_skip_intent_when_absent
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L696-L700
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:bd217808e78349cd9ff8fc4a0f9aa0b2b3bdeabcf2dbc4ece85285cfdd8eb561
x-okf-rs-body-hash: sha256:672013389004421de60c55cdfd6c2082dda0f1e4afcada7ee13ca32e8d2ddf63
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn should_not_skip_intent_when_absent()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
