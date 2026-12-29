---
type: Rust Function
title: run_for_existing
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/cli/specify.rs#L88-L148
x-okf-rs-fingerprint: sha256:c63bf336a31601f4c12066cd29cc3e3f8287aea113596c5cb1f503d93911e20c
x-okf-rs-body-hash: sha256:51ef0039631429f25e0b04703b65970ea4ca4c581e17a6a3b284f9b557e9b7ee
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manager/get_preset_priorities
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/execute_phase
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run_for_existing(feature_dir_name: &str, feature_title: &str, schema: &str) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [get_preset_priorities](../../../../functions/src/presets/manager/get_preset_priorities.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)

# Called by

- [execute_phase](../../../../functions/src/cli/pipeline/execute_phase.md)
