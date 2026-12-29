---
type: Rust Function
title: search_extensions
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L80-L84
x-okf-rs-fingerprint: sha256:5b2d24b0a330dcf3f72cf8c8916f05fa843b75ceafa8d95dce3490353a602ea1
x-okf-rs-body-hash: sha256:10b123f494b937c63e0585256abf2319b58fb2c42d10ece78f3e58cd39eedd07
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/search
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/search_filters
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn search_extensions(project_root: &Path, query: &str) -> Result<Vec<ExtensionEntry>>`

# Calls

- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [search](../../../../functions/src/extensions/registry/ExtensionRegistry/search.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [search_filters](../../../../functions/src/extensions/manager/search_filters.md)
