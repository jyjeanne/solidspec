---
type: Rust Method
title: from_str
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L41-L48
x-okf-rs-fingerprint: sha256:b34363fd57999b1a91700fa163a36fb5357bc73dff3ed0070d580d8fc1e1cd91
x-okf-rs-body-hash: sha256:385210162b5e30c1da9e103274bf8f5530062aa2fb9f57c39a3156551716d2bf
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/init/write_okf_mcp_config
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/round_trip_serialize_deserialize
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/change/ChangeMetadata/load
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/extract_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/status_from_str_variants
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/status_as_str_roundtrip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/vscode/merge_settings
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/vscode/merge_into_empty_creates_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/vscode/merge_preserves_existing_keys
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/vscode/deep_merge_nested_objects
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/vscode/arrays_replaced_not_merged
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manifest/ExtensionManifest/parse
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/registry/ExtensionRegistry/load
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manifest/PresetManifest/parse
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/registry/PresetRegistry/load
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_on_existing_codebase_generates_knowledge_graph_and_mcp_config
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/init/init_on_existing_codebase_preserves_other_mcp_servers_already_configured
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn from_str(s: &str) -> Self`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [write_okf_mcp_config](../../../../../functions/src/cli/init/write_okf_mcp_config.md)
- [load](../../../../../functions/src/config/RootConfig/load.md)
- [round_trip_serialize_deserialize](../../../../../functions/src/config/round_trip_serialize_deserialize.md)
- [load](../../../../../functions/src/core/change/ChangeMetadata/load.md)
- [extract_status](../../../../../functions/src/core/intent_parser/extract_status.md)
- [status_from_str_variants](../../../../../functions/src/core/intent_parser/status_from_str_variants.md)
- [status_as_str_roundtrip](../../../../../functions/src/core/intent_parser/status_as_str_roundtrip.md)
- [parse](../../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [merge_settings](../../../../../functions/src/core/vscode/merge_settings.md)
- [merge_into_empty_creates_file](../../../../../functions/src/core/vscode/merge_into_empty_creates_file.md)
- [merge_preserves_existing_keys](../../../../../functions/src/core/vscode/merge_preserves_existing_keys.md)
- [deep_merge_nested_objects](../../../../../functions/src/core/vscode/deep_merge_nested_objects.md)
- [arrays_replaced_not_merged](../../../../../functions/src/core/vscode/arrays_replaced_not_merged.md)
- [parse](../../../../../functions/src/extensions/manifest/ExtensionManifest/parse.md)
- [load](../../../../../functions/src/extensions/registry/ExtensionRegistry/load.md)
- [parse](../../../../../functions/src/presets/manifest/PresetManifest/parse.md)
- [load](../../../../../functions/src/presets/registry/PresetRegistry/load.md)
- [init_on_existing_codebase_generates_knowledge_graph_and_mcp_config](../../../../../functions/tests/init/init_on_existing_codebase_generates_knowledge_graph_and_mcp_config.md)
- [init_on_existing_codebase_preserves_other_mcp_servers_already_configured](../../../../../functions/tests/init/init_on_existing_codebase_preserves_other_mcp_servers_already_configured.md)
