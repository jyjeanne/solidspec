---
type: Rust Method
title: default
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L40-L44
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5683b460d984377621f70b4a9d351d83241cc06558cd223a5884d8d6f91684d5
x-okf-rs-body-hash: sha256:95ff4c58caa179644c40771d812cb0a94f3d5154ba7706f397a89cbaf1de7a7d
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/default_agent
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

- [default_agent](../../../../../functions/src/config/default_agent.md)

# Called by

- [new](../../../../../functions/src/config/RootConfig/new.md)
