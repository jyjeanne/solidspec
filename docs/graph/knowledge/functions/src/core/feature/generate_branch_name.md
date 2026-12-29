---
type: Rust Function
title: generate_branch_name
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/core/feature.rs#L58-L92
x-okf-rs-fingerprint: sha256:9d003509572d2628d0279238b00bd5fc6bdc207bf3ffff88862013b05c0ad8ba
x-okf-rs-body-hash: sha256:fcbc9443b36b19efa28570cfbb6952e3c703e0c63d8acf9ce9f624577b1a4337
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/feature/sanitize
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/generate_branch_name_from_description
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/empty_description_returns_error
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn generate_branch_name(description: &str) -> Result<String>`

# Calls

- [sanitize](../../../../functions/src/core/feature/sanitize.md)

# Called by

- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [generate_branch_name_from_description](../../../../functions/src/core/feature/generate_branch_name_from_description.md)
- [empty_description_returns_error](../../../../functions/src/core/feature/empty_description_returns_error.md)
