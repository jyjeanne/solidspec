---
type: Rust Function
title: validate_spec_quality
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/spec_parser.rs#L162-L196
x-okf-rs-fingerprint: sha256:47331024bd976fccc36ffdfd3afd031ce4f278186d652db882bb81a386eef964
x-okf-rs-body-hash: sha256:8593bada10de7100beb47fe6d84cbfc8037063c783df2f129f6b814eb6a9ee5d
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/specify/write_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/validate_spec_detects_impl_details
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/validate_spec_clean_passes
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/validate_spec_too_many_markers
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn validate_spec_quality(content: &str) -> Vec<String>`

# Called by

- [write_spec](../../../../functions/src/cli/specify/write_spec.md)
- [validate_spec_detects_impl_details](../../../../functions/src/core/spec_parser/validate_spec_detects_impl_details.md)
- [validate_spec_clean_passes](../../../../functions/src/core/spec_parser/validate_spec_clean_passes.md)
- [validate_spec_too_many_markers](../../../../functions/src/core/spec_parser/validate_spec_too_many_markers.md)
