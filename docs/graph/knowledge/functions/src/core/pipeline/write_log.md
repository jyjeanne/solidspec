---
type: Rust Function
title: write_log
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L396-L409
x-okf-rs-fingerprint: sha256:7f04d74dd544f9cd6f52f3ef61aa48f6b76ae8d2b07261177130da3ecef74806
x-okf-rs-body-hash: sha256:5c10aaf1b4b26172a70f14909d39ccc6e7dc830125fa4e98bbaeda3ef434cc4e
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/format_log_entry
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/write_log_creates_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/write_log_appends_to_existing
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn write_log(feature_dir: &Path, feature_name: &str, results: &[PhaseResult]) -> Result<()>`

# Calls

- [format_log_entry](../../../../functions/src/core/pipeline/format_log_entry.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
- [write_log_creates_file](../../../../functions/src/core/pipeline/write_log_creates_file.md)
- [write_log_appends_to_existing](../../../../functions/src/core/pipeline/write_log_appends_to_existing.md)
