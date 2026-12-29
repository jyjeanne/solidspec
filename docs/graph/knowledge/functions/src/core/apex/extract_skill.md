---
type: Rust Function
title: extract_skill
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L67-L130
x-okf-rs-fingerprint: sha256:4c0030161ce71374d30b27985a6b3fb4de5d0ac29e85ae3a78e64f92f3fb59b5
x-okf-rs-body-hash: sha256:9f9a78146d694c6fd9e791115657790b94aa6b6ad19668e3d5108d8d2568a851
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/write_script
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_apex_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/extract_skill_creates_all_directories
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/extract_skill_writes_all_step_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/extract_skill_writes_all_template_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/extract_skill_writes_scripts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/extract_skill_is_idempotent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn extract_skill(target_dir: &Path) -> Result<()>`

# Calls

- [write_script](../../../../functions/src/core/apex/write_script.md)

# Called by

- [register_apex_skill](../../../../functions/src/agents/registry/register_apex_skill.md)
- [extract_skill_creates_all_directories](../../../../functions/src/core/apex/extract_skill_creates_all_directories.md)
- [extract_skill_writes_all_step_files](../../../../functions/src/core/apex/extract_skill_writes_all_step_files.md)
- [extract_skill_writes_all_template_files](../../../../functions/src/core/apex/extract_skill_writes_all_template_files.md)
- [extract_skill_writes_scripts](../../../../functions/src/core/apex/extract_skill_writes_scripts.md)
- [extract_skill_is_idempotent](../../../../functions/src/core/apex/extract_skill_is_idempotent.md)
