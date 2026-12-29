---
type: Rust Module
title: init
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/init.rs#L1-L309
x-okf-rs-fingerprint: sha256:b1b343d3d7c24e45599fe5641a0686b2a703418d28e67ff76305996efa947c71
x-okf-rs-body-hash: sha256:fbd1972b4ddb340adae051f12721461f9d5e84a2754a72ac003ed3daa3e188ab
x-okf-rs-relationships:
  imports:
  - target: external/std-collections-hashmap
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-path-path-pathbuf
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-agents-registry
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config-initoptions-projectinternalconfig-rootconfig
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-git
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-okf-default-bundle-dir-as-okf-bundle-dir
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-schema
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-extensions
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-templates
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/init/run.md)
- [has_existing_codebase](../../../functions/src/cli/init/has_existing_codebase.md)
- [generate_knowledge_graph_and_mcp_config](../../../functions/src/cli/init/generate_knowledge_graph_and_mcp_config.md)
- [write_okf_mcp_config](../../../functions/src/cli/init/write_okf_mcp_config.md)
- [resolve_project_dir](../../../functions/src/cli/init/resolve_project_dir.md)
- [create_directory_structure](../../../functions/src/cli/init/create_directory_structure.md)
- [generate_constitution](../../../functions/src/cli/init/generate_constitution.md)
- [generate_agent_file](../../../functions/src/cli/init/generate_agent_file.md)

# Imports

- `std::collections::HashMap`
- `std::path::{Path, PathBuf}`
- `anyhow::{Context, Result}`
- `crate::agents::registry`
- `crate::config::{InitOptions, ProjectInternalConfig, RootConfig}`
- `crate::core::git`
- `crate::core::okf::DEFAULT_BUNDLE_DIR as OKF_BUNDLE_DIR`
- `crate::core::schema`
- `crate::extensions`
- `crate::templates`

# Member of

- [solidspec](../../../packages/solidspec.md)
