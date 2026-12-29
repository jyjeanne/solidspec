---
type: Rust Function
title: copy_embedded_scripts
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L118-L132
x-okf-rs-fingerprint: sha256:bf57b8ba203a3c42c746dc92e43b80c2e9d8a2a05a709864e8aa8580725716b7
x-okf-rs-body-hash: sha256:acc37d4b26dd9b5ecf5ce69374d0dc830dfb583496c4d9cc9d7b3fd6f1d3818b
x-okf-rs-relationships:
  calls:
  - target: functions/src/templates/bash_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/powershell_scripts
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/upgrade/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_scripts_creates_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_scripts_overwrites_existing
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn copy_embedded_scripts(solidspec_dir: &Path) -> Result<()>`

# Calls

- [bash_scripts](../../../functions/src/templates/bash_scripts.md)
- [powershell_scripts](../../../functions/src/templates/powershell_scripts.md)

# Called by

- [run](../../../functions/src/cli/init/run.md)
- [run](../../../functions/src/cli/upgrade/run.md)
- [copy_embedded_scripts_creates_files](../../../functions/src/templates/copy_embedded_scripts_creates_files.md)
- [copy_embedded_scripts_overwrites_existing](../../../functions/src/templates/copy_embedded_scripts_overwrites_existing.md)
