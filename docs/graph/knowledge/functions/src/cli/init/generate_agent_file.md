---
type: Rust Function
title: generate_agent_file
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L296-L309
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:62a3f839312f03289ff5513d617917cfbf3c00ed8f102a6d91d71e94b77cddd5
x-okf-rs-body-hash: sha256:d19a15f1ee64d6564249c70abbfc5e8977248794ce9614475b91994bf673b8d9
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

`fn generate_agent_file(project_dir: &Path, project_name: &str) -> Result<()>`

# Calls

- [render](../../../../functions/src/templates/render.md)

# Called by

- [run](../../../../functions/src/cli/init/run.md)
