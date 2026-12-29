---
type: Rust Function
title: list_changes_skips_archive_directory
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L686-L702
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a10af0d82ba58a21320cd11d980eb1a301027b75a9a6b876aabc3cd4d3486be5
x-okf-rs-body-hash: sha256:b637661a9b4465538192d1450223175f759b27b12fa69706efa39637ea5b87f9
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/create_change
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/list_changes
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn list_changes_skips_archive_directory()`

# Calls

- [create_change](../../../../functions/src/core/change/create_change.md)
- [list_changes](../../../../functions/src/core/change/list_changes.md)
