---
type: Rust Function
title: write_script
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L132-L142
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:cd49c1e14fccf1b1d3ae15da1f4a10361871b250d1c0a91ea7497015139b22c4
x-okf-rs-body-hash: sha256:a13309064621d7e222a29a1b7d38f5c31af34d00d90846981539800885b8770a
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/apex/extract_skill
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_script(path: &Path, bytes: &[u8]) -> Result<()>`

# Called by

- [extract_skill](../../../../functions/src/core/apex/extract_skill.md)
