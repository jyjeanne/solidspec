---
type: Rust Function
title: parse_findings_from_output
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L394-L453
x-okf-rs-fingerprint: sha256:92420d0ce2c26a72d7df6b3dd5adc56927533a5282f4724abd3e82558cb5003c
x-okf-rs-body-hash: sha256:c634c07537a2cc55aaafcc62f8117bc1105696bd8df6a8b6f7dbc466ab4eefaf
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/parse_severity
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/run_lane_with_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/markdown_around_labels_does_not_hide_a_finding
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/parse_findings_extracts_two_findings
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/parse_findings_problem_without_fix_still_captured
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/a_finding_without_a_description_is_kept_but_the_prompt_line_is_not
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/parse_findings_empty_output_returns_empty
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/parse_findings_unknown_severity_skips_block
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn parse_findings_from_output( output: &str, lane_id: &'static str, ) -> Vec<FanOutFinding>`

# Calls

- [parse_severity](../../../../functions/src/core/fan_out/parse_severity.md)

# Called by

- [run_lane_with_agent](../../../../functions/src/core/fan_out/run_lane_with_agent.md)
- [markdown_around_labels_does_not_hide_a_finding](../../../../functions/src/core/fan_out/markdown_around_labels_does_not_hide_a_finding.md)
- [parse_findings_extracts_two_findings](../../../../functions/src/core/fan_out/parse_findings_extracts_two_findings.md)
- [parse_findings_problem_without_fix_still_captured](../../../../functions/src/core/fan_out/parse_findings_problem_without_fix_still_captured.md)
- [a_finding_without_a_description_is_kept_but_the_prompt_line_is_not](../../../../functions/src/core/fan_out/a_finding_without_a_description_is_kept_but_the_prompt_line_is_not.md)
- [parse_findings_empty_output_returns_empty](../../../../functions/src/core/fan_out/parse_findings_empty_output_returns_empty.md)
- [parse_findings_unknown_severity_skips_block](../../../../functions/src/core/fan_out/parse_findings_unknown_severity_skips_block.md)
