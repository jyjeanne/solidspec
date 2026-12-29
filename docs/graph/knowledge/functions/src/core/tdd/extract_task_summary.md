---
type: Rust Function
title: extract_task_summary
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/tdd.rs#L373-L381
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:7f0caf7923f98860f462efb71572a3424f064fab73f74da1a7608d84b0615a1b
x-okf-rs-body-hash: sha256:cfdab50b218fd8a1f50cab56f7810ac16ee14eee4f67c0fed9c2a17850d45a02
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/count_tasks
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/tdd/scaffold_red_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_task_summary(feature_dir: &Path) -> String`

# Calls

- [count_tasks](../../../../functions/src/core/task_generator/count_tasks.md)

# Called by

- [scaffold_red_report](../../../../functions/src/core/tdd/scaffold_red_report.md)
