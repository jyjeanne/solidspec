---
type: Rust Module
title: change
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: tests/change.rs#L1-L161
x-okf-rs-fingerprint: sha256:ced260819c24691c667818811c9433008de9bef2c0255481a9017c6e096e6bd2
x-okf-rs-body-hash: sha256:1110629d266961a178a9dbeeffbd446bffdddca971cfd5cd6b8f0b54d38c73a1
x-okf-rs-relationships:
  imports:
  - target: external/predicates-prelude
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  - target: external/common-solidspec
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [init_project_with_feature](../../functions/tests/change/init_project_with_feature.md)
- [change_propose_creates_directory_and_files](../../functions/tests/change/change_propose_creates_directory_and_files.md)
- [change_list_shows_active_changes](../../functions/tests/change/change_list_shows_active_changes.md)
- [change_archive_merges_deltas_and_moves_to_archive](../../functions/tests/change/change_archive_merges_deltas_and_moves_to_archive.md)
- [change_archive_stops_on_unknown_requirements_and_keeps_mentioned_ones](../../functions/tests/change/change_archive_stops_on_unknown_requirements_and_keeps_mentioned_ones.md)

# Imports

- `predicates::prelude::*`
- `tempfile::TempDir`
- `common::solidspec`

# Member of

- [solidspec](../../packages/solidspec.md)
