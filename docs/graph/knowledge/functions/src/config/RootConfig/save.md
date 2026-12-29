---
type: Rust Method
title: save
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L310-L318
x-okf-rs-fingerprint: sha256:790ba2055db932cf103698e4a23fc880f57269fb1c93f2e38e6e6c185976a62e
x-okf-rs-body-hash: sha256:349be05c326565c975fd3cbe809a1fd17c114fa8880d72e0c5f657be70850774
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/save_and_reload
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn save(&self, path: &Path) -> Result<()>`

# Called by

- [run](../../../../functions/src/cli/init/run.md)
- [save_and_reload](../../../../functions/src/config/save_and_reload.md)
