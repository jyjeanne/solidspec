---
type: Rust Function
title: is_test_file
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/test_generator.rs#L298-L303
x-okf-rs-fingerprint: sha256:28f1cb3bf0e08c558e908b6b3b814927944c6101bf827906d691c886e23ce31d
x-okf-rs-body-hash: sha256:1e72f8a40a0eb56b6c01c13831a0679378aeb1324a3a601c2c9019b07884c872
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/analyzer/compute_drift
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/build_trace_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/collect_evidence
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_test_file(path: &Path) -> bool`

# Called by

- [compute_drift](../../../../functions/src/core/analyzer/compute_drift.md)
- [build_trace_graph](../../../../functions/src/core/artifact_graph/build_trace_graph.md)
- [collect_evidence](../../../../functions/src/core/evidence/collect_evidence.md)
- [every_scaffold_is_counted_and_starts_as_not_implemented](../../../../functions/src/core/test_generator/every_scaffold_is_counted_and_starts_as_not_implemented.md)
