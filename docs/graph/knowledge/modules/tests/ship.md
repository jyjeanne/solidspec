---
type: Rust Module
title: ship
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: tests/ship.rs#L1-L291
x-okf-rs-fingerprint: sha256:6b05ff125b2cf7dfa661244f78a85c0139198632c0be32c387386affabd6a0ac
x-okf-rs-body-hash: sha256:ba4cb49b5cb2de79d563e2e6a967af48148ab01d0d1772f66f9a9bed464114e2
x-okf-rs-relationships:
  imports:
  - target: external/predicates-prelude
    resolved_by: tree-sitter
    confidence: exact
  - target: external/common-first-feature-dir-init-project-solidspec
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [create_feature](../../functions/tests/ship/create_feature.md)
- [ship_dry_run_shows_all_lanes](../../functions/tests/ship/ship_dry_run_shows_all_lanes.md)
- [ship_no_agent_creates_report_with_real_scores](../../functions/tests/ship/ship_no_agent_creates_report_with_real_scores.md)
- [ship_lane_filter_runs_subset](../../functions/tests/ship/ship_lane_filter_runs_subset.md)
- [ship_fail_on_hold_exits_nonzero](../../functions/tests/ship/ship_fail_on_hold_exits_nonzero.md)
- [ship_report_written_to_feature_dir](../../functions/tests/ship/ship_report_written_to_feature_dir.md)
- [ship_unknown_lane_errors](../../functions/tests/ship/ship_unknown_lane_errors.md)
- [ship_fails_without_spec_md](../../functions/tests/ship/ship_fails_without_spec_md.md)
- [ship_decision_ship_when_all_lanes_pass](../../functions/tests/ship/ship_decision_ship_when_all_lanes_pass.md)
- [status_shows_ship_artifact_after_review](../../functions/tests/ship/status_shows_ship_artifact_after_review.md)
- [ship_holds_when_the_agent_reply_is_not_a_review](../../functions/tests/ship/ship_holds_when_the_agent_reply_is_not_a_review.md)

# Imports

- `predicates::prelude::*`
- `common::{first_feature_dir, init_project, solidspec}`

# Member of

- [solidspec](../../packages/solidspec.md)
