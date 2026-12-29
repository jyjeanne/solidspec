---
type: Rust Function
title: bash_scripts
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L55-L63
x-okf-rs-fingerprint: sha256:d5db27b01a509d7fd29da11d692ec7bb53388129c05f028e29671653e5706696
x-okf-rs-body-hash: sha256:65232f1b6c3bcdfa7996e3ee131b33ca11b08209a5442ed86abb2443f30e025d
x-okf-rs-relationships:
  called_by:
  - target: functions/src/templates/copy_embedded_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/all_bash_scripts_are_nonempty
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_scripts_creates_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/setup_script_project
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn bash_scripts() -> Vec<(&'static str, &'static str)>`

# Called by

- [copy_embedded_scripts](../../../functions/src/templates/copy_embedded_scripts.md)
- [all_bash_scripts_are_nonempty](../../../functions/src/templates/all_bash_scripts_are_nonempty.md)
- [copy_embedded_scripts_creates_files](../../../functions/src/templates/copy_embedded_scripts_creates_files.md)
- [setup_script_project](../../../functions/src/templates/setup_script_project.md)
