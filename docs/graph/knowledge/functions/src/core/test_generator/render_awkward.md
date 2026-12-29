---
type: Rust Function
title: render_awkward
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L650-L660
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:4d6d79aa39b3cf1ccaeffc8848ca45f027ab1655c7a2317ea0e929b949d2e7af
x-okf-rs-body-hash: sha256:92b419b68748e2bc79d39da6ad7cce06a05129e043b2b7b0a56fae631e99248c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/test_generator/framework_from_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/awkward_scenarios
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/test_generator/generated_rust_compiles_with_awkward_scenarios
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/generated_javascript_python_and_go_escape_awkward_scenarios
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_awkward(framework: &str) -> String`

# Calls

- [framework_from_name](../../../../functions/src/core/test_generator/framework_from_name.md)
- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
- [awkward_scenarios](../../../../functions/src/core/test_generator/awkward_scenarios.md)

# Called by

- [generated_rust_compiles_with_awkward_scenarios](../../../../functions/src/core/test_generator/generated_rust_compiles_with_awkward_scenarios.md)
- [generated_javascript_python_and_go_escape_awkward_scenarios](../../../../functions/src/core/test_generator/generated_javascript_python_and_go_escape_awkward_scenarios.md)
- [every_scaffold_is_counted_and_starts_as_not_implemented](../../../../functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented.md)
