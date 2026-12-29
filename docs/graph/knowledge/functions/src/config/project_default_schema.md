---
type: Rust Function
title: project_default_schema
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L401-L406
x-okf-rs-fingerprint: sha256:d531761e2a786350c64f6a03a6c15b0bf815b4a2020c6c1862bd58e03f1ebc1a
x-okf-rs-body-hash: sha256:760104eca3f363b70cd02e4029ea08a70e086b9966cb432c23ef8bad57c3e50d
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/continue_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/go/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/resolved_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/schemas/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn project_default_schema(start: &Path) -> String`

# Calls

- [find_project_root](../../../functions/src/config/find_project_root.md)
- [load](../../../functions/src/config/RootConfig/load.md)

# Called by

- [run](../../../functions/src/cli/continue_cmd/run.md)
- [run](../../../functions/src/cli/go/run.md)
- [resolved_schema](../../../functions/src/cli/resolved_schema.md)
- [run](../../../functions/src/cli/schemas/run.md)
