---
type: Rust Function
title: resolve
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/templates/resolver.rs#L54-L114
x-okf-rs-fingerprint: sha256:24eadd5dc6cf11f2f87e3ad5542770eb1ff071a65f9e74376219615154d1554e
x-okf-rs-body-hash: sha256:c7974c4a9aa78b0ee02658cd9449d057d20eb11cb22c0dde674d73994285d73f
x-okf-rs-relationships:
  called_by:
  - target: functions/src/templates/resolver/resolve_cached
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/override_present_wins
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/preset_wins_when_no_override
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/extension_wins_when_no_override_or_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/embedded_default_when_nothing_else
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/override_beats_preset
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/lower_priority_number_preset_wins
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/templates/resolver/empty_override_file_still_wins
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn resolve( template_name: &str, project_root: &Path, preset_priorities: &[(String, u32)], // (preset_id, priority) sorted by priority ) -> ResolvedTemplate`

# Called by

- [resolve_cached](../../../../functions/src/templates/resolver/resolve_cached.md)
- [override_present_wins](../../../../functions/src/templates/resolver/override_present_wins.md)
- [preset_wins_when_no_override](../../../../functions/src/templates/resolver/preset_wins_when_no_override.md)
- [extension_wins_when_no_override_or_preset](../../../../functions/src/templates/resolver/extension_wins_when_no_override_or_preset.md)
- [embedded_default_when_nothing_else](../../../../functions/src/templates/resolver/embedded_default_when_nothing_else.md)
- [override_beats_preset](../../../../functions/src/templates/resolver/override_beats_preset.md)
- [lower_priority_number_preset_wins](../../../../functions/src/templates/resolver/lower_priority_number_preset_wins.md)
- [empty_override_file_still_wins](../../../../functions/src/templates/resolver/empty_override_file_still_wins.md)
