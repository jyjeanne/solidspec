---
type: Rust Method
title: as_str
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L50-L57
x-okf-rs-fingerprint: sha256:db3fc48dade46953a20e1fe9525c593bd7beca7dd54c69cefa4b74694dbcc615
x-okf-rs-body-hash: sha256:7f929df26c5a956dd20149ebc8b28ab1d2453d1257d1bf58c7b04ef98a6b6140
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/spcx/render_new
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/completions/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/evidence/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ship/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/PipelineConfig/validate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/extract_symbol_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/compute_drift
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/generates_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/tasks_for_req
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/tests_for_task
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/format_tree
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/build_trace_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/all_artifacts_in_default_graph_are_reachable
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/topological_order_is_deterministic_across_multiple_roots
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/extract_removed
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/merge_deltas
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/check_plan_compliance
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/check_intent_constraints
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/collect_evidence
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/update_intent_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/format_evidence_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/parse_severity
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/extract_section_body
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/extract_list_items
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/status_as_str_roundtrip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/review_intent_alignment
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/check_placeholders
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/extract_clarification_markers
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/framework_from_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_pytest
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/test_generator/render_go
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manifest/ExtensionManifest/validate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/resolve
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manifest/PresetManifest/validate
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn as_str(&self) -> &'static str`

# Called by

- [render_new](../../../../../functions/src/agents/spcx/render_new.md)
- [run](../../../../../functions/src/cli/completions/run.md)
- [run](../../../../../functions/src/cli/evidence/run.md)
- [run](../../../../../functions/src/cli/init/run.md)
- [run](../../../../../functions/src/cli/ship/run.md)
- [run](../../../../../functions/src/cli/tests_cmd/run.md)
- [validate](../../../../../functions/src/config/PipelineConfig/validate.md)
- [extract_symbol_name](../../../../../functions/src/core/analyzer/extract_symbol_name.md)
- [compute_drift](../../../../../functions/src/core/analyzer/compute_drift.md)
- [topological_order](../../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
- [detect_completion](../../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [generates_present](../../../../../functions/src/core/artifact_graph/ArtifactGraph/generates_present.md)
- [tasks_for_req](../../../../../functions/src/core/artifact_graph/TraceGraph/tasks_for_req.md)
- [tests_for_task](../../../../../functions/src/core/artifact_graph/TraceGraph/tests_for_task.md)
- [format_tree](../../../../../functions/src/core/artifact_graph/TraceGraph/format_tree.md)
- [build_trace_graph](../../../../../functions/src/core/artifact_graph/build_trace_graph.md)
- [all_artifacts_in_default_graph_are_reachable](../../../../../functions/src/core/artifact_graph/all_artifacts_in_default_graph_are_reachable.md)
- [topological_order_is_deterministic_across_multiple_roots](../../../../../functions/src/core/artifact_graph/topological_order_is_deterministic_across_multiple_roots.md)
- [extract_removed](../../../../../functions/src/core/change/extract_removed.md)
- [merge_deltas](../../../../../functions/src/core/change/merge_deltas.md)
- [check_plan_compliance](../../../../../functions/src/core/constitution/check_plan_compliance.md)
- [check_intent_constraints](../../../../../functions/src/core/constitution/check_intent_constraints.md)
- [collect_evidence](../../../../../functions/src/core/evidence/collect_evidence.md)
- [update_intent_status](../../../../../functions/src/core/evidence/update_intent_status.md)
- [format_evidence_report](../../../../../functions/src/core/evidence/format_evidence_report.md)
- [parse_severity](../../../../../functions/src/core/fan_out/parse_severity.md)
- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
- [extract_section_body](../../../../../functions/src/core/intent_parser/extract_section_body.md)
- [extract_list_items](../../../../../functions/src/core/intent_parser/extract_list_items.md)
- [status_as_str_roundtrip](../../../../../functions/src/core/intent_parser/status_as_str_roundtrip.md)
- [review_intent_alignment](../../../../../functions/src/core/review/checks/review_intent_alignment.md)
- [check_placeholders](../../../../../functions/src/core/review/checks/check_placeholders.md)
- [extract_clarification_markers](../../../../../functions/src/core/spec_parser/extract_clarification_markers.md)
- [framework_from_name](../../../../../functions/src/core/test_generator/framework_from_name.md)
- [render_pytest](../../../../../functions/src/core/test_generator/render_pytest.md)
- [render_go](../../../../../functions/src/core/test_generator/render_go.md)
- [validate](../../../../../functions/src/extensions/manifest/ExtensionManifest/validate.md)
- [resolve](../../../../../functions/src/extensions/registry/ExtensionRegistry/resolve.md)
- [validate](../../../../../functions/src/presets/manifest/PresetManifest/validate.md)
