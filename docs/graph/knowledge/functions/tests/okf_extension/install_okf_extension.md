---
type: Rust Function
title: install_okf_extension
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/okf_extension.rs#L41-L60
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6adfa091e273315137d04b2f362bd9f3c78245d62d769bc8e5dfc868b3afc428
x-okf-rs-body-hash: sha256:2f17ebc2ece1a04851b82116b1b96b56df5478eda7cbb4bcfbae129bcfcb3dd1
x-okf-rs-relationships:
  calls:
  - target: functions/tests/okf_extension/okf_extension_source
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/tests/okf_extension/okf_extension_installs_and_registers_hook
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/okf_extension/okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/tests/okf_extension/okf_extension_hook_is_a_harmless_no_op_when_init_already_generated_natively
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn install_okf_extension(dir: &std::path::Path)`

# Calls

- [okf_extension_source](../../../functions/tests/okf_extension/okf_extension_source.md)

# Called by

- [okf_extension_installs_and_registers_hook](../../../functions/tests/okf_extension/okf_extension_installs_and_registers_hook.md)
- [okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path](../../../functions/tests/okf_extension/okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path.md)
- [okf_extension_hook_is_a_harmless_no_op_when_init_already_generated_natively](../../../functions/tests/okf_extension/okf_extension_hook_is_a_harmless_no_op_when_init_already_generated_natively.md)
