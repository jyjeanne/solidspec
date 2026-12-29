---
type: Rust Function
title: load_constitution
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/constitution.rs#L37-L48
x-okf-rs-fingerprint: sha256:bcb547c456bbc6a99af2a1a4ffd2e7ed3e2b4ae0b5874c6c9596717416b6825e
x-okf-rs-body-hash: sha256:ba0d67621628a90939c6e4e272aa041738a0d4ccc619025330c054c233d47a7c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/constitution/parse_constitution
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/missing_constitution_returns_error_with_path
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/load_from_file
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn load_constitution(path: &Path) -> Result<Constitution>`

# Calls

- [parse_constitution](../../../../functions/src/core/constitution/parse_constitution.md)

# Called by

- [generate](../../../../functions/src/cli/plan/generate.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [missing_constitution_returns_error_with_path](../../../../functions/src/core/constitution/missing_constitution_returns_error_with_path.md)
- [load_from_file](../../../../functions/src/core/constitution/load_from_file.md)
