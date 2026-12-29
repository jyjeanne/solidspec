---
type: Rust Function
title: list_returns_sorted_by_priority
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L210-L222
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5ff0edce697119206f40d27f0e6ee0040b19c983d84939207dea8ee1bee011de
x-okf-rs-body-hash: sha256:3ca864e61157a5f1b38d284aef662cea4f275638e122f72ca059756eae4ed3e0
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/manager/create_preset_source
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/add_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/list_presets
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn list_returns_sorted_by_priority()`

# Calls

- [create_preset_source](../../../../functions/src/presets/manager/create_preset_source.md)
- [add_preset](../../../../functions/src/presets/manager/add_preset.md)
- [list_presets](../../../../functions/src/presets/manager/list_presets.md)
