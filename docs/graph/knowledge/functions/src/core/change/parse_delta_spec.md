---
type: Rust Function
title: parse_delta_spec
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L115-L126
x-okf-rs-fingerprint: sha256:9f5f373f4c64d3e467b0854292d157138c0c56f3b2fde8b87b4e13c35c8ed5d1
x-okf-rs-body-hash: sha256:71a20ca0901c58bb18995e406fa026de7a6373b4323b7215370bdf041677071a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/extract_added
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/extract_modified
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/extract_removed
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/change/archive_change
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/parse_added_requirements
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/parse_modified_requirements
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/parse_modified_with_multibyte_text_and_uppercase_was
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/parse_removed_requirements
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/removed_ids_exclude_the_ones_only_mentioned
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas_rejects_requirements_the_spec_does_not_define
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/empty_delta_parsed
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn parse_delta_spec(content: &str) -> DeltaSpec`

# Calls

- [extract_added](../../../../functions/src/core/change/extract_added.md)
- [extract_modified](../../../../functions/src/core/change/extract_modified.md)
- [extract_removed](../../../../functions/src/core/change/extract_removed.md)

# Called by

- [archive_change](../../../../functions/src/core/change/archive_change.md)
- [parse_added_requirements](../../../../functions/src/core/change/parse_added_requirements.md)
- [parse_modified_requirements](../../../../functions/src/core/change/parse_modified_requirements.md)
- [parse_modified_with_multibyte_text_and_uppercase_was](../../../../functions/src/core/change/parse_modified_with_multibyte_text_and_uppercase_was.md)
- [parse_removed_requirements](../../../../functions/src/core/change/parse_removed_requirements.md)
- [removed_ids_exclude_the_ones_only_mentioned](../../../../functions/src/core/change/removed_ids_exclude_the_ones_only_mentioned.md)
- [merge_deltas_rejects_requirements_the_spec_does_not_define](../../../../functions/src/core/change/merge_deltas_rejects_requirements_the_spec_does_not_define.md)
- [empty_delta_parsed](../../../../functions/src/core/change/empty_delta_parsed.md)
