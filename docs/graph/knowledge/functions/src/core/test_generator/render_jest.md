---
type: Rust Function
title: render_jest
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L394-L425
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2e45bbc828fa45ad56772c69191d79041d83a1fbb31dd7b9cda51863fc9a9f77
x-okf-rs-body-hash: sha256:2d89112d6c814e2cbe7774a5f4e6f400487e22cd2925e6b2ba64023042df1568
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/test_generator/js_string
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_jest( feature: &str, idx: usize, title: &str, priority: &str, scenarios: &[AcceptanceScenario], ) -> String`

# Calls

- [js_string](../../../../functions/src/core/test_generator/js_string.md)

# Called by

- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
