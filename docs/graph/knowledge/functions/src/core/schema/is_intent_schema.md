---
type: Rust Function
title: is_intent_schema
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L157-L159
x-okf-rs-fingerprint: sha256:f70e802749de7920ecb475cb19b488f8bca4f3013ea9eeff83a0ed29179a539d
x-okf-rs-body-hash: sha256:a513b83973cfd005bebdeef2425c9876127ad3fa255d41d68f9cac58e68a14b9
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/write_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/is_intent_schema_matches_both_idsd_variants
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_intent_schema(name: &str) -> bool`

# Called by

- [generate](../../../../functions/src/cli/plan/generate.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [write_spec](../../../../functions/src/cli/specify/write_spec.md)
- [run](../../../../functions/src/cli/status/run.md)
- [is_intent_schema_matches_both_idsd_variants](../../../../functions/src/core/schema/is_intent_schema_matches_both_idsd_variants.md)
