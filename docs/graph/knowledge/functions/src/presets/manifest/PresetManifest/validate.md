---
type: Rust Method
title: validate
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manifest.rs#L71-L127
x-okf-rs-fingerprint: sha256:47c565f5e29101689c75658cf94a6fa225b43d18f7c9c3969de721816e356476
x-okf-rs-body-hash: sha256:92b3b9dc469cc871c2187d8ba20f1a3b471995525bff3dbd23982cd0277f27d5
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/presets/manifest/PresetManifest/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn validate(&self) -> Result<()>`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [parse](../../../../../functions/src/presets/manifest/PresetManifest/parse.md)
