---
type: Rust Method
title: add
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L65-L69
x-okf-rs-fingerprint: sha256:f2b42056e6de78d962bcc775acc10886d1d1f12c757eaeb63562ca1484a01be0
x-okf-rs-body-hash: sha256:6f7368e5f3de089bab37161f6558700c3561eaefe0571fc7e548719fa7d84a97
x-okf-rs-relationships:
  calls:
  - target: functions/src/cli/ux/Step/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/ux/step_tracker_add_and_update
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn add(&mut self, label: impl Into<String>) -> usize`

# Calls

- [new](../../../../../functions/src/cli/ux/Step/new.md)

# Called by

- [step_tracker_add_and_update](../../../../../functions/src/cli/ux/step_tracker_add_and_update.md)
