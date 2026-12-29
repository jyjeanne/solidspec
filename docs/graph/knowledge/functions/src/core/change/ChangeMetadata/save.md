---
type: Rust Method
title: save
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L98-L102
x-okf-rs-fingerprint: sha256:31d64f9339e4b48e8b09c87f32b8acdfacb5780fb073d76fb54dffc2cb568790
x-okf-rs-body-hash: sha256:5570d6852aeabf315753b2734569ded5deae4a5bbe24608d63959c0a61ddfbf8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/change/create_change
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn save(&self, path: &Path) -> Result<()>`

# Called by

- [create_change](../../../../../functions/src/core/change/create_change.md)
