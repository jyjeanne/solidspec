---
type: Rust Function
title: add_preset_copies_files_and_registers
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L152-L176
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d3333f659b18ccec77fa61a11e7ef6afadb461294f524ee9e0fbf78d0fcbd1e0
x-okf-rs-body-hash: sha256:2c26c6d3675163e659544eba0b2870f6ef5c19b2bd186350c201b92504f734f4
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/manager/create_preset_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/add_preset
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

`fn add_preset_copies_files_and_registers()`

# Calls

- [create_preset_source](../../../../functions/src/presets/manager/create_preset_source.md)
- [add_preset](../../../../functions/src/presets/manager/add_preset.md)
- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [get](../../../../functions/src/presets/registry/PresetRegistry/get.md)
