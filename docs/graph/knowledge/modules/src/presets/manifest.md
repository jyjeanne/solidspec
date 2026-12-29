---
type: Rust Module
title: manifest
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/presets/manifest.rs#L1-L229
x-okf-rs-fingerprint: sha256:aed9c347987902af5e7b9c06e3a4e939377b1b5cf33e0f88cb17fedb23efebc2
x-okf-rs-body-hash: sha256:5536738531b2b1b96b3975d0b2d892cde29264dc817b38d0f47ba889d86e103a
x-okf-rs-relationships:
  imports:
  - target: external/std-sync-lazylock
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-result-bail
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

- [PresetManifest](../../../classes/src/presets/manifest/PresetManifest.md)
- [PresetInfo](../../../classes/src/presets/manifest/PresetInfo.md)
- [PresetRequires](../../../classes/src/presets/manifest/PresetRequires.md)
- [PresetProvides](../../../classes/src/presets/manifest/PresetProvides.md)
- [PresetTemplate](../../../classes/src/presets/manifest/PresetTemplate.md)
- [load](../../../functions/src/presets/manifest/PresetManifest/load.md)
- [parse](../../../functions/src/presets/manifest/PresetManifest/parse.md)
- [validate](../../../functions/src/presets/manifest/PresetManifest/validate.md)
- [parse_valid_manifest](../../../functions/src/presets/manifest/parse_valid_manifest.md)
- [missing_schema_version_errors](../../../functions/src/presets/manifest/missing_schema_version_errors.md)
- [wrong_schema_version_errors](../../../functions/src/presets/manifest/wrong_schema_version_errors.md)
- [invalid_semver_errors](../../../functions/src/presets/manifest/invalid_semver_errors.md)
- [invalid_id_with_uppercase_errors](../../../functions/src/presets/manifest/invalid_id_with_uppercase_errors.md)
- [unknown_template_type_errors](../../../functions/src/presets/manifest/unknown_template_type_errors.md)
- [invalid_version_specifier_errors](../../../functions/src/presets/manifest/invalid_version_specifier_errors.md)
- [description_over_200_chars_errors](../../../functions/src/presets/manifest/description_over_200_chars_errors.md)

# Imports

- `std::sync::LazyLock`
- `anyhow::{Result, bail}`
- `serde::{Deserialize, Serialize}`
- `super::*`

# Member of

- [solidspec](../../../packages/solidspec.md)
