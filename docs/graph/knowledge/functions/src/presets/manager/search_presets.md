---
type: Rust Function
title: search_presets
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manager.rs#L73-L77
x-okf-rs-fingerprint: sha256:df7364e33050b07319f471e9803efafe39a48db53c42948ecd4efe871f5dbaa6
x-okf-rs-body-hash: sha256:62d220628d0f5557c0f255dfaaee8f419b038f97d1278034fa9c062c0314fb58
x-okf-rs-relationships:
  calls:
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/registry/PresetRegistry/search
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/preset/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/search_filters_by_keyword
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn search_presets(project_root: &Path, query: &str) -> Result<Vec<PresetEntry>>`

# Calls

- [load](../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [search](../../../../functions/src/presets/registry/PresetRegistry/search.md)

# Called by

- [run](../../../../functions/src/cli/preset/run.md)
- [search_filters_by_keyword](../../../../functions/src/presets/manager/search_filters_by_keyword.md)
