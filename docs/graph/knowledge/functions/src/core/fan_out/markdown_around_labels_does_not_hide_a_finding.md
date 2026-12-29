---
type: Rust Function
title: markdown_around_labels_does_not_hide_a_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1033-L1046
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:837759900c16204fc5b9f6c302fe4b96ff7b1192a161559c59a07343e78a1a70
x-okf-rs-body-hash: sha256:71af9acef9f4d81e43f9bce83c711eb5f23f00c7efd6d38c4a80e238af4a4715
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/parse_findings_from_output
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn markdown_around_labels_does_not_hide_a_finding()`

# Calls

- [parse_findings_from_output](../../../../functions/src/core/fan_out/parse_findings_from_output.md)
- [extract_score](../../../../functions/src/core/fan_out/extract_score.md)
