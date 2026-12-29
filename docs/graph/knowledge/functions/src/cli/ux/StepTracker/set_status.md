---
type: Rust Method
title: set_status
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L71-L75
x-okf-rs-fingerprint: sha256:8ec5c0d09b5703af0804dde78752815af98e1b526418e299104dffc7172bba14
x-okf-rs-body-hash: sha256:ab04295a19e286a3aeb6c84fe6a44a11c689ef6f9cbfb5ccf92db670d07f3290
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/ux/step_tracker_add_and_update
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/step_tracker_out_of_bounds_noop
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn set_status(&mut self, idx: usize, status: StepStatus)`

# Called by

- [step_tracker_add_and_update](../../../../../functions/src/cli/ux/step_tracker_add_and_update.md)
- [step_tracker_out_of_bounds_noop](../../../../../functions/src/cli/ux/step_tracker_out_of_bounds_noop.md)
