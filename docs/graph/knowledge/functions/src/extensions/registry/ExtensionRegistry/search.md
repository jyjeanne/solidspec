---
type: Rust Method
title: search
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L114-L125
x-okf-rs-fingerprint: sha256:cf9b88578171518d46760b730056cf562645e22b522090eebaba82c1a5bcb352
x-okf-rs-body-hash: sha256:9c5851998c7975748f0fa25e99647c9d10d8a7f57a98d5dbc54d52b0aab4edfb
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/search_extensions
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn search(&self, query: &str) -> Vec<ExtensionEntry>`

# Called by

- [search_extensions](../../../../../functions/src/extensions/manager/search_extensions.md)
