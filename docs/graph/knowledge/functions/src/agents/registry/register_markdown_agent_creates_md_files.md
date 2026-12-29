---
type: Rust Function
title: register_markdown_agent_creates_md_files
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L755-L769
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:fba9c797957d624c981732a18e246d37de00a5bb89dff511664f4c616a387f68
x-okf-rs-body-hash: sha256:732745ef5e024ab2e7dd24e7ed10f854172c3a46b9a7e547ad58e43e1e0e5cdf
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn register_markdown_agent_creates_md_files()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
