---
type: Rust Function
title: parse_single_scenario
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L47-L91
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e5639c31d4ed75b75c58673cf48341e891b94aa20a7a0079d4d0f415891cc749
x-okf-rs-body-hash: sha256:b9f0df70a3dfa5b4ec5b66687a75de0fa1bb6a2791a6da84e2cd7d304d84eb29
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/test_generator/extract_scenarios
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn parse_single_scenario( raw: &str, story_index: usize, story_title: &str, story_priority: &str, ) -> Option<AcceptanceScenario>`

# Called by

- [extract_scenarios](../../../../functions/src/core/test_generator/extract_scenarios.md)
