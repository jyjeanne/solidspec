---
type: Rust Function
title: satisfaction_rate_100_gives_satisfied_status
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/evidence.rs#L276-L292
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b21c3037f48edc5347837698941bef22f557cf859ff461aaae6d44c17d021748
x-okf-rs-body-hash: sha256:4fa1f59ac36a592e1358ab4174004cb4a5065835a1a37f13dbba4c66b1d6889d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/evidence/write_test_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/collect_evidence
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn satisfaction_rate_100_gives_satisfied_status()`

# Calls

- [write_test_file](../../../../functions/src/core/evidence/write_test_file.md)
- [collect_evidence](../../../../functions/src/core/evidence/collect_evidence.md)
