---
type: Rust Function
title: generate_completions
generated:
  by: okf-rs/0.9.0
  at: "2026-06-02T19:57:24Z"
x-okf-rs-source: src/cli/completions.rs#L9-L14
x-okf-rs-fingerprint: sha256:6fc43bf447af53d89b4be0fcf929775ae3a33bdf4f83c4140cc94b152b3119fe
x-okf-rs-body-hash: sha256:a984d032bb89161656d9903cd512b720eca61586ea00744f15616ccfa113fad7
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/completions/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/completions/bash_completions_contain_subcommands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/completions/powershell_completions_generated
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/completions/fish_completions_generated
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/completions/zsh_completions_generated
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn generate_completions(shell: Shell) -> Result<String>`

# Called by

- [run](../../../../functions/src/cli/completions/run.md)
- [bash_completions_contain_subcommands](../../../../functions/src/cli/completions/bash_completions_contain_subcommands.md)
- [powershell_completions_generated](../../../../functions/src/cli/completions/powershell_completions_generated.md)
- [fish_completions_generated](../../../../functions/src/cli/completions/fish_completions_generated.md)
- [zsh_completions_generated](../../../../functions/src/cli/completions/zsh_completions_generated.md)
