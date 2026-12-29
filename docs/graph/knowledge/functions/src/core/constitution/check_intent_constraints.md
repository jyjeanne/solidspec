---
type: Rust Function
title: check_intent_constraints
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/constitution.rs#L165-L214
x-okf-rs-fingerprint: sha256:61b63b870bafba5f934018a5a8dfac1d434269a2c118323e3e756884948917ee
x-okf-rs-body-hash: sha256:73ffb8aad956740ed39e9f0e6f1c469fd8be8b688383f1910ca94c22a51145da
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn check_intent_constraints( intent: &super::intent_parser::IntentSpec, plan_content: &str, ) -> GateResult`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [generate](../../../../functions/src/cli/plan/generate.md)
