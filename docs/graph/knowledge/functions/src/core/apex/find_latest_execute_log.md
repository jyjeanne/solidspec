---
type: Rust Function
title: find_latest_execute_log
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L430-L444
x-okf-rs-fingerprint: sha256:8ca92840cbc993b05ca8aadb5597ce4a9b3ed20b2015889b49620f245d3e92ef
x-okf-rs-body-hash: sha256:2a0819c23f1b59303a4356051333660933edb580c814055e5329fc45393d4c02
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/apex/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/find_latest_execute_log_finds_log_in_subdir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/find_latest_execute_log_returns_none_when_empty
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn find_latest_execute_log(apex_output_dir: &Path) -> Option<PathBuf>`

# Called by

- [run](../../../../functions/src/cli/apex/run.md)
- [find_latest_execute_log_finds_log_in_subdir](../../../../functions/src/core/apex/find_latest_execute_log_finds_log_in_subdir.md)
- [find_latest_execute_log_returns_none_when_empty](../../../../functions/src/core/apex/find_latest_execute_log_returns_none_when_empty.md)
