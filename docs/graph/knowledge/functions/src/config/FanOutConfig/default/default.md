---
type: Rust Method
title: default
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L262-L275
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:bb5e8bba5568e8d0ab46aeec08584c25eb1d32292805d683f92198eeb88f40f4
x-okf-rs-body-hash: sha256:7b170b145e34a40bc967ae969bab3c0464450561c42e675b6cea93957b543fad
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/default_code_threshold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/default_security_threshold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/default_tests_threshold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/default_perf_threshold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/default_fanout_timeout
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes_creates_four_lanes
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes_uses_default_agent_when_no_override
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes_uses_per_lane_agent_override
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes_uses_config_thresholds
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes_prompts_contain_feature_name
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes_prompts_contain_score_instruction
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn default() -> Self`

# Calls

- [default_code_threshold](../../../../../functions/src/config/default_code_threshold.md)
- [default_security_threshold](../../../../../functions/src/config/default_security_threshold.md)
- [default_tests_threshold](../../../../../functions/src/config/default_tests_threshold.md)
- [default_perf_threshold](../../../../../functions/src/config/default_perf_threshold.md)
- [default_fanout_timeout](../../../../../functions/src/config/default_fanout_timeout.md)

# Called by

- [new](../../../../../functions/src/config/RootConfig/new.md)
- [build_lanes_creates_four_lanes](../../../../../functions/src/core/fan_out/build_lanes_creates_four_lanes.md)
- [build_lanes_uses_default_agent_when_no_override](../../../../../functions/src/core/fan_out/build_lanes_uses_default_agent_when_no_override.md)
- [build_lanes_uses_per_lane_agent_override](../../../../../functions/src/core/fan_out/build_lanes_uses_per_lane_agent_override.md)
- [build_lanes_uses_config_thresholds](../../../../../functions/src/core/fan_out/build_lanes_uses_config_thresholds.md)
- [build_lanes_prompts_contain_feature_name](../../../../../functions/src/core/fan_out/build_lanes_prompts_contain_feature_name.md)
- [build_lanes_prompts_contain_score_instruction](../../../../../functions/src/core/fan_out/build_lanes_prompts_contain_score_instruction.md)
