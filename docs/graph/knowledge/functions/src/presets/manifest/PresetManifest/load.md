---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manifest.rs#L60-L63
x-okf-rs-fingerprint: sha256:bd38c411cc54f8731b5477567da22036fa4d206aaad6cc2d9043cd66ec04cfeb
x-okf-rs-body-hash: sha256:eb32897334f02512f8648055522b52f93b22fe1cc02e15d11715414b4f998025
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/manifest/PresetManifest/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(path: &std::path::Path) -> Result<Self>`

# Calls

- [parse](../../../../../functions/src/presets/manifest/PresetManifest/parse.md)

# Called by

- [add_preset](../../../../../functions/src/presets/manager/add_preset.md)
