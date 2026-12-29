use std::io::Write;
use std::time::Instant;

use anyhow::{Context, Result};

use crate::agents::invoker::{self, InvokeResult};
use crate::config;
use crate::core::{feature, pipeline};

#[allow(clippy::too_many_arguments)]
pub fn run(
    feature_id: Option<&str>,
    new_desc: Option<&str>,
    from: Option<&str>,
    to: Option<&str>,
    only: Option<&str>,
    force: bool,
    dry_run: bool,
    auto: bool,
    no_agent: bool,
    schema: &str,
) -> Result<()> {
    // Validate mutual exclusivity
    if new_desc.is_some() && feature_id.is_some() {
        anyhow::bail!("Cannot use --new with a feature ID. Use one or the other.");
    }

    let cwd = std::env::current_dir()?;
    let project_root = config::find_project_root(&cwd)
        .context("Not inside a SolidSpec project. Run 'solidspec init' first.")?;

    let root_config = config::RootConfig::load(&project_root.join("solidspec.toml"))?;
    let default_agent = &root_config.ai.default_agent;

    // Validate pipeline config agent IDs
    let valid_agents: Vec<&str> = crate::agents::config::AGENTS.iter().map(|a| a.id).collect();
    let mut all_valid: Vec<&str> = valid_agents.clone();
    for a in crate::agents::config::AGENTS {
        for alias in a.aliases {
            all_valid.push(alias);
        }
    }
    root_config.pipeline.validate(&all_valid)?;

    // Resolve --only to --from + --to
    let (from, to) = if let Some(phase) = only {
        (Some(phase), Some(phase))
    } else {
        (from, to)
    };

    // The artifact graph decides which phases run, and lets should_skip consult
    // each phase's `generates` declaration (honors project-local schemas).
    let (artifact_graph, _) = crate::core::schema::load_graph(schema, &project_root)?;
    let phases = pipeline::filter_phases(&pipeline::phases_for_graph(&artifact_graph), from, to)?;
    let custom_artifacts = pipeline::custom_artifacts(&artifact_graph);
    if !custom_artifacts.is_empty() {
        println!(
            "Note: the pipeline can't produce these artifacts of schema '{schema}', write them \
             yourself or with your agent: {}\n",
            custom_artifacts.join(", ")
        );
    }

    // Resolve or create feature
    let is_new = new_desc.is_some();
    let mut new_feature_prefix: Option<String> = None;
    let mut feature_dir_name = if is_new {
        let desc = new_desc.unwrap();
        if desc.trim().is_empty() {
            anyhow::bail!("Feature description must not be empty.");
        }
        // Pre-compute name for display; specify will create the actual dir
        let specs_dir = project_root.join("specs");
        let num = feature::next_feature_number(&specs_dir)?;
        let fid = feature::format_feature_id(num);
        let short = feature::generate_branch_name(desc)?;
        new_feature_prefix = Some(fid.clone());
        format!("{fid}-{short}")
    } else {
        feature::resolve_feature(feature_id, &project_root)?
    };

    let mut feature_dir = project_root.join("specs").join(&feature_dir_name);

    // Check agent CLI availability upfront
    let agent_mode = if no_agent {
        AgentMode::Disabled
    } else {
        check_agent_availability(&phases, &root_config.pipeline, default_agent)
    };

    match &agent_mode {
        AgentMode::Disabled => {
            println!("Pipeline: {feature_dir_name} [scaffold-only]\n");
        }
        AgentMode::AllCli => {
            println!("Pipeline: {feature_dir_name} [fully automated]\n");
        }
        AgentMode::Mixed { handoff_phases } => {
            println!("Pipeline: {feature_dir_name} [mixed mode]");
            println!("  Handoff required for: {}\n", handoff_phases.join(", "));
        }
    }

    if dry_run {
        for (i, phase) in phases.iter().enumerate() {
            let agent = root_config.pipeline.agent_for_phase(phase, default_agent);
            let skip = pipeline::should_skip(phase, &feature_dir, force, &artifact_graph)
                && !should_retry_agent(phase, &feature_dir, &agent_mode, &artifact_graph);
            let ptype = pipeline::phase_type(phase);
            let type_label = if ptype == pipeline::PhaseType::Handoff {
                " [HANDOFF]"
            } else if agent_mode == AgentMode::Disabled {
                " [scaffold]"
            } else if invoker::supports_cli(&agent) {
                " [auto+agent]"
            } else {
                " [HANDOFF]"
            };
            let status = if skip { "○ skip" } else { "● run" };
            println!(
                "  Phase {}/{}: {} ({}){} — {}",
                i + 1,
                phases.len(),
                phase,
                agent,
                type_label,
                status
            );
        }
        println!("\n[dry-run] No files created or modified.");
        return Ok(());
    }

    // For --new, do NOT pre-create the feature dir.
    // The specify phase will create it with the correct numbering.

    let mut results: Vec<pipeline::PhaseResult> = Vec::new();
    let mut failed_phases: Vec<&str> = Vec::new();

    for (i, phase) in phases.iter().enumerate() {
        let agent = root_config.pipeline.agent_for_phase(phase, default_agent);
        let ptype = pipeline::phase_type(phase);

        // Check skip
        let completed = pipeline::should_skip(phase, &feature_dir, force, &artifact_graph);
        let retry_agent =
            completed && should_retry_agent(phase, &feature_dir, &agent_mode, &artifact_graph);
        if completed && !retry_agent {
            let reason = skip_reason(phase, &feature_dir);
            println!(
                "  Phase {}/{}: {} ({})\n    ○ skipped — {reason}",
                i + 1,
                phases.len(),
                phase,
                agent
            );
            results.push(pipeline::PhaseResult {
                name: phase.to_string(),
                agent,
                status: pipeline::PhaseStatus::Skipped,
                duration_ms: 0,
                output: reason,
            });
            continue;
        }

        // Print phase header
        let type_label = if ptype == pipeline::PhaseType::Handoff {
            " [HANDOFF]"
        } else {
            ""
        };
        println!(
            "  Phase {}/{}: {} ({}){type_label}",
            i + 1,
            phases.len(),
            phase,
            agent
        );

        // Execute phase
        let start = Instant::now();
        let result = if retry_agent {
            println!("    ↻ The agent failed here in an earlier run, trying it again");
            retry_agent_phase(&agent, phase, &feature_dir_name, &project_root, auto)
        } else {
            execute_phase(
                phase,
                &feature_dir_name,
                &feature_dir,
                &project_root,
                &agent,
                new_desc,
                auto,
                force,
                &agent_mode,
                schema,
            )
        };
        let elapsed_ms = start.elapsed().as_millis() as u64;

        match result {
            // The agent failed under --auto, but its scaffold was written:
            // keep going, and report the failure in the log and exit code.
            Err(e) if e.is::<AgentFailed>() => {
                println!("    ✗ {e}");
                failed_phases.push(phase);
                results.push(pipeline::PhaseResult {
                    name: phase.to_string(),
                    agent,
                    status: pipeline::PhaseStatus::Failed,
                    duration_ms: elapsed_ms,
                    output: e.to_string(),
                });
            }
            Ok(output) => {
                let status = if ptype == pipeline::PhaseType::Handoff {
                    pipeline::PhaseStatus::Handoff
                } else {
                    pipeline::PhaseStatus::Done
                };
                let duration_str = if status == pipeline::PhaseStatus::Handoff {
                    "user-confirmed".to_string()
                } else {
                    format!("{:.1}s", elapsed_ms as f64 / 1000.0)
                };
                println!("    ✓ {} ({duration_str})", output);
                results.push(pipeline::PhaseResult {
                    name: phase.to_string(),
                    agent,
                    status,
                    duration_ms: elapsed_ms,
                    output,
                });
            }
            Err(e) => {
                println!("    ✗ FAILED: {e}");
                results.push(pipeline::PhaseResult {
                    name: phase.to_string(),
                    agent,
                    status: pipeline::PhaseStatus::Failed,
                    duration_ms: elapsed_ms,
                    output: format!("error: {e}"),
                });
                // Write partial log before stopping
                if feature_dir.exists() {
                    pipeline::write_log(&feature_dir, &feature_dir_name, &results).ok();
                }
                anyhow::bail!("Pipeline stopped at phase '{}': {e}", phase);
            }
        }

        // After intent or specify with --new, re-detect the actual feature dir
        // (both commands create the dir with their own numbering).
        // Resolve by the new feature's numeric prefix — full resolution honors
        // SOLIDSPEC_FEATURE and the current git branch, which can point at a
        // DIFFERENT feature (e.g. when branch creation failed) and would make
        // later phases overwrite that feature's artifacts.
        if (*phase == "intent" || *phase == "specify")
            && is_new
            && let Some(ref prefix) = new_feature_prefix
        {
            feature_dir_name =
                feature::find_feature_dir_by_prefix(&project_root.join("specs"), prefix)?;
            feature_dir = project_root.join("specs").join(&feature_dir_name);
        }
    }

    // Write pipeline log
    if feature_dir.exists() {
        pipeline::write_log(&feature_dir, &feature_dir_name, &results)?;
    }

    if !failed_phases.is_empty() {
        println!("\nLog: specs/{feature_dir_name}/pipeline-log.md");
        anyhow::bail!(
            "The AI agent failed in {} phase(s): {}. Their files may still hold scaffold content.\n  \
             Fix: run 'solidspec continue {feature_dir_name}' to try again, or \
             /solidspec-<phase> {feature_dir_name} in your agent for each of them.",
            failed_phases.len(),
            failed_phases.join(", ")
        );
    }

    let agent_list: Vec<String> = {
        let mut seen = Vec::new();
        for r in &results {
            if !seen.contains(&r.agent) {
                seen.push(r.agent.clone());
            }
        }
        seen
    };

    println!(
        "\nPipeline complete: {} phases, {} agents ({})",
        results.len(),
        agent_list.len(),
        agent_list.join(", ")
    );
    println!("Log: specs/{feature_dir_name}/pipeline-log.md");

    let completed = artifact_graph.detect_completion(&feature_dir);
    let states = artifact_graph.compute_states(&completed);
    println!(
        "{}",
        pipeline::next_step_hint(artifact_graph.first_ready(&states))
    );

    Ok(())
}

/// An agent CLI that ran and failed under `--auto`, as opposed to an error
/// that has to stop the pipeline.
#[derive(Debug, thiserror::Error)]
#[error("{prefix}: {0}", prefix = pipeline::AGENT_FAILED)]
struct AgentFailed(String);

/// Whether a phase that looks complete only holds the scaffold left by a
/// failed agent. `clarify` is left out: `should_skip` already checks its
/// markers.
fn should_retry_agent(
    phase: &str,
    feature_dir: &std::path::Path,
    agent_mode: &AgentMode,
    graph: &crate::core::artifact_graph::ArtifactGraph,
) -> bool {
    *agent_mode != AgentMode::Disabled
        && phase != "clarify"
        && pipeline::agent_failure_unresolved(phase, feature_dir, graph)
}

/// Run only the agent part of a phase, on the files already there: running
/// the whole phase would replace them with a new scaffold.
fn retry_agent_phase(
    agent: &str,
    phase: &str,
    feature_dir_name: &str,
    project_root: &std::path::Path,
    auto: bool,
) -> Result<String> {
    if auto && !invoker::supports_cli(agent) {
        return Err(AgentFailed(format!("the '{agent}' CLI is not available")).into());
    }
    invoke_or_handoff(agent, phase, feature_dir_name, project_root, None, auto)?;
    Ok(format!("{phase} completed by the agent"))
}

/// Agent execution mode for the pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AgentMode {
    /// No agent invocation — scaffold only (--no-agent)
    Disabled,
    /// All phases have CLI-capable agents
    AllCli,
    /// Some phases need handoff (agent CLI not available)
    Mixed { handoff_phases: Vec<String> },
}

/// Check which agents are available for CLI invocation.
fn check_agent_availability(
    phases: &[&str],
    pipeline_config: &config::PipelineConfig,
    default_agent: &str,
) -> AgentMode {
    let mut handoff = Vec::new();

    for phase in phases {
        let agent_id = pipeline_config.agent_for_phase(phase, default_agent);
        // implement, apex, tdd-tests, tdd-refactor are always handoffs
        if *phase == "implement"
            || *phase == "apex"
            || *phase == "tdd-tests"
            || *phase == "tdd-refactor"
        {
            handoff.push(format!("{phase} ({agent_id})"));
            continue;
        }
        if !invoker::supports_cli(&agent_id) {
            handoff.push(format!("{phase} ({agent_id})"));
        }
    }

    if handoff.is_empty() {
        AgentMode::AllCli
    } else {
        AgentMode::Mixed {
            handoff_phases: handoff,
        }
    }
}

/// Best-effort: regenerate the project's OKF knowledge-graph bundle after a
/// handoff phase actually changed code, but only when a bundle already
/// exists (`core::okf::refresh_if_present` never creates one from scratch —
/// see its doc comment). Called from every phase `check_agent_availability`
/// (above) itself classifies as "always a handoff" because the AI agent
/// edits files outside SolidSpec's control — `implement`, `apex`,
/// `tdd-tests` (writes real test files in the TDD RED phase), and
/// `tdd-refactor` — not just `implement`: `apex-driven`/`intent-apex`
/// schemas replace `implement` with `apex` entirely, and `tdd-driven`'s
/// `tdd-refactor` phase rewrites production code *after* `implement`, so
/// limiting this to `implement` alone would leave the graph stale for
/// exactly the schemas most likely to have one.
///
/// This is the pipeline half of the "boucle de rétroaction" from
/// `docs/kg-workflow-vision-gap-analysis.md`'s recommendation #2: without
/// it, `solidspec analyze`'s structural cross-check (step 5) keeps
/// fact-checking `tasks.md` against a graph that stops reflecting reality
/// the moment the AI agent starts editing files. Never fails the pipeline —
/// same best-effort posture as every other OKF touchpoint (`cli::init`'s
/// existing-codebase generation, the `okf` extension's `after_init` hook).
fn refresh_knowledge_graph(project_root: &std::path::Path) {
    match crate::core::okf::refresh_if_present(project_root) {
        None => {} // no bundle for this project — nothing to refresh, stay silent
        Some(Ok(report)) => {
            for warning in &report.warnings {
                println!("    Warning: {warning}");
            }
            println!(
                "    ↻ Knowledge graph refreshed: {} concept(s) in {}/",
                report.total_concepts,
                crate::core::okf::DEFAULT_BUNDLE_DIR
            );
        }
        Some(Err(e)) => {
            println!("    Warning: knowledge graph refresh skipped: {e}");
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_phase(
    phase: &str,
    feature_dir_name: &str,
    feature_dir: &std::path::Path,
    project_root: &std::path::Path,
    agent: &str,
    new_desc: Option<&str>,
    auto: bool,
    force: bool,
    agent_mode: &AgentMode,
    schema: &str,
) -> Result<String> {
    match phase {
        "intent" => {
            let desc = new_desc.unwrap_or(feature_dir_name);
            // Resuming a feature that has no intent.md yet: add it there
            // instead of creating a second feature.
            let existing = feature_dir.exists().then_some(feature_dir_name);
            crate::cli::intent::run(desc, existing)?;
            Ok("intent.md created".into())
        }
        "specify" => {
            let desc = new_desc.unwrap_or(feature_dir_name);
            // When the feature dir already exists (the intent phase created it in
            // IDSD schemas, or a previous run left it behind), generate spec.md in
            // place — calling `run` would allocate a NEW feature number and split
            // the feature's artifacts across two directories.
            if feature_dir.exists() {
                crate::cli::specify::run_for_existing(feature_dir_name, desc, schema)?;
            } else {
                crate::cli::specify::run(desc)?;
            }

            if *agent_mode != AgentMode::Disabled {
                invoke_or_handoff(
                    agent,
                    phase,
                    feature_dir_name,
                    project_root,
                    Some(desc),
                    auto,
                )?;
            }
            Ok("spec.md created".into())
        }
        "clarify" => {
            crate::cli::clarify::run(Some(feature_dir_name))?;

            if *agent_mode != AgentMode::Disabled {
                invoke_or_handoff(agent, phase, feature_dir_name, project_root, None, auto)?;
            }
            Ok("clarification complete".into())
        }
        "plan" => {
            crate::cli::plan::generate(Some(feature_dir_name), Some(schema), force)?;

            if *agent_mode != AgentMode::Disabled {
                invoke_or_handoff(agent, phase, feature_dir_name, project_root, None, auto)?;
            }
            Ok("plan.md + supporting docs".into())
        }
        "security-review" => {
            crate::cli::security_review::run(Some(feature_dir_name), false)?;

            if *agent_mode != AgentMode::Disabled {
                invoke_or_handoff(agent, phase, feature_dir_name, project_root, None, auto)?;
            }
            Ok("security-review.md created".into())
        }
        "tasks" => {
            // The phase also runs when a schema override declares another,
            // missing file: that is no reason to replace tasks.md.
            if force || !feature_dir.join("tasks.md").exists() {
                crate::cli::tasks::run(Some(feature_dir_name), schema, force)?;
            }

            if *agent_mode != AgentMode::Disabled {
                invoke_or_handoff(agent, phase, feature_dir_name, project_root, None, auto)?;
            }
            Ok("tasks.md generated".into())
        }
        "tests" => {
            crate::cli::tests_cmd::run(Some(feature_dir_name), None, None, false, force)?;

            if *agent_mode != AgentMode::Disabled {
                invoke_or_handoff(agent, phase, feature_dir_name, project_root, None, auto)?;
            }
            Ok("test scaffolds generated".into())
        }
        "implement" => {
            // Implement is always a handoff — AI agent does the actual coding
            println!(
                "    → Open {} and run: /solidspec-implement {feature_dir_name}",
                agent
            );
            if auto {
                println!("    [auto] Skipping confirmation");
            } else {
                print!("    ⏳ Press Enter when done (or Ctrl+C to abort)... ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
            }
            refresh_knowledge_graph(project_root);
            Ok("user-confirmed".into())
        }
        "apex" => {
            // APEX is always a handoff — write context then hand off to AI agent
            crate::cli::apex::run(Some(feature_dir_name), false, true, false)?;
            println!(
                "    → Open {} and run: /solidspec-apex {feature_dir_name}",
                agent
            );
            if auto {
                println!("    [auto] Skipping confirmation");
            } else {
                print!("    ⏳ Press Enter when done (or Ctrl+C to abort)... ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
            }
            refresh_knowledge_graph(project_root);
            Ok("user-confirmed".into())
        }
        "tdd-tests" => {
            crate::cli::tdd_tests::run(Some(feature_dir_name), false)?;
            println!(
                "    → Open {} and run: /solidspec-tdd-tests {feature_dir_name}",
                agent
            );
            if auto {
                println!("    [auto] Skipping confirmation");
            } else {
                print!("    ⏳ Press Enter when RED phase is done (or Ctrl+C to abort)... ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
            }
            refresh_knowledge_graph(project_root);
            Ok("user-confirmed".into())
        }
        "tdd-refactor" => {
            crate::cli::tdd_refactor::run(Some(feature_dir_name), false)?;
            println!(
                "    → Open {} and run: /solidspec-tdd-refactor {feature_dir_name}",
                agent
            );
            if auto {
                println!("    [auto] Skipping confirmation");
            } else {
                print!("    ⏳ Press Enter when REFACTOR phase is done (or Ctrl+C to abort)... ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
            }
            refresh_knowledge_graph(project_root);
            Ok("user-confirmed".into())
        }
        "evidence" => {
            crate::cli::evidence::run(Some(feature_dir_name), false)?;
            Ok("evidence-report.md written".into())
        }
        "analyze" => {
            crate::cli::analyze::run(Some(feature_dir_name))?;
            Ok("analysis complete".into())
        }
        "review" => {
            crate::cli::review::run(Some(feature_dir_name))?;
            Ok("review complete".into())
        }
        _ => anyhow::bail!("Unknown phase: {phase}"),
    }
}

/// Invoke the AI agent CLI, or fall back to handoff if CLI is not available.
fn invoke_or_handoff(
    agent_id: &str,
    phase: &str,
    feature_dir_name: &str,
    project_root: &std::path::Path,
    description: Option<&str>,
    auto: bool,
) -> Result<()> {
    println!("    → Invoking {} for '{}'...", agent_id, phase);

    match invoker::invoke_agent(
        agent_id,
        phase,
        feature_dir_name,
        project_root,
        description,
        None,
    ) {
        InvokeResult::Success { output } => {
            let preview = output.lines().take(3).collect::<Vec<_>>().join(" ");
            let preview = if preview.len() > 100 {
                format!(
                    "{}...",
                    crate::core::text::truncate_at_boundary(&preview, 100)
                )
            } else if preview.is_empty() {
                "(completed)".to_string()
            } else {
                preview
            };
            println!("    → Agent done: {preview}");
            Ok(())
        }
        InvokeResult::NotAvailable { reason } => {
            println!("    ⚠ {reason}");
            println!("    → Run manually: /solidspec-{phase} {feature_dir_name}");
            if !auto {
                print!("    ⏳ Press Enter when done (or Ctrl+C to abort)... ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
            } else {
                println!("    [auto] Continuing without agent");
            }
            Ok(())
        }
        InvokeResult::Failed { error } => {
            println!("    ⚠ Agent failed: {error}");
            println!("    → Run manually: /solidspec-{phase} {feature_dir_name}");
            if !auto {
                print!("    ⏳ Press Enter to continue or Ctrl+C to abort... ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
            } else {
                println!("    [auto] Continuing despite agent failure");
                return Err(AgentFailed(error).into());
            }
            Ok(())
        }
    }
}

fn skip_reason(phase: &str, _feature_dir: &std::path::Path) -> String {
    match phase {
        "intent" => "intent.md already exists".into(),
        "specify" => "spec.md already exists".into(),
        "clarify" => "no [NEEDS CLARIFICATION] markers".into(),
        "plan" => "plan.md already exists".into(),
        "tasks" => "tasks.md already exists".into(),
        "tests" => "tests/ directory exists".into(),
        "implement" => "all tasks completed".into(),
        "apex" => "apex/*/09-finish.md exists".into(),
        "tdd-tests" => "tdd-red-report.md already exists".into(),
        "tdd-refactor" => "tdd-refactor-report.md already exists".into(),
        "evidence" => "evidence-report.md already exists".into(),
        "analyze" => "never skipped".into(),
        "review" => "review-report.md already exists".into(),
        _ => "condition met".into(),
    }
}
