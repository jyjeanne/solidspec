---
type: Rust Function
title: render_pytest
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L427-L469
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:208461a2c60e775d4076bf9810ca1fb590e401dc83ba9a13e67ec69f93917a75
x-okf-rs-body-hash: sha256:eaf5409c287300d56a1392167382504d1c2a87075430dc8bc7168a267749a02e
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/scenario_names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/py_docstring
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_pytest( feature: &str, idx: usize, title: &str, priority: &str, scenarios: &[AcceptanceScenario], ) -> String`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [scenario_names](../../../../functions/src/core/test_generator/scenario_names.md)
- [py_docstring](../../../../functions/src/core/test_generator/py_docstring.md)

# Called by

- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
