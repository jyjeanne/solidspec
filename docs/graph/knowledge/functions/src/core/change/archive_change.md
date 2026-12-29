---
type: Rust Function
title: archive_change
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L400-L475
x-okf-rs-fingerprint: sha256:0857f335febecf71042c040aec5b8a1c1a58e75a64e274b2e585c4763c8f89f7
x-okf-rs-body-hash: sha256:0e9919fd419e599a6d703d16761194fca1da1bf2da4725b09e5ad4ea71bb37d8
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/parse_delta_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/ChangeMetadata/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/change/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/create_and_archive_change_roundtrip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/archive_nonexistent_change_errors
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn archive_change(feature_dir: &Path, slug: &str) -> Result<()>`

# Calls

- [parse_delta_spec](../../../../functions/src/core/change/parse_delta_spec.md)
- [merge_deltas](../../../../functions/src/core/change/merge_deltas.md)
- [load](../../../../functions/src/core/change/ChangeMetadata/load.md)

# Called by

- [run](../../../../functions/src/cli/change/run.md)
- [create_and_archive_change_roundtrip](../../../../functions/src/core/change/create_and_archive_change_roundtrip.md)
- [archive_nonexistent_change_errors](../../../../functions/src/core/change/archive_nonexistent_change_errors.md)
