---
type: Rust Function
title: find_last_chk_id
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/checklist.rs#L77-L85
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:294cbac4688d7a3382c7744eb51410cdde6ca2933f3520a2e2bb53a12548f896
x-okf-rs-body-hash: sha256:caeae8506a35a0b0e94b90da83c54f504844ba0525ffc9d5641db915491c9451
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/append_continues_from_last_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/find_last_chk_id_from_content
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/find_last_chk_id_empty
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn find_last_chk_id(content: &str) -> u32`

# Called by

- [run](../../../../functions/src/cli/checklist/run.md)
- [append_continues_from_last_id](../../../../functions/src/cli/checklist/append_continues_from_last_id.md)
- [find_last_chk_id_from_content](../../../../functions/src/cli/checklist/find_last_chk_id_from_content.md)
- [find_last_chk_id_empty](../../../../functions/src/cli/checklist/find_last_chk_id_empty.md)
