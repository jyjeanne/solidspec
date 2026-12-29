---
type: Rust Function
title: text
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: tests/install_script.rs#L46-L48
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:235488a6cb4d910b0c3eb3cbebf3f673d9c37ea729b4f80fb7358a701dca49a5
x-okf-rs-body-hash: sha256:3b9b3d670f4128288039c09f88c3a1280135420ce634b1100cdf5955a4f0ed33
x-okf-rs-relationships:
  called_by:
  - target: functions/tests/install_script/installs_when_the_checksum_matches
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/install_script/installs_nothing_when_the_checksum_differs
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/install_script/warns_when_the_release_has_no_checksum
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn text(bytes: &[u8]) -> String`

# Called by

- [installs_when_the_checksum_matches](../../../functions/tests/install_script/installs_when_the_checksum_matches.md)
- [installs_nothing_when_the_checksum_differs](../../../functions/tests/install_script/installs_nothing_when_the_checksum_differs.md)
- [warns_when_the_release_has_no_checksum](../../../functions/tests/install_script/warns_when_the_release_has_no_checksum.md)
