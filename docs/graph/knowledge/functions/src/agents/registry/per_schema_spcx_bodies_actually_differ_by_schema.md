---
type: Rust Function
title: per_schema_spcx_bodies_actually_differ_by_schema
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1160-L1180
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:46c31a29583cfc18750fe5347c559dd25d165a86bef5d8e8cd3f8ad1c02bacc9
x-okf-rs-body-hash: sha256:363d83c45994ab52a6d2ca54708dc536730d6ba738a38ff80fb324c6df5bdc41
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn per_schema_spcx_bodies_actually_differ_by_schema()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
