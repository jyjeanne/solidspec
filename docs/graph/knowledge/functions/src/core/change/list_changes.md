---
type: Rust Function
title: list_changes
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/change.rs#L284-L333
x-okf-rs-fingerprint: sha256:0af863dc7d9bacf6b0020738a9f4091ad59d45ab3c725c9d572208440724a288
x-okf-rs-body-hash: sha256:5b57b23c1a6fa836262ddf9a02a6354235579936da764b71821d52d446ff9c7e
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/change/ChangeMetadata/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/change/run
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

`pub fn list_changes(feature_dir: &Path) -> Result<Vec<ChangeInfo>>`

# Calls

- [load](../../../../functions/src/core/change/ChangeMetadata/load.md)

# Called by

- [run](../../../../functions/src/cli/change/run.md)
- [list_changes_finds_all](../../../../functions/src/core/change/list_changes_finds_all.md)
- [list_changes_skips_archive_directory](../../../../functions/src/core/change/list_changes_skips_archive_directory.md)
