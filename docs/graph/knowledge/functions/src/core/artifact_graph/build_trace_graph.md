---
type: Rust Function
title: build_trace_graph
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L442-L593
x-okf-rs-fingerprint: sha256:6e543953469fa380817008a5cae3ffc2e12a903420a120006d464c636a814522
x-okf-rs-body-hash: sha256:02fc59b8cdba7d6a2d439bafaa02ceb9c88c6abda56700be131ab30f6bbf8ee6
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/is_test_file
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/extracts_fr_ids_from_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/all_frs_orphaned_when_no_tasks_md
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/fr_with_task_not_orphaned
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/tasks_without_fr_refs_produce_orphaned_frs
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/req_to_task_links_created
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/intent_to_req_links_created_when_intent_md_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/task_to_test_link_when_test_mentions_task_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/format_tree_contains_fr_ids
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/no_spec_returns_none
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn build_trace_graph(feature_dir: &Path) -> Option<TraceGraph>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [is_test_file](../../../../functions/src/core/test_generator/is_test_file.md)

# Called by

- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [extracts_fr_ids_from_spec](../../../../functions/src/core/artifact_graph/extracts_fr_ids_from_spec.md)
- [all_frs_orphaned_when_no_tasks_md](../../../../functions/src/core/artifact_graph/all_frs_orphaned_when_no_tasks_md.md)
- [fr_with_task_not_orphaned](../../../../functions/src/core/artifact_graph/fr_with_task_not_orphaned.md)
- [tasks_without_fr_refs_produce_orphaned_frs](../../../../functions/src/core/artifact_graph/tasks_without_fr_refs_produce_orphaned_frs.md)
- [req_to_task_links_created](../../../../functions/src/core/artifact_graph/req_to_task_links_created.md)
- [intent_to_req_links_created_when_intent_md_present](../../../../functions/src/core/artifact_graph/intent_to_req_links_created_when_intent_md_present.md)
- [task_to_test_link_when_test_mentions_task_id](../../../../functions/src/core/artifact_graph/task_to_test_link_when_test_mentions_task_id.md)
- [format_tree_contains_fr_ids](../../../../functions/src/core/artifact_graph/format_tree_contains_fr_ids.md)
- [no_spec_returns_none](../../../../functions/src/core/artifact_graph/no_spec_returns_none.md)
