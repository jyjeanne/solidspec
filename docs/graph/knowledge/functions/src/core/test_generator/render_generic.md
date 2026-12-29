---
type: Rust Function
title: render_generic
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L556-L582
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1d6d3b37312223abd3f5f510b01bef3cd8bc058e57b65f3ddde3df8fa72c888d
x-okf-rs-body-hash: sha256:a1d60e66994cd2222ffb95f6360b1e1cd32799fa781eda5671a6c636404acdd5
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/test_generator/render_test_file
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn render_generic( feature: &str, idx: usize, title: &str, priority: &str, scenarios: &[AcceptanceScenario], ) -> String`

# Called by

- [render_test_file](../../../../functions/src/core/test_generator/render_test_file.md)
