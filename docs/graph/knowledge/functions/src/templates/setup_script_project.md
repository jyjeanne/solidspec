---
type: Rust Function
title: setup_script_project
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-29T09:36:45Z"
x-okf-rs-source: src/templates/mod.rs#L289-L299
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9bebff9b93d4fddd817b4904012deec0514b623b23d0a0a9ffa634fccbb45f05
x-okf-rs-body-hash: sha256:76d57986d042a3b2df8937e6671efcf762190ff1e09a96239ec3a65adc623be4
x-okf-rs-relationships:
  calls:
  - target: functions/src/templates/bash_scripts
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/templates/create_new_feature_increments_past_existing_features
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/get_current_branch_resolves_env_var_prefix_to_dir_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/get_feature_paths_emits_eval_safe_single_line_vars
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/check_prerequisites_passes_for_complete_project
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/check_prerequisites_fails_when_constitution_missing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/setup_plan_creates_supporting_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/setup_plan_does_not_overwrite_existing_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/update_agent_context_lists_feature_status
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn setup_script_project(dir: &Path) -> std::path::PathBuf`

# Calls

- [bash_scripts](../../../functions/src/templates/bash_scripts.md)

# Called by

- [create_new_feature_increments_past_existing_features](../../../functions/src/templates/create_new_feature_increments_past_existing_features.md)
- [get_current_branch_resolves_env_var_prefix_to_dir_name](../../../functions/src/templates/get_current_branch_resolves_env_var_prefix_to_dir_name.md)
- [get_feature_paths_emits_eval_safe_single_line_vars](../../../functions/src/templates/get_feature_paths_emits_eval_safe_single_line_vars.md)
- [check_prerequisites_passes_for_complete_project](../../../functions/src/templates/check_prerequisites_passes_for_complete_project.md)
- [check_prerequisites_fails_when_constitution_missing](../../../functions/src/templates/check_prerequisites_fails_when_constitution_missing.md)
- [setup_plan_creates_supporting_files](../../../functions/src/templates/setup_plan_creates_supporting_files.md)
- [setup_plan_does_not_overwrite_existing_files](../../../functions/src/templates/setup_plan_does_not_overwrite_existing_files.md)
- [update_agent_context_lists_feature_status](../../../functions/src/templates/update_agent_context_lists_feature_status.md)
