---
type: Rust Function
title: bundle_index_knows_generated_files_and_symbols
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L233-L245
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f8d93bc5f9e9f771b527f6d4ce54453460ce69284977662dbe91ab99aceb965b
x-okf-rs-body-hash: sha256:40cd481e71cb6d6a9d2ab59ffd6a1479d10506ebd82789f672631f702e07d44a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/write_sample_project
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/BundleIndex/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/okf/BundleIndex/has_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/BundleIndex/has_symbol
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn bundle_index_knows_generated_files_and_symbols()`

# Calls

- [write_sample_project](../../../../functions/src/core/okf/write_sample_project.md)
- [load](../../../../functions/src/core/okf/BundleIndex/load.md)
- [has_file](../../../../functions/src/core/okf/BundleIndex/has_file.md)
- [has_symbol](../../../../functions/src/core/okf/BundleIndex/has_symbol.md)
