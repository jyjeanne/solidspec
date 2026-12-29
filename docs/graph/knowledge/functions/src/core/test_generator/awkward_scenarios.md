---
type: Rust Function
title: awkward_scenarios
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L630-L648
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:225805ded41fe8f7814bb40e9a834602eed013b3d5efd7a5a50d0dbc905f9351
x-okf-rs-body-hash: sha256:4a3adc69a3d075a4137fbe41f87b6ca871048402921d63498a3f96b5d3b12df6
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/test_generator/render_awkward
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/scenario_names_are_unique_and_never_empty
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn awkward_scenarios() -> Vec<AcceptanceScenario>`

# Called by

- [render_awkward](../../../../functions/src/core/test_generator/render_awkward.md)
- [scenario_names_are_unique_and_never_empty](../../../../functions/src/core/test_generator/scenario_names_are_unique_and_never_empty.md)
