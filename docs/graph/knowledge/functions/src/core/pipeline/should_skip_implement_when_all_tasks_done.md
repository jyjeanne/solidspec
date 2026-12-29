---
type: Rust Function
title: should_skip_implement_when_all_tasks_done
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L612-L621
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a036e1f0bb686f25407478b267a345cf913b5ff6ad993a6c622a3fca954b4907
x-okf-rs-body-hash: sha256:dbc63fbbb3f4df7bc78d9cd25be829b301906f2f67349e8ba50915c79125b530
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn should_skip_implement_when_all_tasks_done()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
