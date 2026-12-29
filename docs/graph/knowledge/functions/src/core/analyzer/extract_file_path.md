---
type: Rust Function
title: extract_file_path
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L410-L420
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a8befe2bcfb468794e9cb6e8e6932e29fd91170b8a497d76b871e2867713c08d
x-okf-rs-body-hash: sha256:ce2daf4898267d65f3299bc14c686ede10f496681dfa74cdbe1a634995b6469d
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/analyzer/structural_cross_check
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_file_path_accepts_recognized_source_extensions
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_file_path_rejects_non_paths
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_file_path(token: &str) -> Option<String>`

# Called by

- [structural_cross_check](../../../../functions/src/core/analyzer/structural_cross_check.md)
- [extract_file_path_accepts_recognized_source_extensions](../../../../functions/src/core/analyzer/extract_file_path_accepts_recognized_source_extensions.md)
- [extract_file_path_rejects_non_paths](../../../../functions/src/core/analyzer/extract_file_path_rejects_non_paths.md)
