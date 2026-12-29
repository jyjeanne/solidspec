---
type: Rust Function
title: copy_embedded_scripts_creates_files
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L248-L265
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d0c09c929849bf63c0f8c910451a6b3aafe3b164d6f17e89c1275133013f7082
x-okf-rs-body-hash: sha256:997e84e860ce7b2be8f943a1a06ded45b62b7c944668580096f7b98fe26ae852
x-okf-rs-relationships:
  calls:
  - target: functions/src/templates/copy_embedded_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/bash_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/powershell_scripts
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn copy_embedded_scripts_creates_files()`

# Calls

- [copy_embedded_scripts](../../../functions/src/templates/copy_embedded_scripts.md)
- [bash_scripts](../../../functions/src/templates/bash_scripts.md)
- [powershell_scripts](../../../functions/src/templates/powershell_scripts.md)
