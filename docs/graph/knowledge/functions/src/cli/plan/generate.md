---
type: Rust Function
title: generate
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/cli/plan.rs#L47-L300
x-okf-rs-fingerprint: sha256:99669eb247d251875f4723cc11719d3f9948f38fe37b53215e729e38433742ff
x-okf-rs-body-hash: sha256:66ac47c7f437eb0a60e8a1f879b093790e98eff3d569534d786b08eab18b6b8c
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/parse_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/load_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/is_intent_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/parse_intent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/plan/write_scaffold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/get_preset_priorities
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/load_template
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/check_plan_compliance
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/constitution/check_intent_constraints
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn generate(feature_id: Option<&str>, schema: Option<&str>, force: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [parse_spec](../../../../functions/src/core/spec_parser/parse_spec.md)
- [load_constitution](../../../../functions/src/core/constitution/load_constitution.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [is_intent_schema](../../../../functions/src/core/schema/is_intent_schema.md)
- [parse_intent](../../../../functions/src/core/intent_parser/parse_intent.md)
- [write_scaffold](../../../../functions/src/cli/plan/write_scaffold.md)
- [get_preset_priorities](../../../../functions/src/presets/manager/get_preset_priorities.md)
- [load_template](../../../../functions/src/templates/resolver/load_template.md)
- [render](../../../../functions/src/templates/render.md)
- [check_plan_compliance](../../../../functions/src/core/constitution/check_plan_compliance.md)
- [check_intent_constraints](../../../../functions/src/core/constitution/check_intent_constraints.md)
