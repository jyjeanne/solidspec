---
type: Rust Function
title: find_feature_dir_by_prefix
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/core/feature.rs#L145-L202
x-okf-rs-fingerprint: sha256:c822f7f57cd657862d85bd090bc452cea187decfc05f9f6efa7f1038065fb114
x-okf-rs-body-hash: sha256:09c7010270fe95ccccd133ead6190aa1b197fc3790feeb563ab25cb73d6f4167
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/find_feature_dir_single_match
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/find_feature_dir_multiple_picks_latest
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/find_feature_dir_no_match
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn find_feature_dir_by_prefix(specs_dir: &Path, prefix: &str) -> Result<String>`

# Called by

- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [find_feature_dir_single_match](../../../../functions/src/core/feature/find_feature_dir_single_match.md)
- [find_feature_dir_multiple_picks_latest](../../../../functions/src/core/feature/find_feature_dir_multiple_picks_latest.md)
- [find_feature_dir_no_match](../../../../functions/src/core/feature/find_feature_dir_no_match.md)
