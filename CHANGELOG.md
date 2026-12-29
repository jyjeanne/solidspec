# Changelog

## 0.4.0

A simpler command line, a built-in knowledge graph of your code, and a long list of fixes.

### Upgrading from 0.3

Run `solidspec upgrade` in each project to refresh its templates and agent commands. These changes may affect scripts:

- **Existing files are kept.** `plan` and `tasks` refuse to replace `plan.md` and `tasks.md` without `--force`, and `tests` keeps existing test files. Running `init` again keeps `solidspec.toml`.
- **`ship` needs a complete review.** An agent reply without a `SCORE: N` line gives HOLD.
- **Agent failures are reported.** With `--auto`, a failed agent CLI is logged as failed and the command exits with an error.
- **The default schema is stored in the project.** `pipeline`, `status` and `tasks` use the schema in `solidspec.toml` instead of always `spec-driven`. New projects start with `minimal`.
- **Unknown schemas are errors**, instead of running `spec-driven`.
- **`change archive` checks requirement IDs** and changes nothing when the spec doesn't define one.
- **Mistral Vibe is no longer supported.** SolidSpec supports 19 agents.
- **No more prebuilt macOS binaries.** Install with `cargo install --git https://github.com/jyjeanne/solidspec` instead.
- **The Linux binary needs glibc 2.35 or later** (Ubuntu 22.04+, Debian 12+).

### Added

- `solidspec go "description"` starts a feature end to end, and `solidspec continue` resumes it.
- `solidspec schemas` lists the workflows and when to use each. `solidspec init --schema <name>` picks one, including your own.
- `/spcx:<schema>:new`, `:apply` and `:finalise` slash commands for every workflow, plus `/spcx:explore`.
- `solidspec okf generate` and `validate` build a knowledge graph of your code locally. `init` creates one for existing projects, `analyze` checks `tasks.md` against it, and `--prune` removes entries for deleted code.
- "Next:" hints after `status` and `pipeline` name the next step.
- One-line installer for Linux that verifies SHA-256 checksums.

### Fixed

- `ship` could approve a feature after an empty or failed review, and missed critical findings written in bold.
- `init` could erase MCP servers from a `.mcp.json` it couldn't parse.
- Features were reported as finished, and `ship` suggested, before anything was implemented.
- On Windows, agents installed with npm couldn't be started, and an extension hook could block `init` forever.
- `continue` skipped phases whose agent had failed, and could create a second feature when `intent.md` was missing.
- `change archive` removed requirements that were only mentioned in a comment.
- TDD reports now list the scenarios of the spec, APEX gets the functional requirements, and evidence counts JavaScript and generic tests.
- Generated tests are valid with quotes in titles, repeated outcomes, and outcomes that start with a digit.
- Custom schemas run the phases they declare, under their own name.

**Full changelog**: https://github.com/jyjeanne/solidspec/compare/v0.3.1...v0.4.0
