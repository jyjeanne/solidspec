---
type: Rust Function
title: step_tracker_out_of_bounds_noop
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L140-L144
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:3306e6fc991637fb8487418ef0654d11c05cfaa37ffd9b9200ed965615152729
x-okf-rs-body-hash: sha256:9121d64b9c5731028629c6d2608cddadd31e524b29bae682a30d2e4bc4adb0c4
x-okf-rs-relationships:
  calls:
  - target: functions/src/cli/ux/StepTracker/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/ux/StepTracker/set_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/StepTracker/set_detail
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn step_tracker_out_of_bounds_noop()`

# Calls

- [new](../../../../functions/src/cli/ux/StepTracker/new.md)
- [set_status](../../../../functions/src/cli/ux/StepTracker/set_status.md)
- [set_detail](../../../../functions/src/cli/ux/StepTracker/set_detail.md)
