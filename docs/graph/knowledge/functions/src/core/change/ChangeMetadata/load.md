---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L92-L96
x-okf-rs-fingerprint: sha256:3d455607f83b5d4de55eba66dd97ec8dc66cad3eda7d474eabc9699afecea83d
x-okf-rs-body-hash: sha256:b863c0aef8e1d62bd2c006522b877341e36b8543cfb291369b334c7875246337
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/change/list_changes
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/change/archive_change
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(path: &Path) -> Result<Self>`

# Calls

- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)

# Called by

- [list_changes](../../../../../functions/src/core/change/list_changes.md)
- [archive_change](../../../../../functions/src/core/change/archive_change.md)
