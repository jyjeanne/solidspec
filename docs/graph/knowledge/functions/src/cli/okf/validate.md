---
type: Rust Function
title: validate
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/cli/okf.rs#L68-L87
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b38c04ee00d59c8983b0c2334e342f6755d8ee8a5876e8f25a90e9285072cbb8
x-okf-rs-body-hash: sha256:1fe1332d817794a7349a48e76a42989357a70971f4d02138510d0d99ecf28639
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/okf/validation_should_fail
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn validate(bundle: &Path, ci: bool) -> Result<()>`

# Calls

- [validation_should_fail](../../../../functions/src/core/okf/validation_should_fail.md)
