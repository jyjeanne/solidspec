---
type: Rust Function
title: task_story_link_gaps
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L656-L661
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:bb100f9d39064f0f1cc867acb69554f3311adb589997dc506cbe6ac4ff35fb2e
x-okf-rs-body-hash: sha256:e807005e5220f021782c09a5a8b09a84408ee6cac0ba99d7871ec6b330c717a4
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/check_task_story_links
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn task_story_link_gaps()`

# Calls

- [parse_spec_content](../../../../../functions/src/core/spec_parser/parse_spec_content.md)
- [check_task_story_links](../../../../../functions/src/core/review/checks/check_task_story_links.md)
