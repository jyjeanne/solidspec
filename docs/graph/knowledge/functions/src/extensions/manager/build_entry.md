---
type: Rust Function
title: build_entry
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/extensions/manager.rs#L97-L136
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:09809184481b691795e044ec5f3fa02a45100ba72f058089e0ca22458a21916c
x-okf-rs-body-hash: sha256:e0e0d154d8ad846725d29f7d227cea2af898e2f27ebc4b1c55de25d814933635
x-okf-rs-relationships:
  called_by:
  - target: functions/src/extensions/manager/add_extension_dev
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn build_entry(manifest: &ExtensionManifest, dev: bool) -> ExtensionEntry`

# Called by

- [add_extension_dev](../../../../functions/src/extensions/manager/add_extension_dev.md)
