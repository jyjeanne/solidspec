---
type: Rust Function
title: resolve_cached
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/templates/resolver.rs#L32-L50
x-okf-rs-fingerprint: sha256:af823bcbd00e72203c279465f9ef5cba8afa99794c3fdc0a097bf80e4268a7d8
x-okf-rs-body-hash: sha256:9a500a3e6db325d5ab10b9503010423cedd060c70865ff54819cc7c7984c78b0
x-okf-rs-relationships:
  calls:
  - target: functions/src/templates/resolver/resolve
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/templates/resolver/load_template
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn resolve_cached( template_name: &str, project_root: &Path, preset_priorities: &[(String, u32)], ) -> ResolvedTemplate`

# Calls

- [resolve](../../../../functions/src/templates/resolver/resolve.md)

# Called by

- [load_template](../../../../functions/src/templates/resolver/load_template.md)
