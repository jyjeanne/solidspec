---
type: Rust Method
title: parse
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manifest.rs#L65-L69
x-okf-rs-fingerprint: sha256:af547b5e01ae7172d5e736acb07eb1af8f5a7c6438d2085b9461e8239ec35503
x-okf-rs-body-hash: sha256:f21b3989811d433766c6d9a8ae3920309468811bc56b02a36641050b58d52346
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manifest/PresetManifest/validate
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/presets/manifest/PresetManifest/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/parse_valid_manifest
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/wrong_schema_version_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/invalid_semver_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/invalid_id_with_uppercase_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/unknown_template_type_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/invalid_version_specifier_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/description_over_200_chars_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/presets/manifest/missing_schema_version_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn parse(content: &str) -> Result<Self>`

# Calls

- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
- [validate](../../../../../functions/src/presets/manifest/PresetManifest/validate.md)

# Called by

- [load](../../../../../functions/src/presets/manifest/PresetManifest/load.md)
- [parse_valid_manifest](../../../../../functions/src/presets/manifest/parse_valid_manifest.md)
- [wrong_schema_version_errors](../../../../../functions/src/presets/manifest/wrong_schema_version_errors.md)
- [invalid_semver_errors](../../../../../functions/src/presets/manifest/invalid_semver_errors.md)
- [invalid_id_with_uppercase_errors](../../../../../functions/src/presets/manifest/invalid_id_with_uppercase_errors.md)
- [unknown_template_type_errors](../../../../../functions/src/presets/manifest/unknown_template_type_errors.md)
- [invalid_version_specifier_errors](../../../../../functions/src/presets/manifest/invalid_version_specifier_errors.md)
- [description_over_200_chars_errors](../../../../../functions/src/presets/manifest/description_over_200_chars_errors.md)
- [missing_schema_version_errors](../../../../../functions/src/presets/manifest/missing_schema_version_errors.md)
