---
type: Rust Function
title: round_trip_serialize_deserialize
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L436-L442
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f45fb196547e615145db14a7cfc0c3ef0c6e8c8536181737e8cfefaedb589f31
x-okf-rs-body-hash: sha256:325ba1cf3631b474cdc11409a5397af41dc72a73e0a025318d19b2ed36502521
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn round_trip_serialize_deserialize()`

# Calls

- [new](../../../functions/src/config/RootConfig/new.md)
- [from_str](../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
