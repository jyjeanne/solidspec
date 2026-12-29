---
type: Rust Function
title: check_task_story_links
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L291-L323
x-okf-rs-fingerprint: sha256:c41045b8be7a7314f5de55fab5a0a27f3425fc2de988b43d7ab94d395afcd9b6
x-okf-rs-body-hash: sha256:73adbc01c7b2ef7b9ab53fb2792dbc15dc7d9a555f20bbe936c2da6107bb5e8e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/task_story_link_gaps
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_task_story_links( spec: &spec_parser::ParsedSpec, tasks_content: &str, ) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
- [task_story_link_gaps](../../../../../functions/src/core/review/checks/task_story_link_gaps.md)
