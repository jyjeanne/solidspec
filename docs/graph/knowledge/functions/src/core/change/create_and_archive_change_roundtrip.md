---
type: Rust Function
title: create_and_archive_change_roundtrip
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L634-L669
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:028cc5728557d0f731eedd7001815acca7f77d208ab69040830fbce28bfb97eb
x-okf-rs-body-hash: sha256:033e9bcd462c6a6b66e69933fd9a804cc2f015026dd5f6609f566032799936f9
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/create_change
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/archive_change
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn create_and_archive_change_roundtrip()`

# Calls

- [create_change](../../../../functions/src/core/change/create_change.md)
- [archive_change](../../../../functions/src/core/change/archive_change.md)
