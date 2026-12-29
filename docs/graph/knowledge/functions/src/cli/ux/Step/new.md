---
type: Rust Method
title: new
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L27-L33
x-okf-rs-fingerprint: sha256:1eeb4aec4294f0e15235e81ff7d9aebda8872e2806ec0d4b1e32be6c2f76125c
x-okf-rs-body-hash: sha256:514082234981fcadf227efe205ffcc24d33aded93f934a395ba590e1621fb318
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/ux/StepTracker/add
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/ux/step_transitions
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/cli/ux/step_detail_text
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn new(label: impl Into<String>) -> Self`

# Called by

- [add](../../../../../functions/src/cli/ux/StepTracker/add.md)
- [step_transitions](../../../../../functions/src/cli/ux/step_transitions.md)
- [step_detail_text](../../../../../functions/src/cli/ux/step_detail_text.md)
