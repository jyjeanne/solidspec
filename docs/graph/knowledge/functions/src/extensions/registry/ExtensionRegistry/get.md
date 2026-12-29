---
type: Rust Method
title: get
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L74-L76
x-okf-rs-fingerprint: sha256:fc5edcf065973deb5fc2b95281598ad66dc2062e544542eaa05d2c4e3e980bc6
x-okf-rs-body-hash: sha256:5d327e8522cba4e96090de633f2843214619af1cab4add06f2e63d0fc17a3b9b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/dev_flag_set_in_registry
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/remove_cleans_up
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/enable_disable_toggle
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/save_and_reload
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn get(&self, id: &str) -> Option<ExtensionEntry>`

# Called by

- [dev_flag_set_in_registry](../../../../../functions/src/extensions/manager/dev_flag_set_in_registry.md)
- [remove_cleans_up](../../../../../functions/src/extensions/manager/remove_cleans_up.md)
- [enable_disable_toggle](../../../../../functions/src/extensions/manager/enable_disable_toggle.md)
- [save_and_reload](../../../../../functions/src/extensions/registry/save_and_reload.md)
