---
type: Rust Function
title: extract_scenarios
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L28-L44
x-okf-rs-fingerprint: sha256:99a252243211bf2057871f73df1d49b0a1ee8a235852d6791021c13dd5b39fa1
x-okf-rs-body-hash: sha256:84d783b5f358063afa05ce8c955561d10f0725d5882b6af179696757b04b4f35
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/test_generator/parse_single_scenario
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/extract_acceptance_criteria
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/extract_scenarios_from_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/scenario_splits_given_when_then
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/scenario_with_missing_when_skipped
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/jest_template_valid_syntax
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/empty_spec_returns_no_scenarios
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn extract_scenarios(spec: &ParsedSpec) -> Vec<AcceptanceScenario>`

# Calls

- [parse_single_scenario](../../../../functions/src/core/test_generator/parse_single_scenario.md)

# Called by

- [run](../../../../functions/src/cli/tests_cmd/run.md)
- [extract_acceptance_criteria](../../../../functions/src/core/tdd/extract_acceptance_criteria.md)
- [extract_scenarios_from_spec](../../../../functions/src/core/test_generator/extract_scenarios_from_spec.md)
- [scenario_splits_given_when_then](../../../../functions/src/core/test_generator/scenario_splits_given_when_then.md)
- [scenario_with_missing_when_skipped](../../../../functions/src/core/test_generator/scenario_with_missing_when_skipped.md)
- [jest_template_valid_syntax](../../../../functions/src/core/test_generator/jest_template_valid_syntax.md)
- [empty_spec_returns_no_scenarios](../../../../functions/src/core/test_generator/empty_spec_returns_no_scenarios.md)
