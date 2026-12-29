---
type: Rust Method
title: parse
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L85-L88
x-okf-rs-fingerprint: sha256:8d1133145d4a261c3f88a526e4337476eed16090388c79e827aa658ebdbf95a9
x-okf-rs-body-hash: sha256:d22b63f7c8219d231da2a0a04bd7a25cccf9e2b5a94fac3b8d4f8176c5366ba1
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/spcx/schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/resolve_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/list_available_schemas
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/parse_spec_driven_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/parse_minimal_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/parse_security_first_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/schema_converts_to_valid_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/spec_driven_schema_has_ship_artifact
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/intent_driven_schema_has_ship_artifact
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/intent_driven_schema_has_evidence_artifact
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/parse_apex_driven_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/apex_driven_has_apex_not_implement
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/apex_driven_apex_requires_tasks
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/apex_driven_schema_has_ship_artifact
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/apex_driven_converts_to_valid_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/parse_intent_apex_schema
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/intent_apex_has_apex_not_implement
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/intent_apex_evidence_requires_apex_not_implement
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/intent_apex_has_intent_and_evidence
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/intent_apex_converts_to_valid_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn parse(yaml: &str) -> Result<Self>`

# Calls

- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)

# Called by

- [schema](../../../../../functions/src/agents/spcx/schema.md)
- [implement_is_complete_only_once_every_task_is_checked](../../../../../functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked.md)
- [ship_waits_for_every_code_writing_phase](../../../../../functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase.md)
- [a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires](../../../../../functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires.md)
- [resolve_schema](../../../../../functions/src/core/schema/resolve_schema.md)
- [list_available_schemas](../../../../../functions/src/core/schema/list_available_schemas.md)
- [parse_spec_driven_schema](../../../../../functions/src/core/schema/parse_spec_driven_schema.md)
- [parse_minimal_schema](../../../../../functions/src/core/schema/parse_minimal_schema.md)
- [parse_security_first_schema](../../../../../functions/src/core/schema/parse_security_first_schema.md)
- [schema_converts_to_valid_graph](../../../../../functions/src/core/schema/schema_converts_to_valid_graph.md)
- [spec_driven_schema_has_ship_artifact](../../../../../functions/src/core/schema/spec_driven_schema_has_ship_artifact.md)
- [intent_driven_schema_has_ship_artifact](../../../../../functions/src/core/schema/intent_driven_schema_has_ship_artifact.md)
- [intent_driven_schema_has_evidence_artifact](../../../../../functions/src/core/schema/intent_driven_schema_has_evidence_artifact.md)
- [parse_apex_driven_schema](../../../../../functions/src/core/schema/parse_apex_driven_schema.md)
- [apex_driven_has_apex_not_implement](../../../../../functions/src/core/schema/apex_driven_has_apex_not_implement.md)
- [apex_driven_apex_requires_tasks](../../../../../functions/src/core/schema/apex_driven_apex_requires_tasks.md)
- [apex_driven_schema_has_ship_artifact](../../../../../functions/src/core/schema/apex_driven_schema_has_ship_artifact.md)
- [apex_driven_converts_to_valid_graph](../../../../../functions/src/core/schema/apex_driven_converts_to_valid_graph.md)
- [parse_intent_apex_schema](../../../../../functions/src/core/schema/parse_intent_apex_schema.md)
- [intent_apex_has_apex_not_implement](../../../../../functions/src/core/schema/intent_apex_has_apex_not_implement.md)
- [intent_apex_evidence_requires_apex_not_implement](../../../../../functions/src/core/schema/intent_apex_evidence_requires_apex_not_implement.md)
- [intent_apex_has_intent_and_evidence](../../../../../functions/src/core/schema/intent_apex_has_intent_and_evidence.md)
- [intent_apex_converts_to_valid_graph](../../../../../functions/src/core/schema/intent_apex_converts_to_valid_graph.md)
