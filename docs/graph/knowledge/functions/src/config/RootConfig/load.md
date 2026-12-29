---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L294-L308
x-okf-rs-fingerprint: sha256:cec4bd21b2ce8c0ad38423053ef53059e8480b0769868b242130b72380ec616c
x-okf-rs-body-hash: sha256:66bbba9a17506949feb75336b8ea4e844f2817091d61f285a9a57579e34760c9
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/ship/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/specify/run_for_existing
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/upgrade/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/project_default_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/load_valid_config
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/save_and_reload
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/defaults_when_optional_fields_missing
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/fanout_config_defaults_when_section_absent
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/fanout_config_round_trips_toml
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/load_malformed_toml_returns_error
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/load_missing_file_returns_error
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(path: &Path) -> Result<Self>`

# Calls

- [from_str](../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)

# Called by

- [run](../../../../functions/src/cli/checklist/run.md)
- [run](../../../../functions/src/cli/init/run.md)
- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [generate](../../../../functions/src/cli/plan/generate.md)
- [run](../../../../functions/src/cli/ship/run.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [run_for_existing](../../../../functions/src/cli/specify/run_for_existing.md)
- [run](../../../../functions/src/cli/upgrade/run.md)
- [project_default_schema](../../../../functions/src/config/project_default_schema.md)
- [load_valid_config](../../../../functions/src/config/load_valid_config.md)
- [save_and_reload](../../../../functions/src/config/save_and_reload.md)
- [defaults_when_optional_fields_missing](../../../../functions/src/config/defaults_when_optional_fields_missing.md)
- [fanout_config_defaults_when_section_absent](../../../../functions/src/config/fanout_config_defaults_when_section_absent.md)
- [fanout_config_round_trips_toml](../../../../functions/src/config/fanout_config_round_trips_toml.md)
- [load_malformed_toml_returns_error](../../../../functions/src/config/load_malformed_toml_returns_error.md)
- [load_missing_file_returns_error](../../../../functions/src/config/load_missing_file_returns_error.md)
