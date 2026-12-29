---
type: Rust Function
title: refactor_is_finished_only_once_the_scaffold_is_filled_in
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/tdd.rs#L600-L617
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d420a70ee4dde8b0ef8c58c7a37216a01a23d586cee9c743ad93a6b45164ba3d
x-okf-rs-body-hash: sha256:023859d076398d9c75733307b532247c6a8bbb6cec5a351769619aacc2e42465
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/tdd/scaffold_refactor_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/refactor_finished
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn refactor_is_finished_only_once_the_scaffold_is_filled_in()`

# Calls

- [scaffold_refactor_report](../../../../functions/src/core/tdd/scaffold_refactor_report.md)
- [refactor_finished](../../../../functions/src/core/tdd/refactor_finished.md)
