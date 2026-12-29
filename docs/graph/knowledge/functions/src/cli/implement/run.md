---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/implement.rs#L9-L69
x-okf-rs-fingerprint: sha256:d9425602dbd0ad3ec30ad671eec9d5f9253a3d8514249ed7063165916260d273
x-okf-rs-body-hash: sha256:3fde3c04c63b43a991c3a04205f4f32ddf12cf6d060ca6a41e5565240661ddc9
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/load_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, pass: Option<u32>) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [load_registry](../../../../functions/src/extensions/manager/load_registry.md)
- [fire_hooks](../../../../functions/src/extensions/hooks/fire_hooks.md)
