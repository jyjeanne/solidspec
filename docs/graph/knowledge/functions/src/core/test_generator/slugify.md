---
type: Rust Function
title: slugify
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L272-L294
x-okf-rs-fingerprint: sha256:42c805f099fcb23dfae69b8f03c0d929b20d75183773407e6accc045548d47d5
x-okf-rs-body-hash: sha256:aa9efbd367227d20d4194d77916e52c8cd023c9a95983e6ef6c4e8954a5ba767
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/text/truncate_at_boundary
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn slugify(text: &str, style: &SlugStyle) -> String`

# Calls

- [truncate_at_boundary](../../../../functions/src/core/text/truncate_at_boundary.md)
