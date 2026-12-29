---
type: Rust Function
title: path_with_solidspec_on_it
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: tests/okf_extension.rs#L34-L39
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a0c8b9e444a9a1767eb6d2055fd99380ee114da0048a396866f91aecb4412955
x-okf-rs-body-hash: sha256:10f84d94de2d64f1ce3cf642d540e868ebb60eb680fc5dc409994d386df7ab29
x-okf-rs-relationships:
  calls:
  - target: functions/tests/okf_extension/solidspec_bin_dir
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/tests/okf_extension/okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn path_with_solidspec_on_it() -> std::ffi::OsString`

# Calls

- [solidspec_bin_dir](../../../functions/tests/okf_extension/solidspec_bin_dir.md)

# Called by

- [okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path](../../../functions/tests/okf_extension/okf_extension_hook_generates_a_real_bundle_when_solidspec_is_on_path.md)
