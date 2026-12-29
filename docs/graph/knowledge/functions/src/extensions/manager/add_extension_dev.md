---
type: Rust Function
title: add_extension_dev
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L10-L38
x-okf-rs-fingerprint: sha256:b8ecc65eaf8d822dba7058badb12314455bcb6f5daebeef9342f0b61324435c3
x-okf-rs-body-hash: sha256:74bd1441898e13e51bb41ef27d5b2beca26a5151c4e6f1db4b7f505006f8f28d
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manifest/ExtensionManifest/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/copy_dir_safe
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/build_entry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/add
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/ExtensionRegistry/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_dev_installs_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/dev_flag_set_in_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/remove_cleans_up
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/enable_disable_toggle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/disable_already_disabled_noop
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/list_shows_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/search_filters
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/info_by_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/add_without_manifest_errors
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn add_extension_dev(project_root: &Path, source_dir: &Path) -> Result<String>`

# Calls

- [load](../../../../functions/src/extensions/manifest/ExtensionManifest/load.md)
- [load](../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [copy_dir_safe](../../../../functions/src/extensions/manager/copy_dir_safe.md)
- [build_entry](../../../../functions/src/extensions/manager/build_entry.md)
- [add](../../../../functions/src/extensions/registry/ExtensionRegistry/add.md)
- [save](../../../../functions/src/extensions/registry/ExtensionRegistry/save.md)

# Called by

- [run](../../../../functions/src/cli/extension/run.md)
- [add_dev_installs_extension](../../../../functions/src/extensions/manager/add_dev_installs_extension.md)
- [dev_flag_set_in_registry](../../../../functions/src/extensions/manager/dev_flag_set_in_registry.md)
- [remove_cleans_up](../../../../functions/src/extensions/manager/remove_cleans_up.md)
- [enable_disable_toggle](../../../../functions/src/extensions/manager/enable_disable_toggle.md)
- [disable_already_disabled_noop](../../../../functions/src/extensions/manager/disable_already_disabled_noop.md)
- [list_shows_all](../../../../functions/src/extensions/manager/list_shows_all.md)
- [search_filters](../../../../functions/src/extensions/manager/search_filters.md)
- [info_by_id](../../../../functions/src/extensions/manager/info_by_id.md)
- [add_without_manifest_errors](../../../../functions/src/extensions/manager/add_without_manifest_errors.md)
