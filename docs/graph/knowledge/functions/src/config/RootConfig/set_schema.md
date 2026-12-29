---
type: Rust Method
title: set_schema
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L322-L332
x-okf-rs-fingerprint: sha256:c3d15753508f77d6958629c4a74c3f2529362dd3ec47603fb748275f3d5d65ae
x-okf-rs-body-hash: sha256:4b29741580b9b1cc761cb6b1d6c99130f7d0a2f30bf799aa43e7c89d85aedcd8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/set_schema_adds_a_missing_pipeline_section_as_a_table
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn set_schema(path: &Path, schema: &str) -> Result<()>`

# Called by

- [run](../../../../functions/src/cli/init/run.md)
- [set_schema_adds_a_missing_pipeline_section_as_a_table](../../../../functions/src/config/set_schema_adds_a_missing_pipeline_section_as_a_table.md)
