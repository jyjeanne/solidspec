---
type: Rust Function
title: project_with_fake_agent
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: tests/common/mod.rs#L44-L88
x-okf-rs-fingerprint: sha256:d627013c9663bde4a34ee6aede8392e49361b2832084f7ddfce6073bd2a804d4
x-okf-rs-body-hash: sha256:b66e720e328090d58c711bff9ec9abe854f3f7ea705728f014197aba594a26b3
x-okf-rs-relationships:
  called_by:
  - target: functions/tests/pipeline/agent_cli_receives_the_whole_multi_line_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/pipeline/failed_agent_is_logged_as_failed_and_exits_non_zero
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/pipeline/continue_retries_failed_agent_phases_but_not_hand_edited_ones
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/ship/ship_holds_when_the_agent_reply_is_not_a_review
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn project_with_fake_agent(source: &str) -> (TempDir, std::ffi::OsString)`

# Called by

- [agent_cli_receives_the_whole_multi_line_prompt](../../../functions/tests/pipeline/agent_cli_receives_the_whole_multi_line_prompt.md)
- [failed_agent_is_logged_as_failed_and_exits_non_zero](../../../functions/tests/pipeline/failed_agent_is_logged_as_failed_and_exits_non_zero.md)
- [continue_retries_failed_agent_phases_but_not_hand_edited_ones](../../../functions/tests/pipeline/continue_retries_failed_agent_phases_but_not_hand_edited_ones.md)
- [ship_holds_when_the_agent_reply_is_not_a_review](../../../functions/tests/ship/ship_holds_when_the_agent_reply_is_not_a_review.md)
