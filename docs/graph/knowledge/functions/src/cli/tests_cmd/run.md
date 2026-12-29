---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/cli/tests_cmd.rs#L6-L138
x-okf-rs-fingerprint: sha256:fe90315fb1e98352388c1d2745edc7583690dce1a611f547764c53bde0ba6452
x-okf-rs-body-hash: sha256:ac71b34d1bf3e94072f2019348debbe5be3c6bb2f0971ea01329a629a7a589bf
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/parse_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/extract_scenarios
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/framework_from_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_framework
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/test_file_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/is_generated_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run( feature_id: Option<&str>, framework: Option<&str>, output: Option<&str>, dry_run: bool, force: bool, ) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [parse_spec](../../../../functions/src/core/spec_parser/parse_spec.md)
- [extract_scenarios](../../../../functions/src/core/test_generator/extract_scenarios.md)
- [framework_from_name](../../../../functions/src/core/test_generator/framework_from_name.md)
- [detect_framework](../../../../functions/src/core/test_generator/detect_framework.md)
- [test_file_name](../../../../functions/src/core/test_generator/test_file_name.md)
- [is_generated_name](../../../../functions/src/core/test_generator/is_generated_name.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
