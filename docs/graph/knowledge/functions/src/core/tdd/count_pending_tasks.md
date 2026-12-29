---
type: Rust Function
title: count_pending_tasks
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/tdd.rs#L383-L388
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:eb020430c675a052e0454f4c3ffbc6fc4849154e732fe32bb679e90f038c1309
x-okf-rs-body-hash: sha256:b8ba1474a1351a10341c3d1c174cbf3ee3a42a389785c5912e282e158a11ed3c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/count_tasks
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/tdd/scaffold_refactor_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn count_pending_tasks(feature_dir: &Path) -> usize`

# Calls

- [count_tasks](../../../../functions/src/core/task_generator/count_tasks.md)

# Called by

- [scaffold_refactor_report](../../../../functions/src/core/tdd/scaffold_refactor_report.md)
