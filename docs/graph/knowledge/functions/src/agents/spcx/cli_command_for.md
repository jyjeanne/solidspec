---
type: Rust Function
title: cli_command_for
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L52-L58
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8a061b3891f735f87057c286bece8b71d6b532716b2109bb2277b79485beba44
x-okf-rs-body-hash: sha256:181fa3914e7343ac761f5a06592d51eaa048bf085218c482e068da6ca69cd468
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/spcx/render_new
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/render_finalise
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn cli_command_for(artifact_id: &str) -> &str`

# Called by

- [render_new](../../../../functions/src/agents/spcx/render_new.md)
- [render_finalise](../../../../functions/src/agents/spcx/render_finalise.md)
