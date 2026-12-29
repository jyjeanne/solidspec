---
type: Rust Method
title: display
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/ux.rs#L35-L52
x-okf-rs-fingerprint: sha256:fdec3f40916291b4a7e1f01b684cd94e5f627f0c6abd1e54120e260c6c8eb1e6
x-okf-rs-body-hash: sha256:146c7dfaef42c01288247b75e39e6acc19a21631b070b9b90d8bbf2f485e2497
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/registry/kimi_creates_directory_based_skills
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/opencode_creates_directory_based_skills
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/apex/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/change/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/clarify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/write_okf_mcp_config
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/security_review/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run_for_existing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/write_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tdd_refactor/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tdd_tests/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/step_transitions
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/step_detail_text
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/StepTracker/print_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/copy_dir_safe
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/presets/manager/copy_dir_recursive
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/get_current_branch_resolves_env_var_prefix_to_dir_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/get_feature_paths_emits_eval_safe_single_line_vars
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/init_registers_tdd_tests_command_for_claude
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/tdd/init_registers_tdd_refactor_command_for_claude
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn display(&self) -> String`

# Called by

- [kimi_creates_directory_based_skills](../../../../../functions/src/agents/registry/kimi_creates_directory_based_skills.md)
- [opencode_creates_directory_based_skills](../../../../../functions/src/agents/registry/opencode_creates_directory_based_skills.md)
- [run](../../../../../functions/src/cli/apex/run.md)
- [run](../../../../../functions/src/cli/change/run.md)
- [run](../../../../../functions/src/cli/checklist/run.md)
- [run](../../../../../functions/src/cli/clarify/run.md)
- [write_okf_mcp_config](../../../../../functions/src/cli/init/write_okf_mcp_config.md)
- [run](../../../../../functions/src/cli/intent/run.md)
- [run](../../../../../functions/src/cli/security_review/run.md)
- [run_for_existing](../../../../../functions/src/cli/specify/run_for_existing.md)
- [write_spec](../../../../../functions/src/cli/specify/write_spec.md)
- [run](../../../../../functions/src/cli/status/run.md)
- [run](../../../../../functions/src/cli/tdd_refactor/run.md)
- [run](../../../../../functions/src/cli/tdd_tests/run.md)
- [run](../../../../../functions/src/cli/tests_cmd/run.md)
- [step_transitions](../../../../../functions/src/cli/ux/step_transitions.md)
- [step_detail_text](../../../../../functions/src/cli/ux/step_detail_text.md)
- [print_all](../../../../../functions/src/cli/ux/StepTracker/print_all.md)
- [build_solidspec_context](../../../../../functions/src/core/apex/build_solidspec_context.md)
- [fire_hooks](../../../../../functions/src/extensions/hooks/fire_hooks.md)
- [copy_dir_safe](../../../../../functions/src/extensions/manager/copy_dir_safe.md)
- [copy_dir_recursive](../../../../../functions/src/presets/manager/copy_dir_recursive.md)
- [get_current_branch_resolves_env_var_prefix_to_dir_name](../../../../../functions/src/templates/get_current_branch_resolves_env_var_prefix_to_dir_name.md)
- [get_feature_paths_emits_eval_safe_single_line_vars](../../../../../functions/src/templates/get_feature_paths_emits_eval_safe_single_line_vars.md)
- [init_registers_tdd_tests_command_for_claude](../../../../../functions/tests/tdd/init_registers_tdd_tests_command_for_claude.md)
- [init_registers_tdd_refactor_command_for_claude](../../../../../functions/tests/tdd/init_registers_tdd_refactor_command_for_claude.md)
