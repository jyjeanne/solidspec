---
type: Rust Function
title: resolved_schema
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/cli/mod.rs#L432-L437
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:099a953a059e9bc51de1699ae11432388519dcddf5ac126c834557590f085ed8
x-okf-rs-body-hash: sha256:c07ed02cc1a727176bec0b3d5190f362c2880e5eca3d6b4c4a39e22c47265733
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/project_default_schema
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn resolved_schema(schema: Option<String>) -> String`

# Calls

- [project_default_schema](../../../functions/src/config/project_default_schema.md)

# Called by

- [run](../../../functions/src/cli/run.md)
