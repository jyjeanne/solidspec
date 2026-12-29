---
type: Rust Function
title: init_project_with_feature
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: tests/change.rs#L9-L20
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d048542d63b4fe60b948d26038e0cf78b220f58593c12c1cc530d72a51ecd217
x-okf-rs-body-hash: sha256:d5d45e4c31aa08dc0724442ca0f3e018cd3c5515c3f20829c790a5f735a74dc0
x-okf-rs-relationships:
  called_by:
  - target: functions/tests/change/change_propose_creates_directory_and_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/change/change_list_shows_active_changes
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/change/change_archive_merges_deltas_and_moves_to_archive
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn init_project_with_feature(dir: &std::path::Path)`

# Called by

- [change_propose_creates_directory_and_files](../../../functions/tests/change/change_propose_creates_directory_and_files.md)
- [change_list_shows_active_changes](../../../functions/tests/change/change_list_shows_active_changes.md)
- [change_archive_merges_deltas_and_moves_to_archive](../../../functions/tests/change/change_archive_merges_deltas_and_moves_to_archive.md)
