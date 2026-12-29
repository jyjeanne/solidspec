---
type: Rust Function
title: format_report
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/analyzer.rs#L534-L613
x-okf-rs-fingerprint: sha256:d573ed71343b552898cbe637fe3f89192eab464f467679696a483e877ab9420d
x-okf-rs-body-hash: sha256:f53f1e1525aebd86ae1778f74e40825301e4e3966e1e6fabd4fe21c3a1d701a6
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/TraceGraph/format_tree
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/analyze/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/format_report_omits_structural_section_without_a_bundle
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/format_report_includes_structural_section_with_a_bundle
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_report(report: &AnalysisReport) -> String`

# Calls

- [format_tree](../../../../functions/src/core/artifact_graph/TraceGraph/format_tree.md)

# Called by

- [run](../../../../functions/src/cli/analyze/run.md)
- [format_report_omits_structural_section_without_a_bundle](../../../../functions/src/core/analyzer/format_report_omits_structural_section_without_a_bundle.md)
- [format_report_includes_structural_section_with_a_bundle](../../../../functions/src/core/analyzer/format_report_includes_structural_section_with_a_bundle.md)
