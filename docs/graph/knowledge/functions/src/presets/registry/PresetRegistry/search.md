---
type: Rust Method
title: search
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T01:36:23Z"
x-okf-rs-source: src/presets/registry.rs#L85-L96
x-okf-rs-fingerprint: sha256:869ab423a75f0d062b9086ac9af7d8c9f76ad05d944ce45f12e201b7b90a19cd
x-okf-rs-body-hash: sha256:bd168223d2c05e1440d24a6d4e843fe85dfa926952d60a4d0e3f64025a51bf1e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/presets/manager/search_presets
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn search(&self, query: &str) -> Vec<PresetEntry>`

# Called by

- [search_presets](../../../../../functions/src/presets/manager/search_presets.md)
