---
type: Rust Method
title: parse
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manifest.rs#L113-L117
x-okf-rs-fingerprint: sha256:af547b5e01ae7172d5e736acb07eb1af8f5a7c6438d2085b9461e8239ec35503
x-okf-rs-body-hash: sha256:7c598dcaa1a8fef2b481cc291344c3028297eabe19f3a88bd2b2bf8b605eb5b2
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/from_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manifest/ExtensionManifest/validate
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/extensions/manifest/ExtensionManifest/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/parse_valid_manifest
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/missing_required_fields_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/invalid_hook_trigger_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/invalid_extension_id_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/invalid_command_name_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/empty_commands_list_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/hook_referencing_undeclared_command_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/invalid_version_specifier_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/valid_hooks_accepted
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/description_over_200_chars_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/extensions/manifest/hook_referencing_declared_command_passes
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn parse(content: &str) -> Result<Self>`

# Calls

- [from_str](../../../../../functions/src/core/intent_parser/IntentStatus/from_str.md)
- [validate](../../../../../functions/src/extensions/manifest/ExtensionManifest/validate.md)

# Called by

- [load](../../../../../functions/src/extensions/manifest/ExtensionManifest/load.md)
- [parse_valid_manifest](../../../../../functions/src/extensions/manifest/parse_valid_manifest.md)
- [missing_required_fields_errors](../../../../../functions/src/extensions/manifest/missing_required_fields_errors.md)
- [invalid_hook_trigger_errors](../../../../../functions/src/extensions/manifest/invalid_hook_trigger_errors.md)
- [invalid_extension_id_errors](../../../../../functions/src/extensions/manifest/invalid_extension_id_errors.md)
- [invalid_command_name_errors](../../../../../functions/src/extensions/manifest/invalid_command_name_errors.md)
- [empty_commands_list_errors](../../../../../functions/src/extensions/manifest/empty_commands_list_errors.md)
- [hook_referencing_undeclared_command_errors](../../../../../functions/src/extensions/manifest/hook_referencing_undeclared_command_errors.md)
- [invalid_version_specifier_errors](../../../../../functions/src/extensions/manifest/invalid_version_specifier_errors.md)
- [valid_hooks_accepted](../../../../../functions/src/extensions/manifest/valid_hooks_accepted.md)
- [description_over_200_chars_errors](../../../../../functions/src/extensions/manifest/description_over_200_chars_errors.md)
- [hook_referencing_declared_command_passes](../../../../../functions/src/extensions/manifest/hook_referencing_declared_command_passes.md)
