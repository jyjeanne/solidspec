---
type: Rust Function
title: test_file_name
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L585-L592
x-okf-rs-fingerprint: sha256:fb5b9fca14ebda86541f94c6a3688046f1acd622efff98ef2bc2991c033b09b7
x-okf-rs-body-hash: sha256:863eed7c68a2f15a2b6d47c66291c4de9fac90d8d6fecece8e47bc299c9c8c1a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/text/truncate_at_boundary
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name_long_multibyte_title_does_not_panic
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name_format
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name_truncated
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn test_file_name(story_index: usize, story_title: &str, framework: &TestFramework) -> String`

# Calls

- [truncate_at_boundary](../../../../functions/src/core/text/truncate_at_boundary.md)

# Called by

- [run](../../../../functions/src/cli/tests_cmd/run.md)
- [every_scaffold_is_counted_and_starts_as_not_implemented](../../../../functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented.md)
- [test_file_name_long_multibyte_title_does_not_panic](../../../../functions/src/core/test_generator/test_file_name_long_multibyte_title_does_not_panic.md)
- [test_file_name_format](../../../../functions/src/core/test_generator/test_file_name_format.md)
- [test_file_name_truncated](../../../../functions/src/core/test_generator/test_file_name_truncated.md)
