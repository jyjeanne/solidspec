---
type: Rust Method
title: new
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L61-L63
x-okf-rs-fingerprint: sha256:5c794fafee56c9a5c69b2402bdaef045e17848105d7328581e8aa54feca6b6ea
x-okf-rs-body-hash: sha256:dec1186c81ca3d9feb866555b78b4aa08b68c22bb3cb634b4f2faadb9e2bccce
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/ux/step_tracker_add_and_update
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/ux/step_tracker_out_of_bounds_noop
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn new() -> Self`

# Called by

- [step_tracker_add_and_update](../../../../../functions/src/cli/ux/step_tracker_add_and_update.md)
- [step_tracker_out_of_bounds_noop](../../../../../functions/src/cli/ux/step_tracker_out_of_bounds_noop.md)
