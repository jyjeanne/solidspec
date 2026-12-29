---
type: Rust Method
title: new
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L279-L292
x-okf-rs-fingerprint: sha256:e9a7802935668ecd906d1863f7717d2012b2ccd53bf8791299fbf9bb2133b481
x-okf-rs-body-hash: sha256:707f6f55575b3cd4407e3766393a40ad61ac5ad207e2bcec68a984962a3f637a
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/default_version
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/AiConfig/default/default
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/GitConfig/default/default
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/TemplatesConfig/default/default
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/PipelineConfig/default/default
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/FanOutConfig/default/default
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/ship/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/upgrade/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/new_config_has_correct_defaults
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/round_trip_serialize_deserialize
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/save_and_reload
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn new(project_name: &str) -> Self`

# Calls

- [default_version](../../../../functions/src/config/default_version.md)
- [default](../../../../functions/src/config/AiConfig/default/default.md)
- [default](../../../../functions/src/config/GitConfig/default/default.md)
- [default](../../../../functions/src/config/TemplatesConfig/default/default.md)
- [default](../../../../functions/src/config/PipelineConfig/default/default.md)
- [default](../../../../functions/src/config/FanOutConfig/default/default.md)

# Called by

- [run](../../../../functions/src/cli/init/run.md)
- [run](../../../../functions/src/cli/ship/run.md)
- [run](../../../../functions/src/cli/upgrade/run.md)
- [new_config_has_correct_defaults](../../../../functions/src/config/new_config_has_correct_defaults.md)
- [round_trip_serialize_deserialize](../../../../functions/src/config/round_trip_serialize_deserialize.md)
- [save_and_reload](../../../../functions/src/config/save_and_reload.md)
