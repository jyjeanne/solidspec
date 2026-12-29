---
type: Rust Function
title: detect_framework
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L127-L219
x-okf-rs-fingerprint: sha256:7015cb98a4b68404a32a5a3c9bdeec4f9754251e43433c5bc3100fe40d2d15be
x-okf-rs-body-hash: sha256:ca87717795c55296f1c69ad05758409b9b800437da5ee72cf4977d57e0a244a9
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_jest_from_package_json
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_typescript_with_tsconfig
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_cargo_test
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_pytest
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_go_test
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/detect_generic_when_no_files
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn detect_framework(project_root: &Path) -> TestFramework`

# Called by

- [run](../../../../functions/src/cli/tests_cmd/run.md)
- [detect_jest_from_package_json](../../../../functions/src/core/test_generator/detect_jest_from_package_json.md)
- [detect_typescript_with_tsconfig](../../../../functions/src/core/test_generator/detect_typescript_with_tsconfig.md)
- [detect_cargo_test](../../../../functions/src/core/test_generator/detect_cargo_test.md)
- [detect_pytest](../../../../functions/src/core/test_generator/detect_pytest.md)
- [detect_go_test](../../../../functions/src/core/test_generator/detect_go_test.md)
- [detect_generic_when_no_files](../../../../functions/src/core/test_generator/detect_generic_when_no_files.md)
