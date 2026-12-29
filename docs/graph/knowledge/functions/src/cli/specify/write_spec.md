---
type: Rust Function
title: write_spec
generated:
  by: okf-rs/0.9.0
  at: "2026-07-05T10:00:58Z"
x-okf-rs-source: src/cli/specify.rs#L151-L210
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6b573ff5bff1f37ca05b50b559e2c70b37b90722f65d53d3f13b32a00fff5ac6
x-okf-rs-body-hash: sha256:3dfa775752d50f677bdff7eeb034b7fc1902cb19cb6dd58870a04ae14f224805
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/is_intent_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/load_template
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/validate_spec_quality
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_spec( feature_dir: &std::path::Path, checklists_dir: &std::path::Path, vars: &HashMap<String, String>, schema: &str, project_root: &std::path::Path, preset_priorities: &[(String, u32)], ) -> Result<()>`

# Calls

- [is_intent_schema](../../../../functions/src/core/schema/is_intent_schema.md)
- [load_template](../../../../functions/src/templates/resolver/load_template.md)
- [render](../../../../functions/src/templates/render.md)
- [validate_spec_quality](../../../../functions/src/core/spec_parser/validate_spec_quality.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
