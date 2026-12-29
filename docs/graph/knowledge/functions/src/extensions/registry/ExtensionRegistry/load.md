---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L33-L49
x-okf-rs-fingerprint: sha256:ffa455d338c2b387271f8b7cae3e58381020385a3335bf7d58c805d73f267fa2
x-okf-rs-body-hash: sha256:909f61af526ac62cf2e52b6b41a440d5d5e59c9c9a62c85677195063c17fec99
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/remove_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/enable_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/disable_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/list_extensions
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/search_extensions
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/info_extension
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manager/load_registry
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/corrupted_registry_starts_fresh
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/load_empty_registry
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/registry/save_and_reload
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(path: &Path) -> Result<Self>`

# Calls

- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)

# Called by

- [add_extension_dev](../../../../../functions/src/extensions/manager/add_extension_dev.md)
- [remove_extension](../../../../../functions/src/extensions/manager/remove_extension.md)
- [enable_extension](../../../../../functions/src/extensions/manager/enable_extension.md)
- [disable_extension](../../../../../functions/src/extensions/manager/disable_extension.md)
- [list_extensions](../../../../../functions/src/extensions/manager/list_extensions.md)
- [search_extensions](../../../../../functions/src/extensions/manager/search_extensions.md)
- [info_extension](../../../../../functions/src/extensions/manager/info_extension.md)
- [load_registry](../../../../../functions/src/extensions/manager/load_registry.md)
- [corrupted_registry_starts_fresh](../../../../../functions/src/extensions/registry/corrupted_registry_starts_fresh.md)
- [load_empty_registry](../../../../../functions/src/extensions/registry/load_empty_registry.md)
- [save_and_reload](../../../../../functions/src/extensions/registry/save_and_reload.md)
