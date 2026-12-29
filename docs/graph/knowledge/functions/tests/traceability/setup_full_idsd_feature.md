---
type: Rust Function
title: setup_full_idsd_feature
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:08:58Z"
x-okf-rs-source: tests/traceability.rs#L46-L183
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f2f6a969541578a559dae8a9b819cdd6dfe53337d370591607979d7bd4641858
x-okf-rs-body-hash: sha256:557ce8f7c171ab3b01fcefe57d9aa6dfd1e42e1a7808a2b13bc0a8ea426e54d3
x-okf-rs-relationships:
  called_by:
  - target: functions/tests/traceability/analyze_prints_traceability_chain_tree
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/traceability/trace_tree_shows_task_to_test_links
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/traceability/orphaned_requirement_produces_high_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/traceability/analyze_shows_intent_coverage_with_intent_md
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/traceability/evidence_update_reflects_in_intent_md_status
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn setup_full_idsd_feature(project_root: &std::path::Path) -> std::path::PathBuf`

# Called by

- [analyze_prints_traceability_chain_tree](../../../functions/tests/traceability/analyze_prints_traceability_chain_tree.md)
- [trace_tree_shows_task_to_test_links](../../../functions/tests/traceability/trace_tree_shows_task_to_test_links.md)
- [orphaned_requirement_produces_high_finding](../../../functions/tests/traceability/orphaned_requirement_produces_high_finding.md)
- [analyze_shows_intent_coverage_with_intent_md](../../../functions/tests/traceability/analyze_shows_intent_coverage_with_intent_md.md)
- [evidence_update_reflects_in_intent_md_status](../../../functions/tests/traceability/evidence_update_reflects_in_intent_md_status.md)
