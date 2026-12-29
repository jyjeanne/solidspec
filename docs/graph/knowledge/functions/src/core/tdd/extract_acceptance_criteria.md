---
type: Rust Function
title: extract_acceptance_criteria
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/tdd.rs#L312-L371
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2ee3b9236a17efbd243b9ac77b5e5b9763535547a5356d02e5b560b3b6134768
x-okf-rs-body-hash: sha256:1c8d9258dcd017b18da248e22355e247f017b4a3fdc6a7731eee5196fcaa5f78
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/extract_scenarios
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/tdd/scaffold_red_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/extract_criteria_handles_subsection_headers
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_acceptance_criteria(feature_dir: &Path) -> Vec<String>`

# Calls

- [parse_spec_content](../../../../functions/src/core/spec_parser/parse_spec_content.md)
- [extract_scenarios](../../../../functions/src/core/test_generator/extract_scenarios.md)

# Called by

- [scaffold_red_report](../../../../functions/src/core/tdd/scaffold_red_report.md)
- [extract_criteria_handles_subsection_headers](../../../../functions/src/core/tdd/extract_criteria_handles_subsection_headers.md)
