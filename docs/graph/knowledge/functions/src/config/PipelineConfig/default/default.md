---
type: Rust Method
title: default
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L135-L147
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e658700683496f2e26b63c53243ba78958bd338989a845eab281f82debdf7747
x-okf-rs-body-hash: sha256:ee404f1d00e7b642eaf7ce93939d3c4c26ca5fe0f63b090d2b842b49a5d221ff
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/default_schema
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn default() -> Self`

# Calls

- [default_schema](../../../../../functions/src/config/default_schema.md)

# Called by

- [new](../../../../../functions/src/config/RootConfig/new.md)
