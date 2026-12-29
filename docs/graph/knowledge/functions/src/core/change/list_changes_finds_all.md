---
type: Rust Function
title: list_changes_finds_all
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L672-L683
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:75cab9dda13709858046b00e594d9a3aa4ffd9d53a03b27ea8954a5c1c632628
x-okf-rs-body-hash: sha256:22b870c06f66081160780cf88b40002a10b6cf16913967ff669ae610442f2d29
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

`fn list_changes_finds_all()`

# Calls

- [create_change](../../../../functions/src/core/change/create_change.md)
- [list_changes](../../../../functions/src/core/change/list_changes.md)
