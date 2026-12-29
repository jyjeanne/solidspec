---
type: Rust Function
title: story_labels_only_in_story_phases
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T22:56:06Z"
x-okf-rs-source: src/core/task_generator.rs#L253-L291
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f4d2097366e003fe27d38ffda2aa84d7a26f2c5217108c7d6fe081e67be552f4
x-okf-rs-body-hash: sha256:ca4e5033b500c3a39e19a05102722c191f721497ee3443942e6f2e117ce7010d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/generate_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/Task/format
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn story_labels_only_in_story_phases()`

# Calls

- [generate_tasks](../../../../functions/src/core/task_generator/generate_tasks.md)
- [format](../../../../functions/src/core/task_generator/Task/format.md)
