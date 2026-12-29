---
type: Rust Function
title: resolve_npm_shim
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/agents/invoker.rs#L263-L311
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9fbcf297db7514bdc68797691189ab198d7a22ea425dce0a918c19d4b13ff9a5
x-okf-rs-body-hash: sha256:8a886c7bbc6b8dcd5b4706a90251667bab38e5d18c67e4dd786cc6c8a6fc8496
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/find_binary
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/invoker/agent_command
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/npm_shim_to_an_exe_resolves_to_that_exe
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/npm_shim_to_a_node_script_keeps_the_node_flags
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/invoker/other_binaries_and_batch_files_are_not_treated_as_npm_shims
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn resolve_npm_shim(path: &Path) -> Option<(PathBuf, Vec<OsString>)>`

# Calls

- [find_binary](../../../../functions/src/agents/registry/find_binary.md)

# Called by

- [agent_command](../../../../functions/src/agents/invoker/agent_command.md)
- [npm_shim_to_an_exe_resolves_to_that_exe](../../../../functions/src/agents/invoker/npm_shim_to_an_exe_resolves_to_that_exe.md)
- [npm_shim_to_a_node_script_keeps_the_node_flags](../../../../functions/src/agents/invoker/npm_shim_to_a_node_script_keeps_the_node_flags.md)
- [other_binaries_and_batch_files_are_not_treated_as_npm_shims](../../../../functions/src/agents/invoker/other_binaries_and_batch_files_are_not_treated_as_npm_shims.md)
