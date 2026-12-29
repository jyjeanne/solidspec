---
type: Rust Module
title: manifest
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manifest.rs#L1-L377
x-okf-rs-fingerprint: sha256:d287ae0a76ee46c44817cf5204489e796676cac49891db51ee09f453fb4d19a1
x-okf-rs-body-hash: sha256:8e7855325aa257918e4deff59375b1f35bdd86d1f6d482fc27486ca9ebb1e579
x-okf-rs-relationships:
  imports:
  - target: external/std-sync-lazylock
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-result-bail
    resolved_by: tree-sitter
    confidence: exact
  - target: external/regex-regex
    resolved_by: tree-sitter
    confidence: exact
  - target: external/serde-deserialize-serialize
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [ExtensionManifest](../../../classes/src/extensions/manifest/ExtensionManifest.md)
- [ExtensionInfo](../../../classes/src/extensions/manifest/ExtensionInfo.md)
- [ExtensionRequires](../../../classes/src/extensions/manifest/ExtensionRequires.md)
- [ToolRequirement](../../../classes/src/extensions/manifest/ToolRequirement.md)
- [default_true](../../../functions/src/extensions/manifest/default_true.md)
- [ExtensionProvides](../../../classes/src/extensions/manifest/ExtensionProvides.md)
- [ExtensionCommand](../../../classes/src/extensions/manifest/ExtensionCommand.md)
- [ExtensionConfig](../../../classes/src/extensions/manifest/ExtensionConfig.md)
- [HookDef](../../../classes/src/extensions/manifest/HookDef.md)
- [load](../../../functions/src/extensions/manifest/ExtensionManifest/load.md)
- [parse](../../../functions/src/extensions/manifest/ExtensionManifest/parse.md)
- [validate](../../../functions/src/extensions/manifest/ExtensionManifest/validate.md)
- [parse_valid_manifest](../../../functions/src/extensions/manifest/parse_valid_manifest.md)
- [missing_required_fields_errors](../../../functions/src/extensions/manifest/missing_required_fields_errors.md)
- [invalid_version_specifier_errors](../../../functions/src/extensions/manifest/invalid_version_specifier_errors.md)
- [invalid_hook_trigger_errors](../../../functions/src/extensions/manifest/invalid_hook_trigger_errors.md)
- [valid_hooks_accepted](../../../functions/src/extensions/manifest/valid_hooks_accepted.md)
- [invalid_extension_id_errors](../../../functions/src/extensions/manifest/invalid_extension_id_errors.md)
- [invalid_command_name_errors](../../../functions/src/extensions/manifest/invalid_command_name_errors.md)
- [description_over_200_chars_errors](../../../functions/src/extensions/manifest/description_over_200_chars_errors.md)
- [empty_commands_list_errors](../../../functions/src/extensions/manifest/empty_commands_list_errors.md)
- [hook_referencing_undeclared_command_errors](../../../functions/src/extensions/manifest/hook_referencing_undeclared_command_errors.md)
- [hook_referencing_declared_command_passes](../../../functions/src/extensions/manifest/hook_referencing_declared_command_passes.md)

# Imports

- `std::sync::LazyLock`
- `anyhow::{Result, bail}`
- `regex::Regex`
- `serde::{Deserialize, Serialize}`
- `super::*`

# Member of

- [solidspec](../../../packages/solidspec.md)
