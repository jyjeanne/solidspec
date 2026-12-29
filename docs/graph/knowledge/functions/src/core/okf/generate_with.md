---
type: Rust Function
title: generate_with
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L64-L124
x-okf-rs-fingerprint: sha256:be0f5e50bb08463bb5381e88f9945903a892718a4b6310b1e97c15f217b43168
x-okf-rs-body-hash: sha256:325f444ccb387faa47b3e4c345a8a74250b7ea3acfe3e23f72899188c58ca9bd
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/okf/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn generate_with( project_root: &Path, output_dir: &Path, prune: bool, ) -> Result<GenerateReport>`

# Called by

- [generate](../../../../functions/src/cli/okf/generate.md)
- [generate](../../../../functions/src/core/okf/generate.md)
- [deleted_symbols_kept_without_git_history_are_reported_and_prunable](../../../../functions/src/core/okf/deleted_symbols_kept_without_git_history_are_reported_and_prunable.md)
