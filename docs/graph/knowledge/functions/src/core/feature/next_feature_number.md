---
type: Rust Function
title: next_feature_number
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/core/feature.rs#L17-L50
x-okf-rs-fingerprint: sha256:6dc897ad5e6012bbd0ebe4ec66541d649dd41ec0215c3b6864664a14ace16e50
x-okf-rs-body-hash: sha256:385deb98079395aec77db792dd17f9577290fbb2bbd68b3e5f7ca6e06c3885c9
x-okf-rs-relationships:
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
  - target: functions/src/core/feature/empty_specs_returns_001
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/nonexistent_specs_returns_001
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/existing_001_002_returns_003
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/non_sequential_gaps_use_global_max_plus_one
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/ignores_non_matching_dirs
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn next_feature_number(specs_dir: &Path) -> Result<u32>`

# Called by

- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [empty_specs_returns_001](../../../../functions/src/core/feature/empty_specs_returns_001.md)
- [nonexistent_specs_returns_001](../../../../functions/src/core/feature/nonexistent_specs_returns_001.md)
- [existing_001_002_returns_003](../../../../functions/src/core/feature/existing_001_002_returns_003.md)
- [non_sequential_gaps_use_global_max_plus_one](../../../../functions/src/core/feature/non_sequential_gaps_use_global_max_plus_one.md)
- [ignores_non_matching_dirs](../../../../functions/src/core/feature/ignores_non_matching_dirs.md)
