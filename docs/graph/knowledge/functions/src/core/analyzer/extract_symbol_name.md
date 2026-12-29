---
type: Rust Function
title: extract_symbol_name
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L379-L403
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:33b0a2479cdfd3f2657ead489105214a8b455080757cfecf7375bef2d9fc7de9
x-okf-rs-body-hash: sha256:50083b23e1781bc639afa443310053231dd65e33fe709b4928621e28df787dd5
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/analyzer/structural_cross_check
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_symbol_name_strips_call_syntax_and_qualification
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_symbol_name_rejects_non_identifiers
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_symbol_name_rejects_bare_config_filenames
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_symbol_name(raw: &str) -> Option<String>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [structural_cross_check](../../../../functions/src/core/analyzer/structural_cross_check.md)
- [extract_symbol_name_strips_call_syntax_and_qualification](../../../../functions/src/core/analyzer/extract_symbol_name_strips_call_syntax_and_qualification.md)
- [extract_symbol_name_rejects_non_identifiers](../../../../functions/src/core/analyzer/extract_symbol_name_rejects_non_identifiers.md)
- [extract_symbol_name_rejects_bare_config_filenames](../../../../functions/src/core/analyzer/extract_symbol_name_rejects_bare_config_filenames.md)
