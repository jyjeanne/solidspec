---
type: Rust Method
title: load
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manifest.rs#L108-L111
x-okf-rs-fingerprint: sha256:bd38c411cc54f8731b5477567da22036fa4d206aaad6cc2d9043cd66ec04cfeb
x-okf-rs-body-hash: sha256:cb897a418209e0faec58cea45c11059428cc0c527ce10dc5eab8104e326433ca
x-okf-rs-relationships:
  calls:
  - target: functions/src/extensions/manifest/ExtensionManifest/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn load(path: &std::path::Path) -> Result<Self>`

# Calls

- [parse](../../../../../functions/src/extensions/manifest/ExtensionManifest/parse.md)

# Called by

- [add_extension_dev](../../../../../functions/src/extensions/manager/add_extension_dev.md)
