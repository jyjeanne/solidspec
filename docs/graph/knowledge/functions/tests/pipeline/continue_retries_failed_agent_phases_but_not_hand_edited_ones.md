---
type: Rust Function
title: continue_retries_failed_agent_phases_but_not_hand_edited_ones
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: tests/pipeline.rs#L728-L782
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:41c57901501a8bb158ab71da022e4ef0ba3379520c0d77b839847383fbfe376c
x-okf-rs-body-hash: sha256:c0c331b32dc74890b036aded8e091a5897d8edd69e8596d60c84754e4557d40f
x-okf-rs-relationships:
  calls:
  - target: functions/tests/common/project_with_fake_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/common/first_feature_dir
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn continue_retries_failed_agent_phases_but_not_hand_edited_ones()`

# Calls

- [project_with_fake_agent](../../../functions/tests/common/project_with_fake_agent.md)
- [first_feature_dir](../../../functions/tests/common/first_feature_dir.md)
