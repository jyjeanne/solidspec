---
type: Rust Function
title: apply_reminds_the_agent_to_refresh_the_knowledge_graph
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L323-L332
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:14ba222f7c7fd6b40032fb9ef36302635a3231085219c194dce2c486420cc7f6
x-okf-rs-body-hash: sha256:a74112181f2321a86bd70cbc981463a148a3f21c5a3c35c1add833fa9145123a
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn apply_reminds_the_agent_to_refresh_the_knowledge_graph()`

# Calls

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
- [schema](../../../../functions/src/agents/spcx/schema.md)
