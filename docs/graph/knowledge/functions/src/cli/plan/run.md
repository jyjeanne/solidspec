---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/cli/plan.rs#L12-L28
x-okf-rs-fingerprint: sha256:3dcfdba49628f2202f071d4cd43123c14eb929960dbd25a7439b89bc67f9505f
x-okf-rs-body-hash: sha256:55c27ed9e098c25d2e7264a7ac90903f9186a66a908e98b46ddb2c81c7c18460
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, force: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
