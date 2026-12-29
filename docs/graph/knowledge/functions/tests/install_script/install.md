---
type: Rust Function
title: install
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: tests/install_script.rs#L10-L44
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:afb33076628c233264bb4a0a3d2eeb5a7199692209bdca11bda6667e0d502e12
x-okf-rs-body-hash: sha256:2f32231da15fd3938e3e6885838f37128e3aca2743a2ea0b4cbbaaaf7adfdc1b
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

`fn install(checksum: Option<&str>) -> Option<(TempDir, Output)>`

# Called by

- [installs_when_the_checksum_matches](../../../functions/tests/install_script/installs_when_the_checksum_matches.md)
- [installs_nothing_when_the_checksum_differs](../../../functions/tests/install_script/installs_nothing_when_the_checksum_differs.md)
- [warns_when_the_release_has_no_checksum](../../../functions/tests/install_script/warns_when_the_release_has_no_checksum.md)
