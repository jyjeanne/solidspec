---
type: Rust Function
title: should_skip_security_review_when_report_exists
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L916-L925
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:49a255709515f67a1af260b05a78f033117f24ee76f056344a62e5a11134c855
x-okf-rs-body-hash: sha256:00705a954418823ac0f845170fcfd9734501ce1cc0cb05d9682a58361b1108d6
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn should_skip_security_review_when_report_exists()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
