---
type: Rust Function
title: render
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L77-L99
x-okf-rs-fingerprint: sha256:4ab72b36cb8ddf864c02c97b0e329e30f6f8accdf7d34608bce4655f193bcc70
x-okf-rs-body-hash: sha256:96231dc91b71cdac17aee4d960b9bfc39d94db15a0a9f933138e1f2a24eb8eae
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/generate_constitution
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/generate_agent_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/write_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render_with_all_variables
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render_empty_arguments_handled
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render_preserves_special_characters_in_markdown
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/render_missing_variable_returns_error
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render(template_str: &str, vars: &HashMap<String, String>) -> Result<String>`

# Called by

- [run](../../../functions/src/cli/checklist/run.md)
- [generate_constitution](../../../functions/src/cli/init/generate_constitution.md)
- [generate_agent_file](../../../functions/src/cli/init/generate_agent_file.md)
- [run](../../../functions/src/cli/intent/run.md)
- [generate](../../../functions/src/cli/plan/generate.md)
- [write_spec](../../../functions/src/cli/specify/write_spec.md)
- [render_with_all_variables](../../../functions/src/templates/render_with_all_variables.md)
- [render_empty_arguments_handled](../../../functions/src/templates/render_empty_arguments_handled.md)
- [render_preserves_special_characters_in_markdown](../../../functions/src/templates/render_preserves_special_characters_in_markdown.md)
- [render_missing_variable_returns_error](../../../functions/src/templates/render_missing_variable_returns_error.md)
