---
type: Rust Function
title: extract_added
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L128-L141
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f0073d8945437da99a017118e5b0714c16aff629af440a836f1194714550b0bb
x-okf-rs-body-hash: sha256:e32c95ac97ccee95292bab2e5e2815e2334b99ddbb25951b72d073d350026b02
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/change/parse_delta_spec
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_added(content: &str) -> Vec<DeltaRequirement>`

# Called by

- [parse_delta_spec](../../../../functions/src/core/change/parse_delta_spec.md)
