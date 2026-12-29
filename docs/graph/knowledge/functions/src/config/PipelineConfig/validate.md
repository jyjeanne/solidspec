---
type: Rust Method
title: validate
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L168-L192
x-okf-rs-fingerprint: sha256:b600739ab3d53f5f5052415853f62deaf22d69dd396b692f9633eaa45cd07577
x-okf-rs-body-hash: sha256:7879acf1e1ab947eb5a5a527d680d84c55e560b28fe50b72a311443c8ac583e4
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn validate(&self, valid_agents: &[&str]) -> Result<()>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
