pub mod analyze;
pub mod apex;
pub mod change;
pub mod check;
pub mod checklist;
pub mod clarify;
pub mod completions;
pub mod continue_cmd;
pub mod evidence;
pub mod extension;
pub mod go;
pub mod implement;
pub mod init;
pub mod intent;
pub mod okf;
pub mod pipeline;
pub mod plan;
pub mod preset;
pub mod review;
pub mod schemas;
pub mod security_review;
pub mod ship;
pub mod specify;
pub mod status;
pub mod tasks;
pub mod tdd_refactor;
pub mod tdd_tests;
pub mod tests_cmd;
pub mod upgrade;
pub mod ux;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "solidspec",
    version,
    about = "Specification-Driven Development CLI"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Verbose debug output
    #[arg(long, global = true)]
    pub debug: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new SolidSpec project
    Init {
        /// Project name (initializes in current directory if omitted)
        name: Option<String>,

        /// Initialize in current directory
        #[arg(long)]
        here: bool,

        /// Skip Git repository initialization
        #[arg(long)]
        no_git: bool,

        /// Skip confirmation prompts
        #[arg(long)]
        force: bool,

        /// Target AI agent (e.g., copilot, claude, cursor). Auto-detected if omitted.
        #[arg(long)]
        agent: Option<String>,

        /// Workflow schema (run 'solidspec schemas' to list them). Default: minimal.
        /// Stored as the project's default so status/pipeline/go/continue pick it up
        /// without repeating --schema.
        #[arg(long)]
        schema: Option<String>,
    },

    /// Start a new feature end-to-end (the project's default workflow schema;
    /// scaffold + fill every phase through the implement handoff) —
    /// shorthand for 'pipeline --new "..." --auto'
    Go {
        /// Feature description
        description: String,

        /// Scaffold only — skip AI agent invocation
        #[arg(long)]
        no_agent: bool,
    },

    /// Resume the current (or given) feature at whatever phase is next
    /// (the project's default workflow schema) — shorthand for 'pipeline --auto'
    #[command(name = "continue")]
    Continue {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Scaffold only — skip AI agent invocation
        #[arg(long)]
        no_agent: bool,
    },

    /// Capture the intent for a new or existing feature (IDSD workflow)
    #[command(hide = true)]
    Intent {
        /// Intent title — describes why this capability should exist
        #[arg(name = "title")]
        title: String,

        /// Add intent to an existing feature by ID (e.g., 001) instead of creating a new feature
        #[arg(long)]
        feature: Option<String>,
    },

    /// Create a new feature specification
    #[command(hide = true)]
    Specify {
        /// Feature description
        #[arg(name = "feature-name")]
        feature_name: String,
    },

    /// Resolve ambiguities in a specification
    #[command(hide = true)]
    Clarify {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,
    },

    /// Generate an architecture plan from a specification
    #[command(hide = true)]
    Plan {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Replace an existing plan.md and its supporting documents
        #[arg(long)]
        force: bool,
    },

    /// Run an OWASP Top 10 heuristic security audit of plan.md (security-first workflow)
    #[command(hide = true)]
    SecurityReview {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Preview without writing files
        #[arg(long)]
        dry_run: bool,
    },

    /// Generate a story-driven task breakdown from the plan
    #[command(hide = true)]
    Tasks {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Workflow schema to use for DAG gate checks (default: the
        /// project's own default — see 'solidspec schemas')
        #[arg(long)]
        schema: Option<String>,

        /// Replace an existing tasks.md, losing its edits and checked tasks
        #[arg(long)]
        force: bool,
    },

    /// Execute tasks from the task breakdown
    #[command(hide = true)]
    Implement {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Multi-pass implementation (for iterative refinement)
        #[arg(long)]
        pass: Option<u32>,
    },

    /// Launch the APEX implementation workflow (Analyze-Plan-Execute-eXamine)
    #[command(hide = true)]
    Apex {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Sync completed tasks from the latest APEX execute log back into tasks.md
        #[arg(long)]
        sync: bool,

        /// Regenerate the .solidspec/apex-context.md file only, without printing instructions
        #[arg(long)]
        context_only: bool,

        /// Preview without writing files
        #[arg(long)]
        dry_run: bool,
    },

    /// Generate real failing tests for every acceptance criterion (TDD RED phase)
    #[command(hide = true)]
    TddTests {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Preview without writing files
        #[arg(long)]
        dry_run: bool,
    },

    /// Refactor implementation while keeping all tests GREEN (TDD REFACTOR phase)
    #[command(hide = true)]
    TddRefactor {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Preview without writing files
        #[arg(long)]
        dry_run: bool,
    },

    /// Generate test scaffolds from acceptance scenarios
    #[command(hide = true)]
    Tests {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Override auto-detected test framework (jest, pytest, cargo, go, generic)
        #[arg(long)]
        framework: Option<String>,

        /// Override test output directory
        #[arg(long)]
        output: Option<String>,

        /// Preview without writing files
        #[arg(long)]
        dry_run: bool,

        /// Replace the test files of earlier runs instead of keeping them
        #[arg(long)]
        force: bool,
    },

    /// Collect evidence satisfaction from implemented test scaffolds (IDSD workflow)
    #[command(hide = true)]
    Evidence {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Update intent.md Status based on satisfaction rate
        #[arg(long)]
        update: bool,
    },

    /// Validate cross-artifact consistency; writes analysis-report.md
    #[command(alias = "validate")]
    Analyze {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,
    },

    /// Review spec quality with preflight heuristics
    #[command(hide = true)]
    Review {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,
    },

    /// Generate a quality validation checklist
    #[command(hide = true)]
    Checklist {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Append to existing checklist instead of creating new
        #[arg(long)]
        append: bool,
    },

    /// Run the multi-agent SDD pipeline
    Pipeline {
        /// Feature ID (auto-detected if omitted; mutually exclusive with --new)
        feature_id: Option<String>,

        /// Create a new feature and run full pipeline
        #[arg(long, value_name = "DESCRIPTION")]
        new: Option<String>,

        /// Start from this phase
        #[arg(long)]
        from: Option<String>,

        /// Stop after this phase
        #[arg(long)]
        to: Option<String>,

        /// Run a single phase only
        #[arg(long)]
        only: Option<String>,

        /// Re-run phases even if artifacts exist
        #[arg(long)]
        force: bool,

        /// Preview without executing
        #[arg(long)]
        dry_run: bool,

        /// Skip user confirmation at handoff phases
        #[arg(long)]
        auto: bool,

        /// Scaffold only — skip AI agent invocation (generate templates without filling)
        #[arg(long)]
        no_agent: bool,

        /// Workflow schema to use (default: the project's own default — see
        /// 'solidspec schemas'; use intent-driven for IDSD)
        #[arg(long)]
        schema: Option<String>,
    },

    /// List all workflow schemas and their use cases
    Schemas,

    /// Manage workflow presets
    Preset {
        #[command(subcommand)]
        command: preset::PresetCommands,
    },

    /// Manage changes (delta specs) for brownfield modifications
    Change {
        #[command(subcommand)]
        command: change::ChangeCommands,
    },

    /// Manage extensions
    Extension {
        #[command(subcommand)]
        command: extension::ExtensionCommands,
    },

    /// Generate/validate an Open Knowledge Format (OKF) knowledge-graph
    /// bundle for this project (native — no external `okf-rs` binary)
    Okf {
        #[command(subcommand)]
        command: okf::OkfCommands,
    },

    /// Refresh templates and scripts after a SolidSpec update
    Upgrade {
        /// Skip confirmation prompts
        #[arg(long)]
        force: bool,
    },

    /// Generate shell completions
    Completions {
        /// Shell type: bash, zsh, fish, powershell
        shell: String,
    },

    /// Verify system prerequisites
    Check,

    /// Show artifact completion status for a feature (DAG-based)
    Status {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Workflow schema to use (default: the project's own default — see
        /// 'solidspec schemas')
        #[arg(long)]
        schema: Option<String>,
    },

    /// Run concurrent parallel fan-out review and produce a SHIP / HOLD decision
    Ship {
        /// Feature ID (e.g., 001) — auto-detected if omitted
        feature_id: Option<String>,

        /// Run only these lanes: comma-separated subset of code,security,tests,perf
        #[arg(long, value_delimiter = ',')]
        lane: Vec<String>,

        /// Exit with code 1 when decision is HOLD (for CI gates)
        #[arg(long)]
        fail_on_hold: bool,

        /// Override agent for the code review lane
        #[arg(long)]
        code_agent: Option<String>,

        /// Override agent for the security audit lane
        #[arg(long)]
        security_agent: Option<String>,

        /// Override agent for the test coverage lane
        #[arg(long)]
        tests_agent: Option<String>,

        /// Override agent for the performance lane
        #[arg(long)]
        perf_agent: Option<String>,

        /// Use heuristic checks only (no AI agents)
        #[arg(long)]
        no_agent: bool,

        /// Preview planned lanes without executing
        #[arg(long)]
        dry_run: bool,

        /// Per-lane timeout in seconds (default: 300)
        #[arg(long, default_value = "300")]
        timeout: u64,

        /// Treat timed-out lanes as non-blocking
        #[arg(long)]
        ignore_timeout: bool,
    },
}

/// Resolve an optional `--schema` flag to the schema a command should
/// actually run: the flag's value when given, otherwise the current
/// project's own stored default (`solidspec.toml`'s `[pipeline].schema`,
/// set by `solidspec init --schema <name>` — see
/// `config::project_default_schema`), falling back to "spec-driven" when no
/// project is found at all (e.g. commands run outside any SolidSpec
/// project, same as before this existed).
fn resolved_schema(schema: Option<String>) -> String {
    schema.unwrap_or_else(|| {
        let cwd = std::env::current_dir().unwrap_or_default();
        crate::config::project_default_schema(&cwd)
    })
}

pub fn run(cli: Cli) -> Result<()> {
    // Logger already initialized in main() based on --debug flag

    match cli.command {
        Commands::Init {
            name,
            here,
            no_git,
            force,
            agent,
            schema,
        } => init::run(name, here, no_git, force, agent, schema),
        Commands::Go {
            description,
            no_agent,
        } => go::run(&description, no_agent),
        Commands::Continue {
            feature_id,
            no_agent,
        } => continue_cmd::run(feature_id.as_deref(), no_agent),
        Commands::Intent { title, feature } => intent::run(&title, feature.as_deref()),
        Commands::Specify { feature_name } => specify::run(&feature_name),
        Commands::Clarify { feature_id } => clarify::run(feature_id.as_deref()),
        Commands::Plan { feature_id, force } => plan::run(feature_id.as_deref(), force),
        Commands::SecurityReview {
            feature_id,
            dry_run,
        } => security_review::run(feature_id.as_deref(), dry_run),
        Commands::Tasks {
            feature_id,
            schema,
            force,
        } => tasks::run(feature_id.as_deref(), &resolved_schema(schema), force),
        Commands::Implement { feature_id, pass } => implement::run(feature_id.as_deref(), pass),
        Commands::Apex {
            feature_id,
            sync,
            context_only,
            dry_run,
        } => apex::run(feature_id.as_deref(), sync, context_only, dry_run),
        Commands::TddTests {
            feature_id,
            dry_run,
        } => tdd_tests::run(feature_id.as_deref(), dry_run),
        Commands::TddRefactor {
            feature_id,
            dry_run,
        } => tdd_refactor::run(feature_id.as_deref(), dry_run),
        Commands::Tests {
            feature_id,
            framework,
            output,
            dry_run,
            force,
        } => tests_cmd::run(
            feature_id.as_deref(),
            framework.as_deref(),
            output.as_deref(),
            dry_run,
            force,
        ),
        Commands::Evidence { feature_id, update } => evidence::run(feature_id.as_deref(), update),
        Commands::Analyze { feature_id } => analyze::run(feature_id.as_deref()),
        Commands::Review { feature_id } => review::run(feature_id.as_deref()),
        Commands::Checklist { feature_id, append } => checklist::run(feature_id.as_deref(), append),
        Commands::Pipeline {
            feature_id,
            new,
            from,
            to,
            only,
            force,
            dry_run,
            auto,
            no_agent,
            schema,
        } => pipeline::run(
            feature_id.as_deref(),
            new.as_deref(),
            from.as_deref(),
            to.as_deref(),
            only.as_deref(),
            force,
            dry_run,
            auto,
            no_agent,
            &resolved_schema(schema),
        ),
        Commands::Schemas => schemas::run(),
        Commands::Preset { command } => preset::run(command),
        Commands::Change { command } => change::run(command),
        Commands::Extension { command } => extension::run(command),
        Commands::Okf { command } => okf::run(command),
        Commands::Upgrade { force } => upgrade::run(force),
        Commands::Completions { shell } => completions::run(&shell),
        Commands::Check => check::run(),
        Commands::Status { feature_id, schema } => {
            status::run(feature_id.as_deref(), &resolved_schema(schema))
        }
        Commands::Ship {
            feature_id,
            lane,
            fail_on_hold,
            code_agent,
            security_agent,
            tests_agent,
            perf_agent,
            no_agent,
            dry_run,
            timeout,
            ignore_timeout,
        } => ship::run(
            feature_id.as_deref(),
            lane,
            fail_on_hold,
            code_agent,
            tests_agent,
            security_agent,
            perf_agent,
            no_agent,
            dry_run,
            timeout,
            ignore_timeout,
        ),
    }
}
