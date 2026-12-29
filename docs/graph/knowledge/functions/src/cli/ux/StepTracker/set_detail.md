---
type: Rust Method
title: set_detail
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L77-L81
x-okf-rs-fingerprint: sha256:11576e4a2acfaf377b49b47f531f0094c79e2fbec39f96db2e9455261f633806
x-okf-rs-body-hash: sha256:10c112689e5cc801f65e50959ddb39a7a066973be683be78ea8f23126180b148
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

`pub fn set_detail(&mut self, idx: usize, detail: impl Into<String>)`

# Called by

- [step_tracker_add_and_update](../../../../../functions/src/cli/ux/step_tracker_add_and_update.md)
- [step_tracker_out_of_bounds_noop](../../../../../functions/src/cli/ux/step_tracker_out_of_bounds_noop.md)
