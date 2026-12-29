---
type: Rust Function
title: structural_cross_check
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L305-L350
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:25d66e623929ce673b0aa65af8586d91ef720534c10e9877cab3cfe39f795d8f
x-okf-rs-body-hash: sha256:079d96ede7700bb60f75715bcbece4339b01ea834faa0aed2aabde60bbca2400
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/BundleIndex/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/analyzer/extract_symbol_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/BundleIndex/has_symbol
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_file_path
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/BundleIndex/has_file
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn structural_cross_check(tasks_content: &str, project_root: &Path) -> Option<Vec<Finding>>`

# Calls

- [load](../../../../functions/src/core/okf/BundleIndex/load.md)
- [extract_symbol_name](../../../../functions/src/core/analyzer/extract_symbol_name.md)
- [has_symbol](../../../../functions/src/core/okf/BundleIndex/has_symbol.md)
- [extract_file_path](../../../../functions/src/core/analyzer/extract_file_path.md)
- [has_file](../../../../functions/src/core/okf/BundleIndex/has_file.md)

# Called by

- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
