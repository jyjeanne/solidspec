use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

const AGENT_TIMEOUT_SECS: u64 = 300;
const AGENT_POLL_INTERVAL_MS: u64 = 100;

use super::config::{AgentConfig, find_agent};
use super::guardrails;
use super::personas;
use super::registry::find_binary;

/// Build the prompt for a pipeline phase, with persona context, phase-specific
/// instructions, and compliance guardrails.
pub fn build_phase_prompt(
    phase: &str,
    feature_dir_name: &str,
    description: Option<&str>,
    project_context: Option<&str>,
) -> String {
    let specs_path = format!("specs/{feature_dir_name}");

    let mut prompt = String::new();

    // Layer 1: Project context (if configured)
    if let Some(ctx) = project_context
        && !ctx.is_empty()
    {
        prompt.push_str(&format!("## Project Context\n\n{ctx}\n\n"));
    }

    // Layer 2: Persona — role, output format, mission checklist
    prompt.push_str(&personas::persona_prompt(phase));
    prompt.push_str("\n\n---\n\n");

    // Layer 3: Phase-specific instructions (existing content)
    let phase_body = match phase {
        "specify" => {
            let desc = description.unwrap_or(feature_dir_name);
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {desc}\n\
                 Feature directory: {specs_path}\n\n\
                 Fill in {specs_path}/spec.md with real content based on the feature description above.\n\n\
                 Steps:\n\
                 1. Replace [Brief Title] with a descriptive story title\n\
                 2. Write user stories with clear Given/When/Then acceptance scenarios\n\
                 3. Define functional requirements (FR-001, FR-002, etc.)\n\
                 4. Identify key entities and their relationships\n\
                 5. Define measurable success criteria\n\
                 6. List edge cases\n\n\
                 Keep requirements technology-agnostic. Focus on WHAT, not HOW.\n\
                 Do NOT create new files. Only edit the existing {specs_path}/spec.md."
            )
        }
        "clarify" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\n\
                 Read {specs_path}/spec.md and find all [NEEDS CLARIFICATION] markers.\n\
                 For each marker:\n\
                 1. Identify the ambiguity\n\
                 2. Propose a resolution based on best practices\n\
                 3. Update spec.md with the resolution\n\
                 4. Remove the [NEEDS CLARIFICATION] marker\n\n\
                 Do NOT create new files. Only edit {specs_path}/spec.md."
            )
        }
        "plan" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\
                 Read {specs_path}/spec.md for requirements.\n\n\
                 Fill in the planning documents with real content:\n\
                 1. {specs_path}/plan.md — Architecture decisions, tech stack, project structure, constitution check\n\
                 2. {specs_path}/research.md — Technology investigation findings\n\
                 3. {specs_path}/data-model.md — Entity definitions and relationships\n\
                 4. {specs_path}/contracts/api.md — API contracts if applicable\n\
                 5. {specs_path}/quickstart.md — Key validation scenarios\n\n\
                 Complete the Constitution Check in plan.md.\n\
                 Fill all [NEEDS CLARIFICATION] and [To be filled] sections with concrete content.\n\
                 Only edit existing files in {specs_path}/."
            )
        }
        "tasks" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\
                 Read {specs_path}/spec.md and {specs_path}/plan.md.\n\n\
                 Fill in {specs_path}/tasks.md with concrete tasks:\n\
                 1. Define specific, actionable tasks with clear deliverables\n\
                 2. Organize by phases (Setup → Foundational → User Stories → Polish)\n\
                 3. Mark parallel-safe tasks with [P]\n\
                 4. Link tasks to user stories with [US1], [US2], etc.\n\
                 5. Each task should be independently completable\n\
                 6. Replace all placeholder text like [Brief Title] with real content\n\n\
                 Only edit the existing {specs_path}/tasks.md."
            )
        }
        "tests" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\
                 Read {specs_path}/spec.md for acceptance scenarios.\n\n\
                 Review and enhance test scaffolds in {specs_path}/tests/:\n\
                 1. Add concrete test implementations for each Given/When/Then scenario\n\
                 2. Replace placeholder text with real test assertions\n\
                 3. Add edge case tests based on the spec\n\
                 4. Ensure tests are runnable with the project's test framework\n\
                 5. Keep each scenario's `STATUS: NOT IMPLEMENTED` line until its test passes \
                 against the real implementation\n\n\
                 Only edit existing files in {specs_path}/tests/."
            )
        }
        "analyze" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\n\
                 Validate cross-artifact consistency:\n\
                 1. Check that plan.md addresses all requirements from spec.md\n\
                 2. Check that tasks.md covers all planned work\n\
                 3. Check that tests cover all acceptance scenarios\n\
                 4. Report any gaps or inconsistencies\n\
                 5. Suggest improvements if any artifacts are incomplete"
            )
        }
        "review" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\n\
                 Perform a comprehensive spec quality review:\n\
                 1. Check for placeholder text and incomplete sections\n\
                 2. Validate requirement quality and testability\n\
                 3. Check cross-artifact consistency (spec → plan → tasks)\n\
                 4. Assess security, performance, and maintainability concerns\n\
                 5. Write findings to {specs_path}/review-report.md"
            )
        }
        "security-review" => {
            format!(
                "Read the project context from .solidspec/AGENT.md.\n\n\
                 Feature: {specs_path}\n\n\
                 `solidspec security-review` has already written a baseline \
                 {specs_path}/security-review.md using deterministic OWASP Top 10 \
                 heuristics (pattern-matching plan.md for authentication, authorization, \
                 injection, sensitive-data, rate-limiting, and logging concerns). \
                 Read it first, then go deeper than the heuristics can:\n\
                 1. Read {specs_path}/spec.md and {specs_path}/plan.md in full\n\
                 2. For each OWASP Top 10 category, assess whether the heuristic findings \
                 are accurate and complete\n\
                 3. Add any Critical/High/Medium/Low findings the heuristics missed, with \
                 a concrete remediation for each\n\
                 4. Remove or downgrade any heuristic finding that doesn't actually apply, \
                 with a one-line justification\n\
                 5. Update {specs_path}/security-review.md with the final findings by severity\n\n\
                 Every Critical or High finding MUST be resolved or explicitly accepted with \
                 justification before {specs_path}/tasks.md is generated."
            )
        }
        _ => {
            format!(
                "Read the project context from .solidspec/AGENT.md, then execute the '{phase}' workflow for feature {specs_path}."
            )
        }
    };

    prompt.push_str(&phase_body);

    // Layer 4: Anti-rationalization guardrails + compliance checklist
    prompt.push('\n');
    prompt.push_str(&guardrails::compliance_footer());

    prompt
}

/// Result of an agent CLI invocation.
#[derive(Debug)]
pub enum InvokeResult {
    /// Agent was invoked successfully
    Success { output: String },
    /// Agent CLI is not available — fall back to handoff
    NotAvailable { reason: String },
    /// Agent invocation failed
    Failed { error: String },
}

/// Resolve an agent ID to its config and CLI binary path.
///
/// Shared by [`invoke_agent`], [`invoke_agent_with_prompt`], and [`supports_cli`]
/// so the unknown-agent / no-CLI-support / binary-not-found checks live in one
/// place instead of being repeated at each call site.
fn resolve_agent_cli(agent_id: &str) -> Result<(&'static AgentConfig, PathBuf), String> {
    let agent = find_agent(agent_id).ok_or_else(|| format!("Unknown agent '{agent_id}'"))?;

    if agent.cli_binary.is_empty() {
        return Err(format!("{} does not support CLI invocation", agent.name));
    }

    // Checks PATH and common npm/nvm install locations.
    let binary_path = find_binary(agent.cli_binary).ok_or_else(|| {
        format!(
            "'{}' CLI not found. Install {} or add it to PATH.",
            agent.cli_binary, agent.name
        )
    })?;

    Ok((agent, binary_path))
}

/// Invoke an AI agent's CLI to process a pipeline phase.
///
/// Returns `InvokeResult::NotAvailable` if the agent doesn't support CLI invocation,
/// allowing the pipeline to fall back to handoff mode.
pub fn invoke_agent(
    agent_id: &str,
    phase: &str,
    feature_dir_name: &str,
    project_root: &Path,
    description: Option<&str>,
    project_context: Option<&str>,
) -> InvokeResult {
    let (agent, binary_path) = match resolve_agent_cli(agent_id) {
        Ok(v) => v,
        Err(reason) => return InvokeResult::NotAvailable { reason },
    };

    let prompt = build_phase_prompt(phase, feature_dir_name, description, project_context);

    match run_agent_cli(agent, &binary_path, &prompt, project_root) {
        Ok(output) => InvokeResult::Success { output },
        Err(e) => InvokeResult::Failed {
            error: format!("{e:#}"),
        },
    }
}

/// Start building the command for an agent CLI.
///
/// On Windows, npm installs CLIs as `.cmd` shims, and Rust refuses to pass
/// multi-line arguments to batch files ("batch file arguments are invalid").
/// Every phase prompt is multi-line, so run what the shim points to instead.
fn agent_command(binary_path: &Path) -> Command {
    match resolve_npm_shim(binary_path) {
        Some((program, args)) => {
            let mut cmd = Command::new(program);
            cmd.args(args);
            cmd
        }
        None => Command::new(binary_path),
    }
}

/// Read an npm/pnpm `.cmd` shim and return the program it runs, with the
/// arguments that come before the user's own. `None` when `path` isn't such
/// a shim.
///
/// The shim's last `%*` line is either `"%dp0%\pkg\cli.exe" %*` or
/// `"%_prog%" [node flags] "%dp0%\pkg\cli.js" %*`, with `_prog` set to node.
fn resolve_npm_shim(path: &Path) -> Option<(PathBuf, Vec<OsString>)> {
    let extension = path.extension()?.to_str()?;
    if !extension.eq_ignore_ascii_case("cmd") && !extension.eq_ignore_ascii_case("bat") {
        return None;
    }
    let content = std::fs::read_to_string(path).ok()?;
    let line = content.lines().rev().find(|line| line.contains("%*"))?;
    let head = line[..line.rfind("%*")?].trim_end().strip_suffix('"')?;
    let (before, target) = head.rsplit_once('"')?;
    let relative = target
        .strip_prefix("%dp0%")
        .or_else(|| target.strip_prefix("%~dp0"))?;
    if relative.contains('%') {
        return None;
    }

    let dir = path.parent()?;
    let mut script = dir.to_path_buf();
    script.extend(relative.split(['\\', '/']).filter(|part| !part.is_empty()));
    if !script.is_file() {
        return None;
    }
    if script
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return Some((script, Vec::new()));
    }

    let unquoted = before.rsplit('"').next().unwrap_or(before);
    let runs_node =
        content.contains("_prog=node") || unquoted.split_whitespace().any(|word| word == "node");
    if !runs_node {
        return None;
    }
    let local_node = dir.join("node.exe");
    let node = if local_node.is_file() {
        local_node
    } else {
        find_binary("node")?
    };
    let mut args: Vec<OsString> = unquoted
        .split_whitespace()
        .filter(|word| word.starts_with('-'))
        .map(OsString::from)
        .collect();
    args.push(script.into_os_string());
    Some((node, args))
}

/// Execute the agent CLI process with the given prompt.
fn run_agent_cli(
    agent: &AgentConfig,
    binary_path: &Path,
    prompt: &str,
    working_dir: &Path,
) -> Result<String> {
    let mut cmd = agent_command(binary_path);
    cmd.current_dir(working_dir);
    build_agent_args(&mut cmd, agent, prompt);

    log::info!(
        "Invoking {} CLI: {} {} ...",
        agent.name,
        agent.cli_binary,
        agent.cli_prompt_flag
    );
    log::debug!("Prompt length: {} chars", prompt.len());

    let child = cmd
        .spawn()
        .with_context(|| format!("Failed to spawn '{}' CLI", agent.cli_binary))?;

    let exit_status = wait_with_timeout(child, agent.name, AGENT_TIMEOUT_SECS)?;

    if exit_status.success() {
        log::info!("{} CLI completed successfully", agent.name);
        Ok(String::new())
    } else {
        let code = exit_status.code().unwrap_or(-1);
        anyhow::bail!("{} CLI exited with code {code}", agent.name)
    }
}

/// Add the agent's arguments (prompt + extra flags) to `cmd`. Some agents use
/// non-standard invocation (a subcommand, or a specific flag before the
/// prompt) instead of the default `<prompt_flag> "<prompt>"` shape.
fn build_agent_args(cmd: &mut Command, agent: &AgentConfig, prompt: &str) {
    match agent.id {
        "codex" => {
            // codex uses subcommand: `codex exec "prompt"`
            cmd.arg("exec").arg(prompt);
        }
        "kimi" => {
            // kimi uses: `kimi --yolo` with prompt piped or as positional
            cmd.arg("--yolo").arg(prompt);
        }
        _ => {
            // Standard: `binary <prompt_flag> "prompt"`
            cmd.arg(agent.cli_prompt_flag).arg(prompt);
        }
    }
    for flag in agent.cli_extra_flags {
        cmd.arg(flag);
    }
}

/// Poll a spawned child process until it exits or `timeout_secs` elapses.
/// On timeout, kills the child and returns an error naming `agent_name`.
fn wait_with_timeout(
    mut child: std::process::Child,
    agent_name: &str,
    timeout_secs: u64,
) -> Result<std::process::ExitStatus> {
    let poll = Duration::from_millis(AGENT_POLL_INTERVAL_MS);
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);

    loop {
        match child.try_wait()? {
            Some(status) => return Ok(status),
            None if Instant::now() >= deadline => {
                child.kill()?;
                child.wait()?;
                anyhow::bail!("{agent_name} CLI timed out after {timeout_secs} seconds");
            }
            None => thread::sleep(poll),
        }
    }
}

/// Execute the agent CLI with stdout captured and returned as a `String`.
///
/// Used by fan-out review lanes that need to parse the agent's score and
/// findings from its stdout. Stdout is drained by a reader thread to prevent
/// pipe-buffer deadlocks when the agent produces large output.
fn run_agent_cli_capture(
    agent: &AgentConfig,
    binary_path: &Path,
    prompt: &str,
    working_dir: &Path,
    timeout_secs: u64,
) -> Result<String> {
    use std::io::Read;
    use std::process::Stdio;

    let mut cmd = agent_command(binary_path);
    cmd.current_dir(working_dir);
    cmd.stdout(Stdio::piped());
    build_agent_args(&mut cmd, agent, prompt);

    let mut child = cmd
        .spawn()
        .with_context(|| format!("Failed to spawn '{}' CLI", agent.cli_binary))?;

    // Drain stdout in a dedicated thread to prevent pipe-buffer deadlock.
    let stdout_reader = child.stdout.take().map(|mut pipe| {
        thread::spawn(move || {
            let mut buf = String::new();
            let _ = pipe.read_to_string(&mut buf);
            buf
        })
    });

    let exit_status = wait_with_timeout(child, agent.name, timeout_secs)?;

    let output = stdout_reader
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    if exit_status.success() {
        log::info!(
            "{} CLI completed (captured {} chars)",
            agent.name,
            output.len()
        );
        Ok(output)
    } else {
        let code = exit_status.code().unwrap_or(-1);
        anyhow::bail!("{} CLI exited with code {code}", agent.name)
    }
}

/// Invoke an AI agent's CLI with a fully pre-built prompt string.
///
/// Unlike [`invoke_agent`], this captures the agent's stdout so the fan-out
/// engine can extract scores and findings from it. Uses the same
/// binary-discovery and error paths as [`invoke_agent`].
pub fn invoke_agent_with_prompt(
    agent_id: &str,
    prompt: &str,
    project_root: &Path,
    timeout_secs: u64,
) -> InvokeResult {
    let (agent, binary_path) = match resolve_agent_cli(agent_id) {
        Ok(v) => v,
        Err(reason) => return InvokeResult::NotAvailable { reason },
    };

    match run_agent_cli_capture(agent, &binary_path, prompt, project_root, timeout_secs) {
        Ok(output) => InvokeResult::Success { output },
        Err(e) => InvokeResult::Failed {
            error: format!("{e:#}"),
        },
    }
}

/// Check if an agent supports CLI invocation.
pub fn supports_cli(agent_id: &str) -> bool {
    resolve_agent_cli(agent_id).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_specify_prompt_includes_feature() {
        let prompt = build_phase_prompt("specify", "001-auth", Some("User authentication"), None);
        assert!(prompt.contains("User authentication"));
        assert!(prompt.contains("specs/001-auth/spec.md"));
        assert!(prompt.contains("Given/When/Then"));
    }

    #[test]
    fn build_plan_prompt_includes_all_docs() {
        let prompt = build_phase_prompt("plan", "001-auth", None, None);
        assert!(prompt.contains("plan.md"));
        assert!(prompt.contains("research.md"));
        assert!(prompt.contains("data-model.md"));
        assert!(prompt.contains("contracts/api.md"));
        assert!(prompt.contains("quickstart.md"));
    }

    #[test]
    fn build_tasks_prompt_mentions_phases() {
        let prompt = build_phase_prompt("tasks", "001-auth", None, None);
        assert!(prompt.contains("Setup"));
        assert!(prompt.contains("Foundational"));
        assert!(prompt.contains("[US1]"));
    }

    #[test]
    fn build_clarify_prompt_mentions_markers() {
        let prompt = build_phase_prompt("clarify", "001-auth", None, None);
        assert!(prompt.contains("[NEEDS CLARIFICATION]"));
    }

    #[test]
    fn build_tests_prompt_mentions_scaffolds() {
        let prompt = build_phase_prompt("tests", "001-auth", None, None);
        assert!(prompt.contains("test scaffolds"));
        assert!(prompt.contains("tests/"));
    }

    #[test]
    fn build_analyze_prompt_mentions_consistency() {
        let prompt = build_phase_prompt("analyze", "001-auth", None, None);
        assert!(prompt.contains("consistency"));
    }

    #[test]
    fn build_security_review_prompt_mentions_owasp_and_gate() {
        let prompt = build_phase_prompt("security-review", "001-payments", None, None);
        assert!(prompt.contains("OWASP"));
        assert!(prompt.contains("security-review.md"));
        assert!(prompt.contains("tasks.md"));
    }

    #[test]
    fn build_unknown_phase_returns_generic() {
        let prompt = build_phase_prompt("unknown-phase", "001-auth", None, None);
        assert!(prompt.contains("unknown-phase"));
    }

    #[test]
    fn invoke_unknown_agent_returns_not_available() {
        let result = invoke_agent("nonexistent", "specify", "001", Path::new("."), None, None);
        matches!(result, InvokeResult::NotAvailable { .. });
    }

    #[test]
    fn invoke_no_cli_agent_returns_not_available() {
        // windsurf has empty cli_binary
        let result = invoke_agent("windsurf", "specify", "001", Path::new("."), None, None);
        matches!(result, InvokeResult::NotAvailable { .. });
    }

    #[test]
    fn invoke_agent_with_prompt_unknown_agent_returns_not_available() {
        let result =
            invoke_agent_with_prompt("nonexistent-agent", "custom prompt", Path::new("."), 300);
        assert!(
            matches!(result, InvokeResult::NotAvailable { .. }),
            "expected NotAvailable for unknown agent"
        );
    }

    #[test]
    fn invoke_agent_with_prompt_no_cli_agent_returns_not_available() {
        // windsurf has an empty cli_binary — must not attempt to spawn
        let result = invoke_agent_with_prompt("windsurf", "custom prompt", Path::new("."), 300);
        assert!(
            matches!(result, InvokeResult::NotAvailable { .. }),
            "expected NotAvailable for agent with no CLI binary"
        );
    }

    #[test]
    fn npm_shim_to_an_exe_resolves_to_that_exe() {
        let dir = tempfile::TempDir::new().unwrap();
        let exe = dir.path().join("node_modules").join("cli.exe");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "").unwrap();
        let shim = dir.path().join("claude.cmd");
        std::fs::write(
            &shim,
            "@ECHO off\r\nSET dp0=%~dp0\r\n\"%dp0%\\node_modules\\cli.exe\"   %*\r\n",
        )
        .unwrap();

        assert_eq!(resolve_npm_shim(&shim), Some((exe, vec![])));
    }

    #[test]
    fn npm_shim_to_a_node_script_keeps_the_node_flags() {
        let dir = tempfile::TempDir::new().unwrap();
        let script = dir.path().join("node_modules").join("cli.js");
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(&script, "").unwrap();
        let node = dir.path().join("node.exe");
        std::fs::write(&node, "").unwrap();
        let shim = dir.path().join("gemini.cmd");
        std::fs::write(
            &shim,
            "@ECHO off\r\nSET \"_prog=node\"\r\nendLocal & goto #_undefined_# 2>NUL || \
             title %COMSPEC% & \"%_prog%\" --no-warnings \"%dp0%\\node_modules\\cli.js\" %*\r\n",
        )
        .unwrap();

        assert_eq!(
            resolve_npm_shim(&shim),
            Some((node, vec!["--no-warnings".into(), script.into()]))
        );
    }

    #[test]
    fn other_binaries_and_batch_files_are_not_treated_as_npm_shims() {
        let dir = tempfile::TempDir::new().unwrap();
        let batch = dir.path().join("tool.cmd");
        std::fs::write(&batch, "@echo off\r\necho hello %*\r\n").unwrap();
        assert_eq!(resolve_npm_shim(&batch), None);
        assert_eq!(resolve_npm_shim(&dir.path().join("claude")), None);
    }

    #[test]
    fn supports_cli_false_for_no_binary() {
        assert!(!supports_cli("windsurf"));
        assert!(!supports_cli("kilocode"));
        assert!(!supports_cli("bob"));
    }

    #[test]
    fn supports_cli_false_for_unknown() {
        assert!(!supports_cli("nonexistent-agent"));
    }

    #[test]
    fn prompts_include_persona_role_section() {
        for phase in &["specify", "plan", "implement", "review"] {
            let prompt = build_phase_prompt(phase, "001-test", None, None);
            assert!(
                prompt.contains("## Role:"),
                "{phase} prompt missing persona role section"
            );
            assert!(
                prompt.contains("## Expected Output"),
                "{phase} prompt missing expected output section"
            );
            assert!(
                prompt.contains("## Mission Checklist"),
                "{phase} prompt missing mission checklist"
            );
        }
    }

    #[test]
    fn prompts_include_compliance_guardrails() {
        for phase in &["specify", "plan", "analyze"] {
            let prompt = build_phase_prompt(phase, "001-test", None, None);
            assert!(
                prompt.contains("Before You Skip Any Step"),
                "{phase} prompt missing anti-rationalization section"
            );
            assert!(
                prompt.contains("Mandatory Verification Checklist"),
                "{phase} prompt missing compliance checklist"
            );
        }
    }

    #[test]
    fn project_context_injected_when_provided() {
        let prompt = build_phase_prompt(
            "specify",
            "001-test",
            None,
            Some("Rust + TypeScript monorepo"),
        );
        assert!(prompt.contains("## Project Context"));
        assert!(prompt.contains("Rust + TypeScript monorepo"));
    }

    #[test]
    fn empty_project_context_is_skipped() {
        let prompt = build_phase_prompt("specify", "001-test", None, Some(""));
        assert!(!prompt.contains("## Project Context"));
    }
}
