---
type: Rust Function
title: node
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L202-L210
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b47bf95086122aa168f96799cd0b8d9169dd001005d77b0ac108b0245d8fbf86
x-okf-rs-body-hash: sha256:45529f351f0019c05e69fb18a040fdcaec3f37d7fce4715f369c39e3d9ce4141
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/pipeline/points_at_ship_directly_instead_of_continue
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/points_at_continue_for_a_regular_phase
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn node(id: &str) -> ArtifactNode`

# Called by

- [points_at_ship_directly_instead_of_continue](../../../../functions/src/core/pipeline/points_at_ship_directly_instead_of_continue.md)
- [points_at_continue_for_a_regular_phase](../../../../functions/src/core/pipeline/points_at_continue_for_a_regular_phase.md)
