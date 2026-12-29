---
type: Rust Method
title: remove
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L58-L62
x-okf-rs-fingerprint: sha256:290dead6ce5ac2b4d1db6bc5b6a512b866e0e2fb68be193839251794f56d852e
x-okf-rs-body-hash: sha256:6bd1220bbbf9cf2521a6e69c5081c60133da5d8aa206e7896dda7a78d191e43e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/remove_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn remove(&mut self, id: &str) -> Result<PresetEntry>`

# Called by

- [remove_preset](../../../../../functions/src/presets/manager/remove_preset.md)
