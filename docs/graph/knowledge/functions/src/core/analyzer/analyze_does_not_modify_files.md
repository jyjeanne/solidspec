---
type: Rust Function
title: analyze_does_not_modify_files
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L725-L742
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:0de892c177b25773df395f303c06ff2b5a204b59dbf9be6fa7e5096e55c4eff1
x-okf-rs-body-hash: sha256:c4ed3c96baab280dcd0808265b8cce50f363cc82ab357084c963507d60d543e7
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

`fn analyze_does_not_modify_files()`

# Calls

- [setup_constitution](../../../../functions/src/core/analyzer/setup_constitution.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
