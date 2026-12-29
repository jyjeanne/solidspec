---
type: Rust Function
title: resolve_project_dir
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L236-L247
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:64b4598ab1b65ac99202ebfbd74d2fabcd71bc398e939d27efca494a2795556b
x-okf-rs-body-hash: sha256:a74820a088686cc5af1fc1c63686362dd8c8778e67e51f699ae6b0eef90bfc18
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn resolve_project_dir(name: Option<&str>, here: bool) -> Result<PathBuf>`

# Called by

- [run](../../../../functions/src/cli/init/run.md)
