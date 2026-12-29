---
type: Rust Function
title: generate_constitution
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L276-L294
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:34408f5652569beaa833e97538dd14a1f11f8818409e8690de65ded990ff154f
x-okf-rs-body-hash: sha256:b5ebc2e548ef1fd13f33f13d3d1604fac392c25bc783a70f9c88675c538f226f
x-okf-rs-relationships:
  calls:
  - target: functions/src/templates/render
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn generate_constitution(project_dir: &Path, project_name: &str) -> Result<()>`

# Calls

- [render](../../../../functions/src/templates/render.md)

# Called by

- [run](../../../../functions/src/cli/init/run.md)
