---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-06-02T19:57:24Z"
x-okf-rs-source: src/cli/completions.rs#L16-L28
x-okf-rs-fingerprint: sha256:88786168f6975070d75594d4f711309fbe53a87c9bda3ae75f2d5e9db0d9de31
x-okf-rs-body-hash: sha256:12be1e38948681824ee2cf973095c9feaed22744ef982f45ff8543b3e3bd31f7
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/completions/generate_completions
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(shell: &str) -> Result<()>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [generate_completions](../../../../functions/src/cli/completions/generate_completions.md)
