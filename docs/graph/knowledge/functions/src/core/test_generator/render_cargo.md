---
type: Rust Function
title: render_cargo
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L471-L510
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:32824c1c6d53a47b9884ca2524f2bfc092c5adc350ff5cc1096c613d8a3f222f
x-okf-rs-body-hash: sha256:564a18fdaa3e60560cc07cd9200211776d98956c16fb22e250d7e383fa05e772
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/test_generator/scenario_names
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_cargo( feature: &str, idx: usize, title: &str, priority: &str, scenarios: &[AcceptanceScenario], ) -> String`

# Calls

- [scenario_names](../../../../functions/src/core/test_generator/scenario_names.md)

# Called by

- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
