//! DAG-based artifact graph engine.
//!
//! Replaces the linear pipeline with a dependency graph where artifacts
//! can be created in any order as long as their prerequisites are met.
//! Uses Kahn's algorithm for topological sort and filesystem-based
//! completion detection.

use super::pipeline::{PhaseType, phase_type};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

/// A single artifact in the workflow graph.
#[derive(Debug, Clone)]
pub struct ArtifactNode {
    /// Unique identifier (e.g., "spec", "plan", "tasks")
    pub id: String,
    /// Glob patterns for output files (e.g., "spec.md", "tests/*")
    pub generates: Vec<String>,
    /// IDs of artifacts that must be completed first
    pub requires: Vec<String>,
    /// Human-readable instruction for creating this artifact. Parsed from
    /// every schema.yaml today but not yet consulted by any CLI command —
    /// phase prompts are still hardcoded per-phase (see `agents/invoker.rs`'s
    /// `build_phase_prompt`, `agents/registry.rs`'s command bodies). Reserved
    /// for a future schema-driven prompt/pipeline (`filter_phases` and
    /// `execute_phase` in `core/pipeline.rs` / `cli/pipeline.rs` have the
    /// same gap — see the P1.1 follow-up note in docs/graph/CODE_REVIEW.md).
    #[allow(dead_code)]
    pub instruction: String,
    /// Optional template name to scaffold before instruction. Same status as
    /// `instruction` above — parsed but not yet consulted; `cli/specify.rs`
    /// etc. hardcode their template name per schema type instead.
    #[allow(dead_code)]
    pub template: Option<String>,
}

/// Directed acyclic graph of workflow artifacts.
#[derive(Debug, Clone)]
pub struct ArtifactGraph {
    pub nodes: HashMap<String, ArtifactNode>,
    /// Edges: (prerequisite_id, dependent_id) — prerequisite must complete first
    edges: Vec<(String, String)>,
}

/// Possible states for an artifact in the workflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactState {
    /// Dependencies not yet met — cannot start
    Blocked { missing_deps: Vec<String> },
    /// All deps done, file not yet generated — ready to create
    Ready,
    /// Output file exists — artifact is complete
    Done,
}

impl ArtifactGraph {
    /// Build a graph from a list of artifact nodes. Validates for duplicate
    /// IDs and references to nonexistent dependencies.
    pub fn new(nodes: Vec<ArtifactNode>) -> Result<Self, String> {
        let mut node_map = HashMap::new();
        let mut edges = Vec::new();

        for node in &nodes {
            if node_map.contains_key(&node.id) {
                return Err(format!("Duplicate artifact ID: {}", node.id));
            }
            node_map.insert(node.id.clone(), node.clone());

            for req in &node.requires {
                if !nodes.iter().any(|n| n.id == *req) {
                    return Err(format!(
                        "Artifact '{}' depends on unknown artifact '{}'",
                        node.id, req
                    ));
                }
                edges.push((req.clone(), node.id.clone()));
            }
        }

        Ok(Self {
            nodes: node_map,
            edges,
        })
    }

    /// Get an artifact by ID.
    pub fn get(&self, id: &str) -> Option<&ArtifactNode> {
        self.nodes.get(id)
    }

    /// Kahn's algorithm: returns artifacts in topological build order.
    /// Returns an error if the graph contains a cycle.
    pub fn topological_order(&self) -> Result<Vec<&ArtifactNode>, String> {
        let mut in_degree: HashMap<&str, usize> = HashMap::new();
        for id in self.nodes.keys() {
            in_degree.insert(id.as_str(), 0);
        }
        for (_prereq, dependent) in &self.edges {
            *in_degree.get_mut(dependent.as_str()).unwrap() += 1;
        }

        // Seed the queue with every zero-in-degree ("root") node, sorted by
        // id for determinism: `in_degree` is a HashMap, whose iteration
        // order is randomized per process, so an unsorted seed would make
        // `first_ready`'s tie-break among several simultaneously-ready root
        // artifacts (a custom multi-root schema) flip between runs with no
        // state change on disk. Every built-in schema has a single root, so
        // this only matters for project-local `.solidspec/workflows/`
        // schemas with more than one no-`requires` artifact.
        let mut roots: Vec<&str> = in_degree
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(&id, _)| id)
            .collect();
        roots.sort_unstable();
        let mut queue: VecDeque<&str> = roots.into_iter().collect();

        let mut order = Vec::new();
        while let Some(id) = queue.pop_front() {
            order.push(self.nodes.get(id).unwrap());

            for (prereq, dependent) in &self.edges {
                if *prereq == id {
                    let deg = in_degree.get_mut(dependent.as_str()).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(dependent);
                    }
                }
            }
        }

        if order.len() != self.nodes.len() {
            return Err("Cycle detected in artifact graph".into());
        }

        Ok(order)
    }

    /// The first artifact (in topological order) whose state is `Ready` —
    /// i.e. what a "Next: solidspec X" hint should point at
    /// (docs/simplification-study-openspec.md item #7). `None` when nothing
    /// is ready (everything done, or everything blocked — the latter would
    /// mean a broken schema, since a fresh graph always has at least one
    /// no-dependency artifact ready).
    ///
    /// `ship` is never suggested while a code-writing phase (`implement`,
    /// `apex`, `tdd-tests`, `tdd-refactor`) is unfinished: schemas
    /// declare it as requiring only `analyze` and `review`, which can both be
    /// done before any code is written.
    pub fn first_ready(&self, states: &HashMap<String, ArtifactState>) -> Option<&ArtifactNode> {
        let order = self.topological_order().ok()?;
        let code_pending = states.iter().any(|(id, state)| {
            phase_type(id) == PhaseType::Handoff && *state != ArtifactState::Done
        });
        order.into_iter().find(|node| {
            states.get(&node.id) == Some(&ArtifactState::Ready)
                && !(code_pending && node.id == "ship")
        })
    }

    /// Determine the state of each artifact given a set of completed artifact IDs.
    pub fn compute_states(&self, completed: &HashSet<String>) -> HashMap<String, ArtifactState> {
        let mut states = HashMap::new();

        for (id, node) in &self.nodes {
            if completed.contains(id) {
                states.insert(id.clone(), ArtifactState::Done);
            } else {
                let missing_deps: Vec<String> = node
                    .requires
                    .iter()
                    .filter(|req| !completed.contains(*req))
                    .cloned()
                    .collect();

                if missing_deps.is_empty() {
                    states.insert(id.clone(), ArtifactState::Ready);
                } else {
                    states.insert(id.clone(), ArtifactState::Blocked { missing_deps });
                }
            }
        }

        states
    }

    /// Check which artifacts are complete based on filesystem state.
    /// An artifact is considered Done if all of its `generates` glob patterns
    /// match at least one file under the feature directory.
    pub fn detect_completion(&self, feature_dir: &Path) -> HashSet<String> {
        self.nodes
            .iter()
            .filter(|(id, node)| {
                match id.as_str() {
                    // `implement` declares tasks.md, which already exists once
                    // `tasks` ran: only its checkboxes tell whether the work
                    // is done.
                    "implement" => {
                        Self::generates_present(node, feature_dir) && all_tasks_checked(feature_dir)
                    }
                    "apex" => apex_finished(feature_dir),
                    "tdd-refactor" => {
                        Self::generates_present(node, feature_dir)
                            && super::tdd::refactor_finished(feature_dir)
                    }
                    _ => Self::generates_present(node, feature_dir),
                }
            })
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// True when every `generates` pattern declared on `node` is present
    /// under `feature_dir`: a plain path must exist, a glob (`*`) pattern
    /// must match at least one file, and a trailing-slash directory pattern
    /// must exist and be non-empty.
    pub fn generates_present(node: &ArtifactNode, feature_dir: &Path) -> bool {
        node.generates.iter().all(|pattern| {
            let path = feature_dir.join(pattern);
            if pattern.contains('*') {
                // Glob: at least one entry in the pattern's directory must
                // match the filename component (only `*` wildcards supported).
                let (dir, file_pattern) = match pattern.rsplit_once('/') {
                    Some((d, f)) => (feature_dir.join(d), f),
                    None => (feature_dir.to_path_buf(), pattern.as_str()),
                };
                std::fs::read_dir(&dir)
                    .map(|entries| {
                        entries
                            .flatten()
                            .any(|e| glob_matches(&e.file_name().to_string_lossy(), file_pattern))
                    })
                    .unwrap_or(false)
            } else if pattern.ends_with('/') {
                // Directory pattern: require the directory to exist and be non-empty
                // (an empty directory means the agent hasn't written any test files yet)
                path.exists()
                    && std::fs::read_dir(&path)
                        .map(|mut d| d.next().is_some())
                        .unwrap_or(false)
            } else {
                path.exists()
            }
        })
    }
}

/// True when `tasks.md` exists and has no open `- [ ] T...` task left.
pub fn all_tasks_checked(feature_dir: &Path) -> bool {
    std::fs::read_to_string(feature_dir.join("tasks.md"))
        .is_ok_and(|content| super::task_generator::count_tasks(&content).0 == 0)
}

/// True when an APEX run saved under `apex/` reached its last step, or every
/// task is checked: runs are only saved there on request, while the APEX
/// command always has the agent check tasks off.
pub fn apex_finished(feature_dir: &Path) -> bool {
    let finished_run = std::fs::read_dir(feature_dir.join("apex")).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|run| run.path().join("09-finish.md").exists())
    });
    finished_run || all_tasks_checked(feature_dir)
}

/// Match a file name against a simple glob pattern where `*` matches any
/// (possibly empty) sequence of characters. No other wildcards are supported.
fn glob_matches(name: &str, pattern: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return name == pattern;
    }

    let mut remaining = name;

    // First literal segment must anchor at the start.
    let first = parts[0];
    if !remaining.starts_with(first) {
        return false;
    }
    remaining = &remaining[first.len()..];

    // Middle segments match greedily left-to-right.
    for part in &parts[1..parts.len() - 1] {
        if part.is_empty() {
            continue;
        }
        match remaining.find(part) {
            Some(i) => remaining = &remaining[i + part.len()..],
            None => return false,
        }
    }

    // Last literal segment must anchor at the end of what's left.
    remaining.ends_with(parts[parts.len() - 1])
}

// ── Traceability graph ──────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceLinkType {
    IntentToRequirement,
    RequirementToTask,
    TaskToTest,
}

#[derive(Debug, Clone)]
pub struct TraceLink {
    pub from_id: String,
    pub to_id: String,
    pub link_type: TraceLinkType,
}

/// Full traceability graph: Intent → Requirement → Task → Test.
#[derive(Debug, Clone)]
pub struct TraceGraph {
    pub links: Vec<TraceLink>,
    /// FR-XXX identifiers that appear in spec but have no task referencing them.
    pub orphaned_requirements: Vec<String>,
    /// FR-XXX → short description from spec.md
    pub requirement_texts: HashMap<String, String>,
    /// T-number → first line of task description from tasks.md
    pub task_texts: HashMap<String, String>,
}

impl TraceGraph {
    pub fn tasks_for_req(&self, req_id: &str) -> Vec<&str> {
        self.links
            .iter()
            .filter(|l| l.link_type == TraceLinkType::RequirementToTask && l.from_id == req_id)
            .map(|l| l.to_id.as_str())
            .collect()
    }

    pub fn tests_for_task(&self, task_id: &str) -> Vec<&str> {
        self.links
            .iter()
            .filter(|l| l.link_type == TraceLinkType::TaskToTest && l.from_id == task_id)
            .map(|l| l.to_id.as_str())
            .collect()
    }

    /// Render the chain as an ASCII tree string.
    pub fn format_tree(&self) -> String {
        let mut out = String::from("## Traceability Chain\n\n");

        let mut fr_ids: Vec<&str> = self.requirement_texts.keys().map(|s| s.as_str()).collect();
        fr_ids.sort();

        let intent_id = self
            .links
            .iter()
            .find(|l| l.link_type == TraceLinkType::IntentToRequirement)
            .map(|l| l.from_id.as_str());

        if let Some(iid) = intent_id {
            out.push_str(&format!("{iid}\n"));
        }

        for (i, fr_id) in fr_ids.iter().enumerate() {
            let is_last_fr = i == fr_ids.len() - 1;
            let fr_connector = if intent_id.is_some() {
                if is_last_fr {
                    "└── "
                } else {
                    "├── "
                }
            } else {
                ""
            };
            let fr_continuation = if intent_id.is_some() {
                if is_last_fr { "    " } else { "│   " }
            } else {
                ""
            };

            let fr_text = self
                .requirement_texts
                .get(*fr_id)
                .cloned()
                .unwrap_or_default();
            let orphaned = self.orphaned_requirements.contains(&fr_id.to_string());

            if orphaned {
                out.push_str(&format!("{fr_connector}{fr_id}  {fr_text}  ← no task\n"));
                continue;
            }

            out.push_str(&format!("{fr_connector}{fr_id}  {fr_text}\n"));

            let tasks = self.tasks_for_req(fr_id);
            for (j, task_id) in tasks.iter().enumerate() {
                let is_last_task = j == tasks.len() - 1;
                let task_connector = if is_last_task {
                    "└── "
                } else {
                    "├── "
                };
                let task_continuation = if is_last_task { "    " } else { "│   " };
                let task_text = self.task_texts.get(*task_id).cloned().unwrap_or_default();

                out.push_str(&format!(
                    "{fr_continuation}{task_connector}{task_id}  {task_text}\n"
                ));

                let tests = self.tests_for_task(task_id);
                for test_file in &tests {
                    out.push_str(&format!(
                        "{fr_continuation}{task_continuation}└── {test_file}\n"
                    ));
                }
            }
        }

        out
    }
}

// ── Regex patterns for trace parsing ────────────────────────────────────────

static INTENT_ID_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\*\*Intent ID\*\*:\s*(INT-\d+)").expect("invalid intent ID regex")
});
static FR_DEF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*(FR-\d{3})\*\*:\s*(.+)").expect("invalid FR def regex"));
static TASK_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*-\s+\[[ xX]\]\s+(T\d+)\s*(.*)").expect("invalid task line regex")
});
static FR_IN_TASK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bFR-\d{3}\b").expect("invalid FR-in-task regex"));
// Accept any T\d+ (not just 3+ digits) so T5/T25 in test files match T005/T025 in tasks.md
// after left-pad normalisation.
static TASK_IN_TEST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bT(\d+)\b").expect("invalid task-in-test regex"));

/// Build a full Intent → Requirement → Task → Test traceability graph
/// for a feature directory. Returns `None` when `spec.md` is absent.
pub fn build_trace_graph(feature_dir: &Path) -> Option<TraceGraph> {
    let spec_path = feature_dir.join("spec.md");
    if !spec_path.exists() {
        return None;
    }
    let spec_content = std::fs::read_to_string(&spec_path).ok()?;

    // Intent ID
    let intent_id: Option<String> = {
        let intent_path = feature_dir.join("intent.md");
        if intent_path.exists() {
            std::fs::read_to_string(&intent_path)
                .ok()
                .and_then(|c| INTENT_ID_RE.captures(&c).map(|caps| caps[1].to_string()))
        } else {
            None
        }
    };

    // FR-XXX → description from spec
    let mut requirement_texts: HashMap<String, String> = HashMap::new();
    for caps in FR_DEF_RE.captures_iter(&spec_content) {
        requirement_texts.insert(caps[1].to_string(), caps[2].trim().to_string());
    }
    let fr_ids: Vec<String> = {
        let mut v: Vec<String> = requirement_texts.keys().cloned().collect();
        v.sort();
        v
    };

    // Tasks: task_id → Vec<FR-XXX referenced>, plus task descriptions
    let tasks_path = feature_dir.join("tasks.md");
    let mut task_fr_links: Vec<(String, Vec<String>)> = Vec::new();
    let mut task_texts: HashMap<String, String> = HashMap::new();
    if tasks_path.exists()
        && let Ok(content) = std::fs::read_to_string(&tasks_path)
    {
        for line in content.lines() {
            if let Some(caps) = TASK_LINE_RE.captures(line) {
                let task_id = caps[1].to_string();
                let task_desc = caps[2].trim().to_string();
                // Dedup so a task that mentions the same FR twice (e.g. in a comment)
                // does not produce duplicate RequirementToTask links.
                let frs: Vec<String> = {
                    let mut seen = HashSet::new();
                    FR_IN_TASK_RE
                        .find_iter(&task_desc)
                        .filter_map(|m| {
                            let fr = m.as_str().to_string();
                            seen.insert(fr.clone()).then_some(fr)
                        })
                        .collect()
                };
                task_texts.insert(task_id.clone(), task_desc);
                task_fr_links.push((task_id, frs));
            }
        }
    }

    // Test files: file_name → Vec<task IDs mentioned in content>
    let tests_dir = feature_dir.join("tests");
    let mut test_task_links: Vec<(String, Vec<String>)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&tests_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !super::test_generator::is_test_file(&path) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if let Ok(content) = std::fs::read_to_string(&path) {
                let task_refs: Vec<String> = {
                    let mut seen = HashSet::new();
                    TASK_IN_TEST_RE
                        .captures_iter(&content)
                        .filter_map(|c| {
                            let digits = &c[1];
                            // Normalise to T001 format (left-pad to 3 digits minimum)
                            let padded = if digits.len() < 3 {
                                format!("{:0>3}", digits)
                            } else {
                                digits.to_string()
                            };
                            let id = format!("T{padded}");
                            seen.insert(id.clone()).then_some(id)
                        })
                        .collect()
                };
                if !task_refs.is_empty() {
                    test_task_links.push((name, task_refs));
                }
            }
        }
    }

    // Build links
    let mut links: Vec<TraceLink> = Vec::new();

    // Intent → FR
    if let Some(ref iid) = intent_id {
        for fr in &fr_ids {
            links.push(TraceLink {
                from_id: iid.clone(),
                to_id: fr.clone(),
                link_type: TraceLinkType::IntentToRequirement,
            });
        }
    }

    // FR → Task
    for (task_id, task_frs) in &task_fr_links {
        for fr in task_frs {
            if requirement_texts.contains_key(fr) {
                links.push(TraceLink {
                    from_id: fr.clone(),
                    to_id: task_id.clone(),
                    link_type: TraceLinkType::RequirementToTask,
                });
            }
        }
    }

    // Task → Test
    for (test_name, task_ids) in &test_task_links {
        for task_id in task_ids {
            links.push(TraceLink {
                from_id: task_id.clone(),
                to_id: test_name.clone(),
                link_type: TraceLinkType::TaskToTest,
            });
        }
    }

    // Orphaned FRs: present in spec but not referenced by any task
    let fr_with_task: HashSet<&str> = links
        .iter()
        .filter(|l| l.link_type == TraceLinkType::RequirementToTask)
        .map(|l| l.from_id.as_str())
        .collect();

    let orphaned_requirements: Vec<String> = fr_ids
        .iter()
        .filter(|fr| !fr_with_task.contains(fr.as_str()))
        .cloned()
        .collect();

    Some(TraceGraph {
        links,
        orphaned_requirements,
        requirement_texts,
        task_texts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn spec_driven_graph() -> ArtifactGraph {
        ArtifactGraph::new(vec![
            ArtifactNode {
                id: "spec".into(),
                generates: vec!["spec.md".into()],
                requires: vec![],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "clarify".into(),
                generates: vec!["spec.md".into()],
                requires: vec!["spec".into()],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "plan".into(),
                generates: vec!["plan.md".into()],
                requires: vec!["spec".into()],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "tasks".into(),
                generates: vec!["tasks.md".into()],
                requires: vec!["spec".into(), "plan".into()],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "tests".into(),
                generates: vec!["tests/".into()],
                requires: vec!["spec".into()],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "implement".into(),
                generates: vec!["tasks.md".into()],
                requires: vec!["tasks".into()],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "analyze".into(),
                generates: vec!["analysis-report.md".into()],
                requires: vec!["spec".into()],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "review".into(),
                generates: vec!["review-report.md".into()],
                requires: vec!["spec".into()],
                instruction: "".into(),
                template: None,
            },
        ])
        .expect("valid graph")
    }

    #[test]
    fn default_graph_has_eight_artifacts() {
        let graph = spec_driven_graph();
        assert_eq!(graph.nodes.len(), 8);
    }

    #[test]
    fn topological_order_starts_with_no_dependency_artifacts() {
        let graph = spec_driven_graph();
        let order = graph.topological_order().unwrap();
        assert_eq!(order[0].id, "spec");
    }

    /// A schema with two independent root artifacts (neither `requires`s
    /// anything) — e.g. a project-local `.solidspec/workflows/` override
    /// could define this. Regression test for the root-seeding queue being
    /// built from `HashMap` iteration order (randomized per process): the
    /// first two elements must come back in the same (sorted-by-id) order
    /// every time, not flip between calls with no state change on disk.
    fn two_root_graph() -> ArtifactGraph {
        ArtifactGraph::new(vec![
            ArtifactNode {
                id: "spec".into(),
                generates: vec!["spec.md".into()],
                requires: vec![],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "notes".into(),
                generates: vec!["notes.md".into()],
                requires: vec![],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "plan".into(),
                generates: vec!["plan.md".into()],
                requires: vec!["spec".into(), "notes".into()],
                instruction: "".into(),
                template: None,
            },
        ])
        .expect("valid graph")
    }

    #[test]
    fn topological_order_is_deterministic_across_multiple_roots() {
        // Sorted by id: "notes" < "spec" — this must hold on every call.
        for _ in 0..50 {
            let graph = two_root_graph();
            let order = graph.topological_order().unwrap();
            assert_eq!(
                (order[0].id.as_str(), order[1].id.as_str()),
                ("notes", "spec"),
                "root ordering must not depend on HashMap iteration order"
            );
        }
    }

    #[test]
    fn first_ready_is_deterministic_across_multiple_roots() {
        for _ in 0..50 {
            let graph = two_root_graph();
            let states = graph.compute_states(&HashSet::new());
            assert_eq!(graph.first_ready(&states).unwrap().id, "notes");
        }
    }

    #[test]
    fn first_ready_on_fresh_project_is_the_root_artifact() {
        let graph = spec_driven_graph();
        let states = graph.compute_states(&HashSet::new());
        assert_eq!(graph.first_ready(&states).unwrap().id, "spec");
    }

    #[test]
    fn first_ready_advances_as_artifacts_complete() {
        let graph = spec_driven_graph();
        let completed: HashSet<String> = ["spec".into()].into_iter().collect();
        let states = graph.compute_states(&completed);
        // clarify, plan, tests, analyze, review all become ready once spec is
        // done; topological order picks the first of those deterministically.
        let ready = graph.first_ready(&states).unwrap();
        assert_ne!(ready.id, "spec");
        assert!(
            graph
                .get(&ready.id)
                .unwrap()
                .requires
                .contains(&"spec".to_string())
        );
    }

    #[test]
    fn first_ready_is_none_when_everything_is_done() {
        let graph = spec_driven_graph();
        let completed: HashSet<String> = graph.nodes.keys().cloned().collect();
        let states = graph.compute_states(&completed);
        assert!(graph.first_ready(&states).is_none());
    }

    #[test]
    fn tasks_requires_spec_and_plan() {
        let graph = spec_driven_graph();
        let tasks = graph.get("tasks").unwrap();
        assert!(tasks.requires.contains(&"spec".to_string()));
        assert!(tasks.requires.contains(&"plan".to_string()));
    }

    #[test]
    fn compute_states_shows_blocked_when_deps_missing() {
        let graph = spec_driven_graph();
        let completed = HashSet::from(["spec".to_string()]);
        let states = graph.compute_states(&completed);

        assert_eq!(states.get("plan").unwrap(), &ArtifactState::Ready);
        match states.get("tasks").unwrap() {
            ArtifactState::Blocked { missing_deps } => {
                assert!(missing_deps.contains(&"plan".to_string()));
            }
            _ => panic!("tasks should be blocked"),
        }
    }

    #[test]
    fn detect_completion_finds_existing_files() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("spec.md"), "# Spec").unwrap();
        std::fs::write(dir.path().join("plan.md"), "# Plan").unwrap();

        let graph = spec_driven_graph();
        let completed = graph.detect_completion(dir.path());
        assert!(completed.contains("spec"));
        assert!(completed.contains("plan"));
        assert!(!completed.contains("tasks"));
    }

    #[test]
    fn detect_completion_empty_trailing_slash_dir_is_incomplete() {
        // An empty `tests/` directory must NOT count as the artifact being complete.
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("spec.md"), "# Spec").unwrap();
        std::fs::create_dir(dir.path().join("tests")).unwrap(); // empty dir

        let graph = spec_driven_graph();
        let completed = graph.detect_completion(dir.path());
        assert!(
            !completed.contains("tests"),
            "tests artifact must not be complete when tests/ dir is empty"
        );
    }

    #[test]
    fn detect_completion_nonempty_trailing_slash_dir_is_complete() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("spec.md"), "# Spec").unwrap();
        let tests_dir = dir.path().join("tests");
        std::fs::create_dir(&tests_dir).unwrap();
        std::fs::write(tests_dir.join("auth_test.rs"), "// test").unwrap();

        let graph = spec_driven_graph();
        let completed = graph.detect_completion(dir.path());
        assert!(
            completed.contains("tests"),
            "tests artifact must be complete when tests/ dir has files"
        );
    }

    #[test]
    fn all_artifacts_in_default_graph_are_reachable() {
        let graph = spec_driven_graph();
        let order = graph.topological_order().unwrap();
        assert_eq!(order.len(), 8);
        let ids: HashSet<_> = order.iter().map(|n| n.id.as_str()).collect();
        assert!(ids.contains("spec"));
        assert!(ids.contains("clarify"));
        assert!(ids.contains("plan"));
        assert!(ids.contains("tasks"));
        assert!(ids.contains("tests"));
        assert!(ids.contains("implement"));
        assert!(ids.contains("analyze"));
        assert!(ids.contains("review"));
    }

    #[test]
    fn implement_is_complete_only_once_every_task_is_checked() {
        let dir = TempDir::new().unwrap();
        for file in [
            "spec.md",
            "plan.md",
            "analysis-report.md",
            "review-report.md",
        ] {
            std::fs::write(dir.path().join(file), "x").unwrap();
        }
        let schema =
            crate::core::schema::WorkflowSchema::parse(crate::core::schema::builtin::SPEC_DRIVEN)
                .unwrap();
        let graph = schema.into_graph().unwrap();
        std::fs::create_dir(dir.path().join("tests")).unwrap();
        std::fs::write(dir.path().join("tests/a.txt"), "x").unwrap();

        std::fs::write(dir.path().join("tasks.md"), "- [x] T001 a\n- [ ] T002 b\n").unwrap();
        let completed = graph.detect_completion(dir.path());
        assert!(completed.contains("tasks"));
        assert!(!completed.contains("implement"));
        let states = graph.compute_states(&completed);
        assert_eq!(graph.first_ready(&states).unwrap().id, "implement");

        std::fs::write(
            dir.path().join("tasks.md"),
            "## Format: `- [ ] T### Description`\n- [x] T001 a\n- [x] T002 b\n",
        )
        .unwrap();
        let completed = graph.detect_completion(dir.path());
        assert!(completed.contains("implement"));
        let states = graph.compute_states(&completed);
        assert_eq!(graph.first_ready(&states).unwrap().id, "ship");
    }

    #[test]
    fn ship_waits_for_every_code_writing_phase() {
        use crate::core::schema::{WorkflowSchema, builtin};
        let next = |yaml: &str, dir: &Path| {
            let graph = WorkflowSchema::parse(yaml).unwrap().into_graph().unwrap();
            let states = graph.compute_states(&graph.detect_completion(dir));
            graph.first_ready(&states).unwrap().id.clone()
        };
        let feature = |tasks: &str| {
            let dir = TempDir::new().unwrap();
            for file in [
                "spec.md",
                "plan.md",
                "analysis-report.md",
                "review-report.md",
            ] {
                std::fs::write(dir.path().join(file), "x").unwrap();
            }
            std::fs::write(dir.path().join("tasks.md"), tasks).unwrap();
            std::fs::create_dir(dir.path().join("tests")).unwrap();
            dir
        };

        // APEX: an unfinished saved run isn't enough, a finished one is, and
        // so are checked tasks when the run wasn't saved.
        let dir = feature("- [ ] T001 a\n");
        std::fs::write(dir.path().join("tests/a.txt"), "x").unwrap();
        assert_eq!(next(builtin::APEX_DRIVEN, dir.path()), "apex");
        let run = dir.path().join("apex/run-001");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(run.join("03-execute.md"), "x").unwrap();
        assert_eq!(next(builtin::APEX_DRIVEN, dir.path()), "apex");
        std::fs::write(run.join("09-finish.md"), "x").unwrap();
        assert_eq!(next(builtin::APEX_DRIVEN, dir.path()), "ship");
        let dir = feature("- [x] T001 a\n");
        std::fs::write(dir.path().join("tests/a.txt"), "x").unwrap();
        assert_eq!(next(builtin::APEX_DRIVEN, dir.path()), "ship");

        // TDD: checked tasks don't make up for missing tests or refactoring.
        let dir = feature("- [x] T001 a\n");
        assert_eq!(next(builtin::TDD_DRIVEN, dir.path()), "tdd-tests");
        std::fs::write(dir.path().join("tests/a.txt"), "x").unwrap();
        std::fs::write(dir.path().join("tdd-red-report.md"), "x").unwrap();
        assert_eq!(next(builtin::TDD_DRIVEN, dir.path()), "tdd-refactor");
        std::fs::write(dir.path().join("tdd-refactor-report.md"), "x").unwrap();
        assert_eq!(next(builtin::TDD_DRIVEN, dir.path()), "ship");
    }

    #[test]
    fn glob_matches_star_patterns() {
        assert!(glob_matches("spec.md", "*.md"));
        assert!(glob_matches("anything", "*"));
        assert!(glob_matches("api-v2.md", "api-*.md"));
        assert!(!glob_matches("spec.txt", "*.md"));
        assert!(!glob_matches("api.md", "api-*.md"));
        // No wildcard → exact match only
        assert!(glob_matches("spec.md", "spec.md"));
        assert!(!glob_matches("spec.md.bak", "spec.md"));
    }

    #[test]
    fn detect_completion_glob_requires_matching_file() {
        // A `*.md` pattern must NOT be satisfied by unrelated files in the dir.
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("notes.txt"), "not markdown").unwrap();

        let graph = ArtifactGraph::new(vec![ArtifactNode {
            id: "docs".into(),
            generates: vec!["*.md".into()],
            requires: vec![],
            instruction: "".into(),
            template: None,
        }])
        .unwrap();

        let completed = graph.detect_completion(dir.path());
        assert!(
            !completed.contains("docs"),
            "*.md must not match a dir containing only .txt files"
        );

        std::fs::write(dir.path().join("report.md"), "# md").unwrap();
        let completed = graph.detect_completion(dir.path());
        assert!(completed.contains("docs"));
    }

    #[test]
    fn detect_completion_glob_in_subdirectory() {
        let dir = TempDir::new().unwrap();
        let contracts = dir.path().join("contracts");
        std::fs::create_dir(&contracts).unwrap();
        std::fs::write(contracts.join("readme.txt"), "x").unwrap();

        let graph = ArtifactGraph::new(vec![ArtifactNode {
            id: "contracts".into(),
            generates: vec!["contracts/*.md".into()],
            requires: vec![],
            instruction: "".into(),
            template: None,
        }])
        .unwrap();

        assert!(!graph.detect_completion(dir.path()).contains("contracts"));

        std::fs::write(contracts.join("api.md"), "# api").unwrap();
        assert!(graph.detect_completion(dir.path()).contains("contracts"));
    }

    #[test]
    fn duplicate_artifact_id_errors() {
        let nodes = vec![
            ArtifactNode {
                id: "spec".into(),
                generates: vec!["a.md".into()],
                requires: vec![],
                instruction: "".into(),
                template: None,
            },
            ArtifactNode {
                id: "spec".into(),
                generates: vec!["b.md".into()],
                requires: vec![],
                instruction: "".into(),
                template: None,
            },
        ];
        assert!(ArtifactGraph::new(nodes).is_err());
    }

    #[test]
    fn unknown_dependency_errors() {
        let nodes = vec![ArtifactNode {
            id: "spec".into(),
            generates: vec!["spec.md".into()],
            requires: vec!["nonexistent".into()],
            instruction: "".into(),
            template: None,
        }];
        assert!(ArtifactGraph::new(nodes).is_err());
    }

    // ── build_trace_graph() tests ────────────────────────────────────────────

    fn write(dir: &std::path::Path, name: &str, content: &str) {
        if let Some(parent) = dir.join(name).parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(dir.join(name), content).unwrap();
    }

    const SPEC_WITH_TWO_FRS: &str = "\
## Requirements\n\
- **FR-001**: System MUST authenticate users via email\n\
- **FR-002**: System MUST allow password resets\n";

    const TASKS_WITH_FR_REF: &str = "\
- [ ] T001 Setup project [FR-001]\n\
- [ ] T002 Implement authentication module [FR-001]\n\
- [ ] T003 Add email service [FR-002]\n";

    const TASKS_NO_FR_REF: &str = "\
- [ ] T001 Setup project\n\
- [ ] T002 Implement things\n";

    #[test]
    fn no_spec_returns_none() {
        let dir = TempDir::new().unwrap();
        assert!(build_trace_graph(dir.path()).is_none());
    }

    #[test]
    fn extracts_fr_ids_from_spec() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        let tg = build_trace_graph(dir.path()).unwrap();
        assert!(tg.requirement_texts.contains_key("FR-001"));
        assert!(tg.requirement_texts.contains_key("FR-002"));
        assert_eq!(tg.requirement_texts.len(), 2);
    }

    #[test]
    fn all_frs_orphaned_when_no_tasks_md() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        let tg = build_trace_graph(dir.path()).unwrap();
        assert_eq!(tg.orphaned_requirements.len(), 2);
        assert!(tg.orphaned_requirements.contains(&"FR-001".to_string()));
        assert!(tg.orphaned_requirements.contains(&"FR-002".to_string()));
    }

    #[test]
    fn fr_with_task_not_orphaned() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        write(dir.path(), "tasks.md", TASKS_WITH_FR_REF);
        let tg = build_trace_graph(dir.path()).unwrap();
        assert!(!tg.orphaned_requirements.contains(&"FR-001".to_string()));
        assert!(!tg.orphaned_requirements.contains(&"FR-002".to_string()));
    }

    #[test]
    fn tasks_without_fr_refs_produce_orphaned_frs() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        write(dir.path(), "tasks.md", TASKS_NO_FR_REF);
        let tg = build_trace_graph(dir.path()).unwrap();
        assert_eq!(tg.orphaned_requirements.len(), 2);
    }

    #[test]
    fn req_to_task_links_created() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        write(dir.path(), "tasks.md", TASKS_WITH_FR_REF);
        let tg = build_trace_graph(dir.path()).unwrap();
        let tasks_for_fr001 = tg.tasks_for_req("FR-001");
        assert!(tasks_for_fr001.contains(&"T001"));
        assert!(tasks_for_fr001.contains(&"T002"));
        let tasks_for_fr002 = tg.tasks_for_req("FR-002");
        assert!(tasks_for_fr002.contains(&"T003"));
    }

    #[test]
    fn intent_to_req_links_created_when_intent_md_present() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        write(
            dir.path(),
            "intent.md",
            "# Intent: Auth\n\n**Intent ID**: INT-001\n**Feature**: 001-auth\n\
             **Created**: 2026-01-01\n**Status**: active\n\n## Goal\nAuth.\n",
        );
        let tg = build_trace_graph(dir.path()).unwrap();
        let intent_links: Vec<_> = tg
            .links
            .iter()
            .filter(|l| l.link_type == TraceLinkType::IntentToRequirement)
            .collect();
        assert_eq!(intent_links.len(), 2);
        assert!(intent_links.iter().all(|l| l.from_id == "INT-001"));
    }

    #[test]
    fn task_to_test_link_when_test_mentions_task_id() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        write(dir.path(), "tasks.md", TASKS_WITH_FR_REF);
        write(
            dir.path(),
            "tests/story1.md",
            "GIVEN: user\nWHEN: T001 setup\nSTATUS: IMPLEMENTED\n",
        );
        let tg = build_trace_graph(dir.path()).unwrap();
        let tests_for_t001 = tg.tests_for_task("T001");
        assert!(
            tests_for_t001.contains(&"story1.md"),
            "story1.md should link to T001"
        );
    }

    #[test]
    fn format_tree_contains_fr_ids() {
        let dir = TempDir::new().unwrap();
        write(dir.path(), "spec.md", SPEC_WITH_TWO_FRS);
        write(dir.path(), "tasks.md", TASKS_WITH_FR_REF);
        let tg = build_trace_graph(dir.path()).unwrap();
        let tree = tg.format_tree();
        assert!(tree.contains("FR-001"));
        assert!(tree.contains("FR-002"));
        assert!(tree.contains("T001"));
    }
}
