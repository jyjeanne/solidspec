---
type: Rust Function
title: copy_embedded_templates
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L102-L114
x-okf-rs-fingerprint: sha256:f618712915089d0c61348df0c742f65c6dca07278514f50402b886028aca8fb1
x-okf-rs-body-hash: sha256:65f7c32a4affd82f2378c3b7fb9fa5d661eed7ac3d54fe98d3ce409a65291949
x-okf-rs-relationships:
  calls:
  - target: functions/src/templates/all
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_templates_creates_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_templates_preserves_existing
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn copy_embedded_templates(target_dir: &Path) -> Result<()>`

# Calls

- [all](../../../functions/src/templates/all.md)

# Called by

- [run](../../../functions/src/cli/init/run.md)
- [copy_embedded_templates_creates_files](../../../functions/src/templates/copy_embedded_templates_creates_files.md)
- [copy_embedded_templates_preserves_existing](../../../functions/src/templates/copy_embedded_templates_preserves_existing.md)
