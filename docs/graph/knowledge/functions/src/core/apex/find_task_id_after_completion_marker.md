---
type: Rust Function
title: find_task_id_after_completion_marker
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L380-L393
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:bd22dc97464073251b9bc9d0bfb6f9a306547e4311e3a7cea3623193895e87b6
x-okf-rs-body-hash: sha256:bb3d8c45c6d47fa5ee16925184895ee8a297815c15d2b049d43002219c1c40d2
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/apex/extract_completed_task_ids
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn find_task_id_after_completion_marker(line: &str) -> Option<String>`

# Called by

- [extract_completed_task_ids](../../../../functions/src/core/apex/extract_completed_task_ids.md)
