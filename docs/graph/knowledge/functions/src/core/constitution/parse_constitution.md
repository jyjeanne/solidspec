---
type: Rust Function
title: parse_constitution
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/constitution.rs#L50-L91
x-okf-rs-fingerprint: sha256:a5941efc06949ddf7a55c607fd10f7d9136546743b0f58707e3d0a0623e58433
x-okf-rs-body-hash: sha256:1e519b58a7de3515a6e0d141d36b27dbf26f22db499040c7562327f74a9a4402
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/constitution/load_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/load_valid_constitution_extracts_all_gates
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/gate_evaluation_passes_when_no_violations
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/gate_evaluation_fails_with_violation_details
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/custom_constitution_with_only_simplicity
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn parse_constitution(content: &str) -> Result<Constitution>`

# Called by

- [load_constitution](../../../../functions/src/core/constitution/load_constitution.md)
- [load_valid_constitution_extracts_all_gates](../../../../functions/src/core/constitution/load_valid_constitution_extracts_all_gates.md)
- [gate_evaluation_passes_when_no_violations](../../../../functions/src/core/constitution/gate_evaluation_passes_when_no_violations.md)
- [gate_evaluation_fails_with_violation_details](../../../../functions/src/core/constitution/gate_evaluation_fails_with_violation_details.md)
- [custom_constitution_with_only_simplicity](../../../../functions/src/core/constitution/custom_constitution_with_only_simplicity.md)
