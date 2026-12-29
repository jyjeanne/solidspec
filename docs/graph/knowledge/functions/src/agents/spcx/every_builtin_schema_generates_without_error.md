---
type: Rust Function
title: every_builtin_schema_generates_without_error
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L367-L373
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9d3560d3cb1892a2e8c6013ec669f067b918e221c0b300ac8cdd39966f29df60
x-okf-rs-body-hash: sha256:60f4135fb80ef5e6f37cd01b4ae3a655ff6761c0dcb84bb4f2cb8bcc043a9f1e
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn every_builtin_schema_generates_without_error()`

# Calls

- [names](../../../../functions/src/core/schema/names.md)
- [schema](../../../../functions/src/agents/spcx/schema.md)
- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
