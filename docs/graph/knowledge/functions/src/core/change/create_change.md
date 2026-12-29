---
type: Rust Function
title: create_change
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L364-L397
x-okf-rs-fingerprint: sha256:1def7a1cd385ba9e9119e575233b8d313bced4f2cfc0d901ba991225c443e78b
x-okf-rs-body-hash: sha256:06e5cde31a3321551cd5a88a4d06ab3a218e42dd81e39635304577df8ec9cb71
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/ChangeMetadata/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/change/ChangeMetadata/save
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/change/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/create_and_archive_change_roundtrip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/list_changes_finds_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/list_changes_skips_archive_directory
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn create_change(feature_dir: &Path, title: &str) -> Result<(String, PathBuf)>`

# Calls

- [new](../../../../functions/src/core/change/ChangeMetadata/new.md)
- [save](../../../../functions/src/core/change/ChangeMetadata/save.md)

# Called by

- [run](../../../../functions/src/cli/change/run.md)
- [create_and_archive_change_roundtrip](../../../../functions/src/core/change/create_and_archive_change_roundtrip.md)
- [list_changes_finds_all](../../../../functions/src/core/change/list_changes_finds_all.md)
- [list_changes_skips_archive_directory](../../../../functions/src/core/change/list_changes_skips_archive_directory.md)
