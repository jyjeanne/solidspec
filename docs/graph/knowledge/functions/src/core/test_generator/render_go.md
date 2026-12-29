---
type: Rust Function
title: render_go
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L512-L554
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a5062062449e87a3091155d9344d99d6231f4a88622a6af9e738c0b5019cd411
x-okf-rs-body-hash: sha256:05ff85ea228191a893de82b9d85cc0860ae1fccfc472c6f778f57fbb7480ac88
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/test_generator/scenario_names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_go( feature: &str, idx: usize, title: &str, priority: &str, scenarios: &[AcceptanceScenario], ) -> String`

# Calls

- [scenario_names](../../../../functions/src/core/test_generator/scenario_names.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
