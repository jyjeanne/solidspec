---
type: Rust Module
title: install_script
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: tests/install_script.rs#L1-L84
x-okf-rs-fingerprint: sha256:f0c770c709272db2c459cc8fc2a5570396e17c51e7dd3df91a0cebdf9e1c30c1
x-okf-rs-body-hash: sha256:074ce5737e30b7d7e81ae6f78d6af305ca11e62b0d5b54eecada1fcf3eb9feb0
x-okf-rs-relationships:
  imports:
  - target: external/std-process-command-output
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [install](../../functions/tests/install_script/install.md)
- [text](../../functions/tests/install_script/text.md)
- [installs_when_the_checksum_matches](../../functions/tests/install_script/installs_when_the_checksum_matches.md)
- [installs_nothing_when_the_checksum_differs](../../functions/tests/install_script/installs_nothing_when_the_checksum_differs.md)
- [warns_when_the_release_has_no_checksum](../../functions/tests/install_script/warns_when_the_release_has_no_checksum.md)

# Imports

- `std::process::{Command, Output}`
- `tempfile::TempDir`

# Member of

- [solidspec](../../packages/solidspec.md)
