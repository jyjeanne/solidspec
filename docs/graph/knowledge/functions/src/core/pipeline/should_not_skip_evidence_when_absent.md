---
type: Rust Function
title: should_not_skip_evidence_when_absent
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L680-L684
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:da48b6574b089204d28604e83f495682ed4ec18103c10fd3e344638557f9edbf
x-okf-rs-body-hash: sha256:09082231dbe232555a58f0cfdd9ab592dcdb9a5c791ec83872d697f3ea286b2d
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

`fn should_not_skip_evidence_when_absent()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
