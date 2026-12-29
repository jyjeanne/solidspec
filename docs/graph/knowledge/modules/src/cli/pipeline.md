---
type: Rust Module
title: pipeline
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L1-L690
x-okf-rs-fingerprint: sha256:c183eba49cec542b2efb7164bc7ab992ea29cc250b301c6689e0472efd983c31
x-okf-rs-body-hash: sha256:366dcd5df38c232a15b5e0ae14cd52af75149181de6f09f776524066ed05643e
x-okf-rs-relationships:
  imports:
  - target: external/std-io-write
    resolved_by: tree-sitter
    confidence: exact
  - target: external/std-time-instant
    resolved_by: tree-sitter
    confidence: exact
  - target: external/anyhow-context-result
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-agents-invoker-self-invokeresult
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-config
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-feature-pipeline
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [run](../../../functions/src/cli/pipeline/run.md)
- [AgentFailed](../../../classes/src/cli/pipeline/AgentFailed.md)
- [should_retry_agent](../../../functions/src/cli/pipeline/should_retry_agent.md)
- [retry_agent_phase](../../../functions/src/cli/pipeline/retry_agent_phase.md)
- [AgentMode](../../../classes/src/cli/pipeline/AgentMode.md)
- [check_agent_availability](../../../functions/src/cli/pipeline/check_agent_availability.md)
- [refresh_knowledge_graph](../../../functions/src/cli/pipeline/refresh_knowledge_graph.md)
- [execute_phase](../../../functions/src/cli/pipeline/execute_phase.md)
- [invoke_or_handoff](../../../functions/src/cli/pipeline/invoke_or_handoff.md)
- [skip_reason](../../../functions/src/cli/pipeline/skip_reason.md)

# Imports

- `std::io::Write`
- `std::time::Instant`
- `anyhow::{Context, Result}`
- `crate::agents::invoker::{self, InvokeResult}`
- `crate::config`
- `crate::core::{feature, pipeline}`

# Member of

- [solidspec](../../../packages/solidspec.md)
