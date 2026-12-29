---
type: Rust Function
title: parse_spec
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/spec_parser.rs#L55-L63
x-okf-rs-fingerprint: sha256:f3b96ae9e6b95228f96c90bc71a941c29f6b9beb04210f23602dd577f8e61dd7
x-okf-rs-body-hash: sha256:4c9a82393efe570ad7fd1ea8b8c826d1454c82f0349fbfbca0822f516ab6b7a1
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/clarify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tasks/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn parse_spec(path: &Path) -> Result<ParsedSpec>`

# Calls

- [parse_spec_content](../../../../functions/src/core/spec_parser/parse_spec_content.md)

# Called by

- [run](../../../../functions/src/cli/clarify/run.md)
- [generate](../../../../functions/src/cli/plan/generate.md)
- [run](../../../../functions/src/cli/tasks/run.md)
- [run](../../../../functions/src/cli/tests_cmd/run.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
- [preflight_review](../../../../functions/src/core/review/preflight_review.md)
