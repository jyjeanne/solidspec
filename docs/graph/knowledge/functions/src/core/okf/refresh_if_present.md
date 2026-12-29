---
type: Rust Function
title: refresh_if_present
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T18:52:45Z"
x-okf-rs-source: src/core/okf.rs#L150-L156
x-okf-rs-fingerprint: sha256:53af14c51b0dc88a3f6d3eb62d1227501c40897535fbedfca14215c5307df02b
x-okf-rs-body-hash: sha256:a498940763b10b7b312559dd10ad59c47cf10b30fef79f86928584917da79072
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/pipeline/refresh_knowledge_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/okf/refresh_if_present_is_none_without_a_bundle
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn refresh_if_present(project_root: &Path) -> Option<Result<GenerateReport>>`

# Called by

- [refresh_knowledge_graph](../../../../functions/src/cli/pipeline/refresh_knowledge_graph.md)
- [refresh_if_present_regenerates_an_existing_bundle_in_place](../../../../functions/src/core/okf/refresh_if_present_regenerates_an_existing_bundle_in_place.md)
- [refresh_if_present_is_none_without_a_bundle](../../../../functions/src/core/okf/refresh_if_present_is_none_without_a_bundle.md)
