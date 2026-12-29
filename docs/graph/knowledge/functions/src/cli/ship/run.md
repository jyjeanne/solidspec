---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-06-09T16:08:12Z"
x-okf-rs-source: src/cli/ship.rs#L10-L144
x-okf-rs-fingerprint: sha256:a4d272c06a2218ea4aa5d872c39bbf4b818549ea772c70c5889dda15d60d274c
x-okf-rs-body-hash: sha256:8204e640749b76422349615168b3b2d77356e991bba872269d59b00ac3d92f9b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/RootConfig/load
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/config/RootConfig/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/run_fan_out
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/aggregate_results
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/report/format_ship_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run( feature_id: Option<&str>, lane_filter: Vec<String>, fail_on_hold: bool, code_agent: Option<String>, tests_agent: Option<String>, security_agent: Option<String>, perf_agent: Option<String>, no_agent: bool, dry_run: bool, timeout: u64, ignore_timeout: bool, ) -> Result<()>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [load](../../../../functions/src/config/RootConfig/load.md)
- [new](../../../../functions/src/config/RootConfig/new.md)
- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
- [run_fan_out](../../../../functions/src/core/fan_out/run_fan_out.md)
- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [format_ship_report](../../../../functions/src/core/fan_out/report/format_ship_report.md)
