---
type: Rust Module
title: okf_extension
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/okf_extension.rs#L1-L125
x-okf-rs-fingerprint: sha256:de05e8d5f3e9239d1b4f6af3f694abf0cd77ba8ee2e7d0f7ebf3dcc004536ddd
x-okf-rs-body-hash: sha256:68ca68d8145fe0938f98aa161d5b34b750ba8ac0c841db348d4556dfca8c4051
x-okf-rs-relationships:
  imports:
  - target: external/assert-cmd-command
    resolved_by: tree-sitter
    confidence: exact
  - target: external/predicates-prelude
    resolved_by: tree-sitter
    confidence: exact
  - target: external/tempfile-tempdir
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [okf_extension_source](../../functions/tests/okf_extension/okf_extension_source.md)
- [solidspec_bin_dir](../../functions/tests/okf_extension/solidspec_bin_dir.md)
- [path_with_solidspec_on_it](../../functions/tests/okf_extension/path_with_solidspec_on_it.md)
- [install_okf_extension](../../functions/tests/okf_extension/install_okf_extension.md)
- [okf_extension_installs_and_registers_hook](../../functions/tests/okf_extension/okf_extension_installs_and_registers_hook.md)
- [okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path](../../functions/tests/okf_extension/okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path.md)
- [okf_extension_hook_is_a_harmless_no_op_when_init_already_generated_natively](../../functions/tests/okf_extension/okf_extension_hook_is_a_harmless_no_op_when_init_already_generated_natively.md)

# Imports

- `assert_cmd::Command`
- `predicates::prelude::*`
- `tempfile::TempDir`

# Member of

- [solidspec](../../packages/solidspec.md)
