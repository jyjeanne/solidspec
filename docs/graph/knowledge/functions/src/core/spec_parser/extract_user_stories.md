---
type: Rust Function
title: extract_user_stories
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/spec_parser.rs#L80-L107
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:85ee77bcb7856deaaa1af37578fc8572a4e21bd1a79739f1c3556ef6ba80fc4f
x-okf-rs-body-hash: sha256:f6d365f09e638fec0b811f5efdf3d42ef925dc4828c84e695cb7798b93133f31
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_user_stories(content: &str) -> Vec<UserStory>`

# Called by

- [parse_spec_content](../../../../functions/src/core/spec_parser/parse_spec_content.md)
