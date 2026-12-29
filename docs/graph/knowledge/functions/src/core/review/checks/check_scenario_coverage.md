---
type: Rust Function
title: check_scenario_coverage
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L220-L252
x-okf-rs-fingerprint: sha256:9b7dcc912afe4e2f85f1557534ca8501cb598edcadba7fd6cd3e662ba1065ddf
x-okf-rs-body-hash: sha256:8df36046e24b52817efee5ddcddc18e0ea285db7ce9b334e1f07b07d17153c19
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_scenario_coverage(spec: &spec_parser::ParsedSpec) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
