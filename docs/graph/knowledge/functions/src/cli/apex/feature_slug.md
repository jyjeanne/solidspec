---
type: Rust Function
title: feature_slug
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/cli/apex.rs#L84-L92
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:0b8dcf1ef9447f08e3b05f085f54a548c4362b687213490eb99993266b239f84
x-okf-rs-body-hash: sha256:9abc17e4086fcd4edb1c8dadab0f8279b00d7f9049e08d7562bcaa0a7a1e4fb1
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/apex/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/apex/feature_slug_strips_numeric_prefix
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/apex/feature_slug_leaves_non_numeric_prefix_intact
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/apex/feature_slug_leaves_plain_name_intact
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn feature_slug(feature_dir_name: &str) -> &str`

# Called by

- [run](../../../../functions/src/cli/apex/run.md)
- [feature_slug_strips_numeric_prefix](../../../../functions/src/cli/apex/feature_slug_strips_numeric_prefix.md)
- [feature_slug_leaves_non_numeric_prefix_intact](../../../../functions/src/cli/apex/feature_slug_leaves_non_numeric_prefix_intact.md)
- [feature_slug_leaves_plain_name_intact](../../../../functions/src/cli/apex/feature_slug_leaves_plain_name_intact.md)
