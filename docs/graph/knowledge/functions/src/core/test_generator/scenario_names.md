---
type: Rust Function
title: scenario_names
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L314-L332
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:13b028152a02984d514aabb4d47131e4d355c9a8b519f9f0c7b8e22d0b04fa8f
x-okf-rs-body-hash: sha256:2b3ba87ce83847e62cccff062ab959d23e29aaab11e4e13143d263b933fd0b5e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/test_generator/render_pytest
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_cargo
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_go
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/scenario_names_are_unique_and_never_empty
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn scenario_names(scenarios: &[AcceptanceScenario]) -> Vec<String>`

# Called by

- [render_pytest](../../../../functions/src/core/test_generator/render_pytest.md)
- [render_cargo](../../../../functions/src/core/test_generator/render_cargo.md)
- [render_go](../../../../functions/src/core/test_generator/render_go.md)
- [scenario_names_are_unique_and_never_empty](../../../../functions/src/core/test_generator/scenario_names_are_unique_and_never_empty.md)
