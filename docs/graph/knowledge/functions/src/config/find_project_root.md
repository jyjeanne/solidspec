---
type: Rust Function
title: find_project_root
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/config/mod.rs#L383-L393
x-okf-rs-fingerprint: sha256:dc07b09f7bdb113dc2eb97b5fc6647ed09e4446e9bad7ff86918587afdbc733c
x-okf-rs-body-hash: sha256:a3f240248596e027198418e01dff40d059585422de145f12a56e824ea9d77b3b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/analyze/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/apex/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/change/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/checklist/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/clarify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/evidence/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/extension/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/implement/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/plan/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/plan/generate
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/preset/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/review/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/schemas/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/security_review/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ship/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run_for_existing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tasks/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tdd_refactor/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tdd_tests/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tests_cmd/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/upgrade/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/project_default_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/find_project_root_finds_solidspec_toml
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/find_project_root_returns_none_at_root
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn find_project_root(start: &Path) -> Option<PathBuf>`

# Called by

- [run](../../../functions/src/cli/analyze/run.md)
- [run](../../../functions/src/cli/apex/run.md)
- [run](../../../functions/src/cli/change/run.md)
- [run](../../../functions/src/cli/checklist/run.md)
- [run](../../../functions/src/cli/clarify/run.md)
- [run](../../../functions/src/cli/evidence/run.md)
- [run](../../../functions/src/cli/extension/run.md)
- [run](../../../functions/src/cli/implement/run.md)
- [run](../../../functions/src/cli/intent/run.md)
- [run](../../../functions/src/cli/pipeline/run.md)
- [run](../../../functions/src/cli/plan/run.md)
- [generate](../../../functions/src/cli/plan/generate.md)
- [run](../../../functions/src/cli/preset/run.md)
- [run](../../../functions/src/cli/review/run.md)
- [run](../../../functions/src/cli/schemas/run.md)
- [run](../../../functions/src/cli/security_review/run.md)
- [run](../../../functions/src/cli/ship/run.md)
- [run](../../../functions/src/cli/specify/run.md)
- [run_for_existing](../../../functions/src/cli/specify/run_for_existing.md)
- [run](../../../functions/src/cli/status/run.md)
- [run](../../../functions/src/cli/tasks/run.md)
- [run](../../../functions/src/cli/tdd_refactor/run.md)
- [run](../../../functions/src/cli/tdd_tests/run.md)
- [run](../../../functions/src/cli/tests_cmd/run.md)
- [run](../../../functions/src/cli/upgrade/run.md)
- [project_default_schema](../../../functions/src/config/project_default_schema.md)
- [find_project_root_finds_solidspec_toml](../../../functions/src/config/find_project_root_finds_solidspec_toml.md)
- [find_project_root_returns_none_at_root](../../../functions/src/config/find_project_root_returns_none_at_root.md)
