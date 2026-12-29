---
type: Rust Function
title: framework_from_name
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L222-L268
x-okf-rs-fingerprint: sha256:0f4cebde0af32e037cebef59d19f9dfbd0e2a17dcbaa2e37033e3cb731a933e4
x-okf-rs-body-hash: sha256:fd579325d28246f687d12e386ca3b5883c36ccb1ed8cd1da36814b84b5c7718f
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_awkward
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name_long_multibyte_title_does_not_panic
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/jest_template_valid_syntax
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/pytest_template_valid_syntax
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/cargo_template_valid_syntax
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/go_template_valid_syntax
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/generic_template_valid
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name_format
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name_truncated
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/framework_from_name_override
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn framework_from_name(name: &str) -> Option<TestFramework>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [run](../../../../functions/src/cli/tests_cmd/run.md)
- [render_awkward](../../../../functions/src/core/test_generator/render_awkward.md)
- [every_scaffold_is_counted_and_starts_as_not_implemented](../../../../functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented.md)
- [test_file_name_long_multibyte_title_does_not_panic](../../../../functions/src/core/test_generator/test_file_name_long_multibyte_title_does_not_panic.md)
- [jest_template_valid_syntax](../../../../functions/src/core/test_generator/jest_template_valid_syntax.md)
- [pytest_template_valid_syntax](../../../../functions/src/core/test_generator/pytest_template_valid_syntax.md)
- [cargo_template_valid_syntax](../../../../functions/src/core/test_generator/cargo_template_valid_syntax.md)
- [go_template_valid_syntax](../../../../functions/src/core/test_generator/go_template_valid_syntax.md)
- [generic_template_valid](../../../../functions/src/core/test_generator/generic_template_valid.md)
- [test_file_name_format](../../../../functions/src/core/test_generator/test_file_name_format.md)
- [test_file_name_truncated](../../../../functions/src/core/test_generator/test_file_name_truncated.md)
- [framework_from_name_override](../../../../functions/src/core/test_generator/framework_from_name_override.md)
