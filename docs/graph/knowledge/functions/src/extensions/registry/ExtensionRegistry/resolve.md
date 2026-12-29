---
type: Rust Method
title: resolve
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/extensions/registry.rs#L128-L152
x-okf-rs-fingerprint: sha256:be01cb4e5083cabae5ae58f043f53dfd1e7f46e28d2b88f3cbedd7f311c82fa1
x-okf-rs-body-hash: sha256:d37206c38a3c51f1e4b4663cd5543981eb83bea3b9cf680447e0411e5f1743dd
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/extensions/manager/info_extension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/resolve_by_display_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/resolve_by_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/resolve_missing_returns_none
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn resolve(&self, name: &str) -> Result<Option<ExtensionEntry>>`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [info_extension](../../../../../functions/src/extensions/manager/info_extension.md)
- [resolve_by_display_name](../../../../../functions/src/extensions/registry/resolve_by_display_name.md)
- [resolve_by_id](../../../../../functions/src/extensions/registry/resolve_by_id.md)
- [resolve_missing_returns_none](../../../../../functions/src/extensions/registry/resolve_missing_returns_none.md)
