---
type: Rust Function
title: init
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T18:49:51Z"
x-okf-rs-source: src/cli/security_review.rs#L74-L77
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e7f166292f43b203fcf091aa1c54bed881d68507c31e05334ace07450844b422
x-okf-rs-body-hash: sha256:3490e5fde8bbfa4113393a91645efc575d012d59f101d1953edba04bda9b8574
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/security_review/fails_when_feature_dir_missing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/security_review/writes_report_when_plan_exists
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/security_review/dry_run_does_not_write_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/main
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn init(dir: &std::path::Path)`

# Called by

- [fails_when_feature_dir_missing](../../../../functions/src/cli/security_review/fails_when_feature_dir_missing.md)
- [writes_report_when_plan_exists](../../../../functions/src/cli/security_review/writes_report_when_plan_exists.md)
- [dry_run_does_not_write_file](../../../../functions/src/cli/security_review/dry_run_does_not_write_file.md)
- [main](../../../../functions/src/main.md)
