---
type: Rust Function
title: truncate_at_boundary
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T09:50:40Z"
x-okf-rs-source: src/core/text.rs#L3-L12
x-okf-rs-fingerprint: sha256:88acc35ba153e611f4615ff3c3e1c8af785bc8e6c90ea00919f10d8bbfd8d8d7
x-okf-rs-body-hash: sha256:fb7e72ffe24d62f146a76606fe8818547c7387ebedb7c7afd4d5bacda4c83f7a
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/pipeline/invoke_or_handoff
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/slugify
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/text/shorter_string_unchanged
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/text/ascii_truncated_exactly
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/text/multibyte_boundary_respected
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/text/emoji_not_split
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/text/empty_string
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn truncate_at_boundary(s: &str, max_bytes: usize) -> &str`

# Called by

- [invoke_or_handoff](../../../../functions/src/cli/pipeline/invoke_or_handoff.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
- [slugify](../../../../functions/src/core/test_generator/slugify.md)
- [test_file_name](../../../../functions/src/core/test_generator/test_file_name.md)
- [shorter_string_unchanged](../../../../functions/src/core/text/shorter_string_unchanged.md)
- [ascii_truncated_exactly](../../../../functions/src/core/text/ascii_truncated_exactly.md)
- [multibyte_boundary_respected](../../../../functions/src/core/text/multibyte_boundary_respected.md)
- [emoji_not_split](../../../../functions/src/core/text/emoji_not_split.md)
- [empty_string](../../../../functions/src/core/text/empty_string.md)
