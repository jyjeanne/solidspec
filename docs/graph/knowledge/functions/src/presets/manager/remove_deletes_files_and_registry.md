---
type: Rust Function
title: remove_deletes_files_and_registry
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L189-L200
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:46b6ed3ad57eca383c415e22c21f95243ecba8c2aec14b29596cd4717121d038
x-okf-rs-body-hash: sha256:e25a2df325156eb51742d2dc2c08ab81608ea3bb9058a57ef373976fbd9cf1cf
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/manager/create_preset_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/remove_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn remove_deletes_files_and_registry()`

# Calls

- [create_preset_source](../../../../functions/src/presets/manager/create_preset_source.md)
- [add_preset](../../../../functions/src/presets/manager/add_preset.md)
- [remove_preset](../../../../functions/src/presets/manager/remove_preset.md)
- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [get](../../../../functions/src/presets/registry/PresetRegistry/get.md)
