---
type: Rust Function
title: should_skip_intent_when_intent_exists
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L687-L693
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:c3f6a433cfdf781631b9df762644be3d03bd5cea153b96c6537c3787d144b105
x-okf-rs-body-hash: sha256:cfee9aa3a6afb6139da5edb7dcf3a120083d812e12517370a231d145b34cc034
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

`fn should_skip_intent_when_intent_exists()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
