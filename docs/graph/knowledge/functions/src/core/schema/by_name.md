---
type: Rust Function
title: by_name
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L69-L80
x-okf-rs-fingerprint: sha256:961ee30b50b0ffe6de3b190e7eb9519d680920145e5daf464fbc87a3e4019aac
x-okf-rs-body-hash: sha256:e5b97e6e79a6b53d0f9bf4cc2a6e7d9f42bcb4c13c9cc57bdd0610676ecc85be
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/spcx/schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn by_name(name: &str) -> Option<&'static str>`

# Called by

- [schema](../../../../functions/src/agents/spcx/schema.md)
- [resolve_schema](../../../../functions/src/core/schema/resolve_schema.md)
- [list_available_schemas](../../../../functions/src/core/schema/list_available_schemas.md)
