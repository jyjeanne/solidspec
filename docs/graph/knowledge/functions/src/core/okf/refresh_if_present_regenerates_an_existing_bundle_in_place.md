---
type: Rust Function
title: refresh_if_present_regenerates_an_existing_bundle_in_place
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L255-L277
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f4885fabefa06d43ccf9c9786d361adaa8b3d8b6252f691ce752c194270ff960
x-okf-rs-body-hash: sha256:244991a810632896880219c9131e2e8f5b2835ff290512237aaa9df52aa2cf1c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/write_sample_project
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/refresh_if_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/BundleIndex/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/BundleIndex/has_symbol
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn refresh_if_present_regenerates_an_existing_bundle_in_place()`

# Calls

- [write_sample_project](../../../../functions/src/core/okf/write_sample_project.md)
- [refresh_if_present](../../../../functions/src/core/okf/refresh_if_present.md)
- [load](../../../../functions/src/core/okf/BundleIndex/load.md)
- [has_symbol](../../../../functions/src/core/okf/BundleIndex/has_symbol.md)
