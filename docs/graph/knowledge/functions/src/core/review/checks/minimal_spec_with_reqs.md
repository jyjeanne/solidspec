---
type: Rust Function
title: minimal_spec_with_reqs
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L577-L584
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6fbb34544d5bdc41012ba3504833b227fcdb9cdca5ab5c68cbec5a8ddc1cddc6
x-okf-rs-body-hash: sha256:619ab4ba71755e196310c890301a25aae8e582344e4be345c43e4a72c47baf04
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/review/checks/intent_alignment_zero_score_when_no_intent_md
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/intent_alignment_high_finding_when_draft_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/intent_alignment_medium_finding_for_untraced_requirement
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/intent_alignment_perfect_score_when_all_requirements_covered
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/parse_error_shows_high_finding_not_not_found_message
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn minimal_spec_with_reqs() -> spec_parser::ParsedSpec`

# Calls

- [parse_spec_content](../../../../../functions/src/core/spec_parser/parse_spec_content.md)

# Called by

- [intent_alignment_zero_score_when_no_intent_md](../../../../../functions/src/core/review/checks/intent_alignment_zero_score_when_no_intent_md.md)
- [intent_alignment_high_finding_when_draft_status](../../../../../functions/src/core/review/checks/intent_alignment_high_finding_when_draft_status.md)
- [intent_alignment_medium_finding_for_untraced_requirement](../../../../../functions/src/core/review/checks/intent_alignment_medium_finding_for_untraced_requirement.md)
- [intent_alignment_perfect_score_when_all_requirements_covered](../../../../../functions/src/core/review/checks/intent_alignment_perfect_score_when_all_requirements_covered.md)
- [parse_error_shows_high_finding_not_not_found_message](../../../../../functions/src/core/review/checks/parse_error_shows_high_finding_not_not_found_message.md)
