---
type: Rust Function
title: should_skip
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L66-L106
x-okf-rs-fingerprint: sha256:86a8bcbf57cf3f740c0daf2c18948909914a14064d0655188127f64160776989
x-okf-rs-body-hash: sha256:083ee673e9f951b31f2e1627f1cb08c5c6ecef1d9660e005cdbbcfc37457f867
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/all_tasks_checked
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/apex_finished
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/refactor_finished
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/schema_artifact_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/generates_present
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_specify_when_spec_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_clarify_when_no_markers
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_not_skip_clarify_when_markers_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_implement_when_all_tasks_done
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_not_skip_implement_when_tasks_pending
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/analyze_never_skipped
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_ship_when_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_not_skip_ship_when_report_absent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_evidence_when_report_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_not_skip_evidence_when_absent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_intent_when_intent_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_not_skip_intent_when_absent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_apex_false_when_no_apex_dir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_apex_false_when_apex_dir_empty
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_apex_false_when_run_dir_has_no_finish
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_apex_true_when_finish_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_apex_false_when_force
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_apex_ignores_file_entries_in_apex_dir
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_tests_when_dir_nonempty_via_schema_generates
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_unknown_phase_defaults_false_when_absent_from_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip_security_review_when_report_exists
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn should_skip(phase: &str, feature_dir: &Path, force: bool, graph: &ArtifactGraph) -> bool`

# Calls

- [parse_spec](../../../../functions/src/core/spec_parser/parse_spec.md)
- [all_tasks_checked](../../../../functions/src/core/artifact_graph/all_tasks_checked.md)
- [apex_finished](../../../../functions/src/core/artifact_graph/apex_finished.md)
- [refactor_finished](../../../../functions/src/core/tdd/refactor_finished.md)
- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
- [schema_artifact_id](../../../../functions/src/core/pipeline/schema_artifact_id.md)
- [generates_present](../../../../functions/src/core/artifact_graph/ArtifactGraph/generates_present.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
- [should_skip_specify_when_spec_exists](../../../../functions/src/core/pipeline/should_skip_specify_when_spec_exists.md)
- [should_skip_clarify_when_no_markers](../../../../functions/src/core/pipeline/should_skip_clarify_when_no_markers.md)
- [should_not_skip_clarify_when_markers_present](../../../../functions/src/core/pipeline/should_not_skip_clarify_when_markers_present.md)
- [should_skip_implement_when_all_tasks_done](../../../../functions/src/core/pipeline/should_skip_implement_when_all_tasks_done.md)
- [should_not_skip_implement_when_tasks_pending](../../../../functions/src/core/pipeline/should_not_skip_implement_when_tasks_pending.md)
- [analyze_never_skipped](../../../../functions/src/core/pipeline/analyze_never_skipped.md)
- [should_skip_ship_when_report_exists](../../../../functions/src/core/pipeline/should_skip_ship_when_report_exists.md)
- [should_not_skip_ship_when_report_absent](../../../../functions/src/core/pipeline/should_not_skip_ship_when_report_absent.md)
- [should_skip_evidence_when_report_exists](../../../../functions/src/core/pipeline/should_skip_evidence_when_report_exists.md)
- [should_not_skip_evidence_when_absent](../../../../functions/src/core/pipeline/should_not_skip_evidence_when_absent.md)
- [should_skip_intent_when_intent_exists](../../../../functions/src/core/pipeline/should_skip_intent_when_intent_exists.md)
- [should_not_skip_intent_when_absent](../../../../functions/src/core/pipeline/should_not_skip_intent_when_absent.md)
- [should_skip_apex_false_when_no_apex_dir](../../../../functions/src/core/pipeline/should_skip_apex_false_when_no_apex_dir.md)
- [should_skip_apex_false_when_apex_dir_empty](../../../../functions/src/core/pipeline/should_skip_apex_false_when_apex_dir_empty.md)
- [should_skip_apex_false_when_run_dir_has_no_finish](../../../../functions/src/core/pipeline/should_skip_apex_false_when_run_dir_has_no_finish.md)
- [should_skip_apex_true_when_finish_exists](../../../../functions/src/core/pipeline/should_skip_apex_true_when_finish_exists.md)
- [should_skip_apex_false_when_force](../../../../functions/src/core/pipeline/should_skip_apex_false_when_force.md)
- [should_skip_apex_ignores_file_entries_in_apex_dir](../../../../functions/src/core/pipeline/should_skip_apex_ignores_file_entries_in_apex_dir.md)
- [should_skip_tests_when_dir_nonempty_via_schema_generates](../../../../functions/src/core/pipeline/should_skip_tests_when_dir_nonempty_via_schema_generates.md)
- [should_skip_unknown_phase_defaults_false_when_absent_from_schema](../../../../functions/src/core/pipeline/should_skip_unknown_phase_defaults_false_when_absent_from_schema.md)
- [should_skip_security_review_when_report_exists](../../../../functions/src/core/pipeline/should_skip_security_review_when_report_exists.md)
