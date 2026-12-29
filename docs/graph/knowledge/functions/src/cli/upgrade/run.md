---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/cli/upgrade.rs#L7-L78
x-okf-rs-fingerprint: sha256:61a583d1fc1ca0c8f179c00d6a166e4ea263edbb810abe0ace98c99bd65fb537
x-okf-rs-body-hash: sha256:010e472be5e3e371cf63b66e353c99263f713527890b72d95865a008f44076e0
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/copy_embedded_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/agents/registry/register_all
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(force: bool) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [all](../../../../functions/src/templates/all.md)
- [copy_embedded_scripts](../../../../functions/src/templates/copy_embedded_scripts.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [new](../../../../functions/src/config/RootConfig/new.md)
- [register_all](../../../../functions/src/agents/registry/register_all.md)
