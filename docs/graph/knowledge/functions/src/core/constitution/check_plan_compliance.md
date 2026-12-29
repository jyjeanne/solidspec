---
type: Rust Function
title: check_plan_compliance
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/constitution.rs#L117-L159
x-okf-rs-fingerprint: sha256:64ca520056463b3142cadbfc02cfc4f76e13048d5403843c8088d1c1231dac9e
x-okf-rs-body-hash: sha256:1348592ebcfbf297bf8129de905290318c8797444bb644da43fa2c2c888c2237
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/constitution/strip_constitution_section
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/gate_evaluation_passes_when_no_violations
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/gate_evaluation_fails_with_violation_details
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn check_plan_compliance(constitution: &Constitution, plan_content: &str) -> Vec<GateResult>`

# Calls

- [strip_constitution_section](../../../../functions/src/core/constitution/strip_constitution_section.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [generate](../../../../functions/src/cli/plan/generate.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [gate_evaluation_passes_when_no_violations](../../../../functions/src/core/constitution/gate_evaluation_passes_when_no_violations.md)
- [gate_evaluation_fails_with_violation_details](../../../../functions/src/core/constitution/gate_evaluation_fails_with_violation_details.md)
