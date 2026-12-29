---
type: Rust Function
title: scaffold_refactor_report
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/tdd.rs#L157-L242
x-okf-rs-fingerprint: sha256:0c2edf79192553aaa1e378ef0598d57ea0f4c93105f0f9853cbb8037e3a5501c
x-okf-rs-body-hash: sha256:da6bb0b0e715ac7f59ad284d1690c771fd51c0b262e7063b3fa72d74ae508508
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/tdd/count_pending_tasks
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/tdd_refactor/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/scaffold_refactor_report_warns_with_pending_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/scaffold_refactor_report_no_warning_when_all_done
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/scaffold_refactor_report_has_candidates_checklist
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/refactor_is_finished_only_once_the_scaffold_is_filled_in
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn scaffold_refactor_report(feature_dir: &Path, feature_id: &str) -> Result<String>`

# Calls

- [count_pending_tasks](../../../../functions/src/core/tdd/count_pending_tasks.md)

# Called by

- [run](../../../../functions/src/cli/tdd_refactor/run.md)
- [scaffold_refactor_report_warns_with_pending_tasks](../../../../functions/src/core/tdd/scaffold_refactor_report_warns_with_pending_tasks.md)
- [scaffold_refactor_report_no_warning_when_all_done](../../../../functions/src/core/tdd/scaffold_refactor_report_no_warning_when_all_done.md)
- [scaffold_refactor_report_has_candidates_checklist](../../../../functions/src/core/tdd/scaffold_refactor_report_has_candidates_checklist.md)
- [refactor_is_finished_only_once_the_scaffold_is_filled_in](../../../../functions/src/core/tdd/refactor_is_finished_only_once_the_scaffold_is_filled_in.md)
