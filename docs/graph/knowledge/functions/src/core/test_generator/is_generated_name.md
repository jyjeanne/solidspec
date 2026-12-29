---
type: Rust Function
title: is_generated_name
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L306-L310
x-okf-rs-fingerprint: sha256:bdf14a839a956690f89dcc69e67d6cec7c87e257c9e8c94b14bfafd3bf106604
x-okf-rs-body-hash: sha256:8a7986123de6d0224f2280f98b9e92b2fad377132faf829ad95dc68ed72aa205
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_generated_name(name: &str) -> bool`

# Called by

- [run](../../../../functions/src/cli/tests_cmd/run.md)
- [every_scaffold_is_counted_and_starts_as_not_implemented](../../../../functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented.md)
