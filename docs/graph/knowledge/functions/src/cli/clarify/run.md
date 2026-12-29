---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/cli/clarify.rs#L6-L63
x-okf-rs-fingerprint: sha256:26f3d32528dae6443907c1324339af5201b1016f0da6849af08c17c9947fc840
x-okf-rs-body-hash: sha256:c62834b295c2f6280ec32a7d95757c7563e714e0586022ce5e2d38fdbc0ed2ec
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/spec_parser/parse_spec
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [parse_spec](../../../../functions/src/core/spec_parser/parse_spec.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
