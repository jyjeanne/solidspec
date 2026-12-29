use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::spec_parser::ParsedSpec;

static WHEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*When\*\*").expect("invalid when regex"));
static THEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*Then\*\*").expect("invalid then regex"));
static UNDERSCORE_COLLAPSE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"_+").expect("invalid underscore regex"));

// ── Acceptance Scenario ──────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct AcceptanceScenario {
    pub given: String,
    pub when: String,
    pub then: String,
    pub story_index: usize, // 1-based
    pub story_title: String,
    pub story_priority: String,
}

/// Extract Given/When/Then triples from all user stories in a parsed spec.
pub fn extract_scenarios(spec: &ParsedSpec) -> Vec<AcceptanceScenario> {
    let mut scenarios = Vec::new();

    for (idx, story) in spec.user_stories.iter().enumerate() {
        for raw in &story.acceptance_scenarios {
            if let Some(scenario) =
                parse_single_scenario(raw, idx + 1, &story.title, &story.priority)
            {
                scenarios.push(scenario);
            } else {
                log::warn!("Skipping unparseable scenario in US{}: {}", idx + 1, raw);
            }
        }
    }

    scenarios
}

/// Parse a single scenario line: split on **When** and **Then** markers.
fn parse_single_scenario(
    raw: &str,
    story_index: usize,
    story_title: &str,
    story_priority: &str,
) -> Option<AcceptanceScenario> {
    // Expected format: "the app is open, **When** user types..., **Then** task appears..."
    // The raw string already has **Given** stripped by the spec parser

    let when_pos = WHEN_RE.find(raw)?;
    let then_pos = THEN_RE.find(raw)?;

    if then_pos.start() <= when_pos.end() {
        return None; // Then before When — invalid
    }

    let given = raw[..when_pos.start()]
        .trim()
        .trim_end_matches(',')
        .trim()
        .to_string();
    let when = raw[when_pos.end()..then_pos.start()]
        .trim()
        .trim_end_matches(',')
        .trim()
        .to_string();
    let then = raw[then_pos.end()..]
        .trim()
        .trim_end_matches(',')
        .trim()
        .to_string();

    if given.is_empty() || when.is_empty() || then.is_empty() {
        return None;
    }

    Some(AcceptanceScenario {
        given,
        when,
        then,
        story_index,
        story_title: story_title.to_string(),
        story_priority: story_priority.to_string(),
    })
}

// ── Test Framework Detection ─────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameworkId {
    Jest,
    Vitest,
    Mocha,
    Pytest,
    CargoTest,
    GoTest,
    Generic,
}

#[derive(Debug, Clone)]
pub struct TestFramework {
    pub id: FrameworkId,
    pub name: String,
    pub language: String,
    pub file_extension: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlugStyle {
    Underscores, // Rust, Python, Go: spaces → _
    /// Jest/Vitest/Mocha: keep spaces in string. Not currently constructed —
    /// `describe`/`it` blocks are generated from the raw story title (see
    /// `render_jest`/`render_vitest`-style functions), never through
    /// `slugify`, so no call site needs this variant today. Exercised by
    /// `slugify_preserved_keeps_spaces` to keep the mode itself correct.
    #[allow(dead_code)]
    Preserved,
}

/// Detect the test framework from project files.
pub fn detect_framework(project_root: &Path) -> TestFramework {
    let has_tsconfig = project_root.join("tsconfig.json").exists();
    let pkg_json = project_root.join("package.json");

    if pkg_json.exists()
        && let Ok(content) = std::fs::read_to_string(&pkg_json)
    {
        let ext = if has_tsconfig { ".test.ts" } else { ".test.js" };
        let lang = if has_tsconfig {
            "TypeScript"
        } else {
            "JavaScript"
        };

        if content.contains("\"vitest\"") {
            return TestFramework {
                id: FrameworkId::Vitest,
                name: "Vitest".into(),
                language: lang.into(),
                file_extension: ext.into(),
            };
        }
        if content.contains("\"jest\"") {
            return TestFramework {
                id: FrameworkId::Jest,
                name: "Jest".into(),
                language: lang.into(),
                file_extension: ext.into(),
            };
        }
        if content.contains("\"mocha\"") {
            return TestFramework {
                id: FrameworkId::Mocha,
                name: "Mocha".into(),
                language: lang.into(),
                file_extension: ext.into(),
            };
        }
        // Default JS framework
        return TestFramework {
            id: FrameworkId::Jest,
            name: "Jest".into(),
            language: lang.into(),
            file_extension: ext.into(),
        };
    }

    if has_tsconfig {
        return TestFramework {
            id: FrameworkId::Jest,
            name: "Jest".into(),
            language: "TypeScript".into(),
            file_extension: ".test.ts".into(),
        };
    }

    if project_root.join("Cargo.toml").exists() {
        return TestFramework {
            id: FrameworkId::CargoTest,
            name: "cargo test".into(),
            language: "Rust".into(),
            file_extension: ".rs".into(),
        };
    }

    if project_root.join("pyproject.toml").exists()
        || project_root.join("requirements.txt").exists()
        || project_root.join("setup.py").exists()
    {
        return TestFramework {
            id: FrameworkId::Pytest,
            name: "pytest".into(),
            language: "Python".into(),
            file_extension: "_test.py".into(),
        };
    }

    if project_root.join("go.mod").exists() {
        return TestFramework {
            id: FrameworkId::GoTest,
            name: "go test".into(),
            language: "Go".into(),
            file_extension: "_test.go".into(),
        };
    }

    TestFramework {
        id: FrameworkId::Generic,
        name: "Generic".into(),
        language: "pseudocode".into(),
        file_extension: ".test.txt".into(),
    }
}

/// Parse a framework name string (from --framework flag) into a TestFramework.
pub fn framework_from_name(name: &str) -> Option<TestFramework> {
    match name.to_lowercase().as_str() {
        "jest" => Some(TestFramework {
            id: FrameworkId::Jest,
            name: "Jest".into(),
            language: "JavaScript".into(),
            file_extension: ".test.js".into(),
        }),
        "vitest" => Some(TestFramework {
            id: FrameworkId::Vitest,
            name: "Vitest".into(),
            language: "JavaScript".into(),
            file_extension: ".test.js".into(),
        }),
        "mocha" => Some(TestFramework {
            id: FrameworkId::Mocha,
            name: "Mocha".into(),
            language: "JavaScript".into(),
            file_extension: ".test.js".into(),
        }),
        "pytest" => Some(TestFramework {
            id: FrameworkId::Pytest,
            name: "pytest".into(),
            language: "Python".into(),
            file_extension: "_test.py".into(),
        }),
        "cargo" => Some(TestFramework {
            id: FrameworkId::CargoTest,
            name: "cargo test".into(),
            language: "Rust".into(),
            file_extension: ".rs".into(),
        }),
        "go" => Some(TestFramework {
            id: FrameworkId::GoTest,
            name: "go test".into(),
            language: "Go".into(),
            file_extension: "_test.go".into(),
        }),
        "generic" => Some(TestFramework {
            id: FrameworkId::Generic,
            name: "Generic".into(),
            language: "pseudocode".into(),
            file_extension: ".test.txt".into(),
        }),
        _ => None,
    }
}

// ── Slugification ────────────────────────────────────────────────────

pub fn slugify(text: &str, style: &SlugStyle) -> String {
    match style {
        SlugStyle::Preserved => text.trim().to_string(),
        SlugStyle::Underscores => {
            let slug: String = text
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let slug = slug.trim_matches('_').to_string();
            // Collapse consecutive underscores
            let slug = UNDERSCORE_COLLAPSE_RE.replace_all(&slug, "_").to_string();
            // Max 80 bytes (safe truncation on char boundary)
            if slug.len() > 80 {
                crate::core::text::truncate_at_boundary(&slug, 80)
                    .trim_end_matches('_')
                    .to_string()
            } else {
                slug
            }
        }
    }
}

/// Whether `path` can be a test file of a feature: every extension this module
/// generates, plus their usual variants and Markdown.
pub fn is_test_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("md" | "txt" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "py" | "rs" | "go")
    )
}

/// Whether `name` has the `us<N>_` prefix of the files generated here.
pub fn is_generated_name(name: &str) -> bool {
    name.strip_prefix("us")
        .and_then(|rest| rest.split_once('_'))
        .is_some_and(|(number, _)| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
}

/// One function name per scenario: the slug of its outcome, with `_2`, `_3`,
/// ... added to repeated ones.
fn scenario_names(scenarios: &[AcceptanceScenario]) -> Vec<String> {
    let mut used = std::collections::HashSet::new();
    scenarios
        .iter()
        .map(|scenario| {
            let mut slug = slugify(&scenario.then, &SlugStyle::Underscores);
            if slug.is_empty() {
                slug = "scenario".to_string();
            }
            let mut name = slug.clone();
            let mut number = 2;
            while !used.insert(name.clone()) {
                name = format!("{slug}_{number}");
                number += 1;
            }
            name
        })
        .collect()
}

/// `text` for use inside a single-quoted JavaScript string.
fn js_string(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\'', "\\'")
}

/// `text` for use inside a Python docstring.
fn py_docstring(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

// ── Test Scaffold Generation ─────────────────────────────────────────

/// Generate test file content for a list of scenarios belonging to one user story.
pub fn render_test_file(
    feature_name: &str,
    story_index: usize,
    story_title: &str,
    story_priority: &str,
    scenarios: &[AcceptanceScenario],
    framework: &TestFramework,
) -> String {
    match framework.id {
        FrameworkId::Jest | FrameworkId::Vitest | FrameworkId::Mocha => render_jest(
            feature_name,
            story_index,
            story_title,
            story_priority,
            scenarios,
        ),
        FrameworkId::Pytest => render_pytest(
            feature_name,
            story_index,
            story_title,
            story_priority,
            scenarios,
        ),
        FrameworkId::CargoTest => render_cargo(
            feature_name,
            story_index,
            story_title,
            story_priority,
            scenarios,
        ),
        FrameworkId::GoTest => render_go(
            feature_name,
            story_index,
            story_title,
            story_priority,
            scenarios,
        ),
        FrameworkId::Generic => render_generic(
            feature_name,
            story_index,
            story_title,
            story_priority,
            scenarios,
        ),
    }
}

fn render_jest(
    feature: &str,
    idx: usize,
    title: &str,
    priority: &str,
    scenarios: &[AcceptanceScenario],
) -> String {
    let mut out = format!(
        "// Generated by solidspec tests — DO NOT EDIT test structure (fill in bodies)\n\
         // Feature: {feature}\n\
         // User Story {idx}: {title} ({priority})\n\n\
         describe('US{idx}: {js_title}', () => {{\n",
        js_title = js_string(title),
    );
    for s in scenarios {
        let name = js_string(&s.then);
        out.push_str(&format!(
            "  test('{name}', () => {{\n\
             \x20\x20\x20\x20// Given: {given}\n\
             \x20\x20\x20\x20// When: {when}\n\
             \x20\x20\x20\x20// Then: {then}\n\
             \x20\x20\x20\x20// STATUS: NOT IMPLEMENTED\n\
             \x20\x20\x20\x20throw new Error('TODO: implement this test');\n\
             \x20\x20}});\n\n",
            given = s.given,
            when = s.when,
            then = s.then,
        ));
    }
    out.push_str("});\n");
    out
}

fn render_pytest(
    feature: &str,
    idx: usize,
    title: &str,
    priority: &str,
    scenarios: &[AcceptanceScenario],
) -> String {
    let class_name = format!("TestUS{}{}", idx, slugify(title, &SlugStyle::Underscores));
    // Capitalize first letter of each word for class name
    let class_name: String = class_name
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect();

    let mut out = format!(
        "# Generated by solidspec tests — DO NOT EDIT test structure (fill in bodies)\n\
         # Feature: {feature}\n\
         # User Story {idx}: {title} ({priority})\n\n\n\
         class {class_name}:\n"
    );
    for (s, fn_name) in scenarios.iter().zip(scenario_names(scenarios)) {
        out.push_str(&format!(
            "    def test_{fn_name}(self):\n\
             \x20\x20\x20\x20\x20\x20\x20\x20\"\"\"\n\
             \x20\x20\x20\x20\x20\x20\x20\x20Given: {given}\n\
             \x20\x20\x20\x20\x20\x20\x20\x20When: {when}\n\
             \x20\x20\x20\x20\x20\x20\x20\x20Then: {then}\n\
             \x20\x20\x20\x20\x20\x20\x20\x20\"\"\"\n\
             \x20\x20\x20\x20\x20\x20\x20\x20# STATUS: NOT IMPLEMENTED\n\
             \x20\x20\x20\x20\x20\x20\x20\x20raise NotImplementedError(\"TODO: implement this test\")\n\n",
            given = py_docstring(&s.given),
            when = py_docstring(&s.when),
            then = py_docstring(&s.then),
        ));
    }
    out
}

fn render_cargo(
    feature: &str,
    idx: usize,
    title: &str,
    priority: &str,
    scenarios: &[AcceptanceScenario],
) -> String {
    let mod_name = slugify(&format!("us{idx}_{title}"), &SlugStyle::Underscores);
    let mut out = format!(
        "// Generated by solidspec tests — DO NOT EDIT test structure (fill in bodies)\n\
         // Feature: {feature}\n\
         // User Story {idx}: {title} ({priority})\n\n\
         #[cfg(test)]\n\
         mod {mod_name} {{\n"
    );
    for (s, name) in scenarios.iter().zip(scenario_names(scenarios)) {
        // A digit can't start an identifier, and a single word (`true`,
        // `match`) may be a keyword.
        let fn_name = if name.starts_with(|c: char| c.is_numeric()) || !name.contains('_') {
            format!("test_{name}")
        } else {
            name
        };
        out.push_str(&format!(
            "    #[test]\n\
             \x20\x20\x20\x20fn {fn_name}() {{\n\
             \x20\x20\x20\x20\x20\x20\x20\x20// Given: {given}\n\
             \x20\x20\x20\x20\x20\x20\x20\x20// When: {when}\n\
             \x20\x20\x20\x20\x20\x20\x20\x20// Then: {then}\n\
             \x20\x20\x20\x20\x20\x20\x20\x20// STATUS: NOT IMPLEMENTED\n\
             \x20\x20\x20\x20\x20\x20\x20\x20todo!(\"implement this test\");\n\
             \x20\x20\x20\x20}}\n\n",
            given = s.given,
            when = s.when,
            then = s.then,
        ));
    }
    out.push_str("}\n");
    out
}

fn render_go(
    feature: &str,
    idx: usize,
    title: &str,
    priority: &str,
    scenarios: &[AcceptanceScenario],
) -> String {
    let mut out = format!(
        "// Generated by solidspec tests — DO NOT EDIT test structure (fill in bodies)\n\
         // Feature: {feature}\n\
         // User Story {idx}: {title} ({priority})\n\n\
         package acceptance\n\n\
         import \"testing\"\n\n"
    );
    // Every story's file lands in one directory, which Go compiles as a single
    // package: hence the fixed package name, and the story in each test's name.
    for (s, name) in scenarios.iter().zip(scenario_names(scenarios)) {
        // Go test functions must be PascalCase
        let fn_name: String = name
            .split('_')
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                }
            })
            .collect();
        out.push_str(&format!(
            "func TestUS{idx}{fn_name}(t *testing.T) {{\n\
             \t// Given: {given}\n\
             \t// When: {when}\n\
             \t// Then: {then}\n\
             \t// STATUS: NOT IMPLEMENTED\n\
             \tt.Fatal(\"TODO: implement this test\")\n\
             }}\n\n",
            given = s.given,
            when = s.when,
            then = s.then,
        ));
    }
    out
}

fn render_generic(
    feature: &str,
    idx: usize,
    title: &str,
    priority: &str,
    scenarios: &[AcceptanceScenario],
) -> String {
    let mut out = format!(
        "# Generated by solidspec tests\n\
         # Feature: {feature}\n\
         # User Story {idx}: {title} ({priority})\n\n"
    );
    for s in scenarios {
        out.push_str(&format!(
            "TEST \"{escaped_then}\":\n\
             \x20\x20GIVEN: {given}\n\
             \x20\x20WHEN: {when}\n\
             \x20\x20THEN: {then}\n\
             \x20\x20STATUS: NOT IMPLEMENTED\n\n",
            escaped_then = s.then.replace('\"', "\\\""),
            given = s.given,
            when = s.when,
            then = s.then,
        ));
    }
    out
}

/// Generate the test file name for a story.
pub fn test_file_name(story_index: usize, story_title: &str, framework: &TestFramework) -> String {
    let slug = slugify(story_title, &SlugStyle::Underscores);
    // Truncate on a char boundary — slugify keeps Unicode alphanumerics.
    let short = crate::core::text::truncate_at_boundary(&slug, 40)
        .trim_end_matches('_')
        .to_string();
    format!("us{story_index}_{short}{}", framework.file_extension)
}

// ── Tests ────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::spec_parser::{ParsedSpec, UserStory};
    use tempfile::TempDir;

    fn sample_spec() -> ParsedSpec {
        ParsedSpec {
            user_stories: vec![
                UserStory {
                    title: "Add a new task".into(),
                    priority: "P1".into(),
                    acceptance_scenarios: vec![
                        "the app is open, **When** user types a task title and clicks \"Add\", **Then** the task appears in the list with status \"pending\"".into(),
                        "user tries to add empty task, **When** clicking \"Add\", **Then** an error message is shown".into(),
                    ],
                },
                UserStory {
                    title: "View all tasks".into(),
                    priority: "P1".into(),
                    acceptance_scenarios: vec![
                        "there are 5 tasks, **When** user opens the app, **Then** all 5 tasks are displayed".into(),
                    ],
                },
            ],
            requirements: vec![],
            clarification_markers: vec![],
            entities: vec![],
            raw: String::new(),
        }
    }

    // ── Scenario Parser Tests ──

    fn awkward_scenarios() -> Vec<AcceptanceScenario> {
        [
            "1 item is shown",
            "1 item is shown",
            "it's a C:\\new \"path\"",
            "true",
            "!?",
        ]
        .iter()
        .map(|then| AcceptanceScenario {
            given: "a user's \"cart\"".into(),
            when: "opening C:\\users".into(),
            then: then.to_string(),
            story_index: 1,
            story_title: "User's cart".into(),
            story_priority: "P1".into(),
        })
        .collect()
    }

    fn render_awkward(framework: &str) -> String {
        let framework = framework_from_name(framework).unwrap();
        render_test_file(
            "001-x",
            1,
            "User's cart",
            "P1",
            &awkward_scenarios(),
            &framework,
        )
    }

    #[test]
    fn scenario_names_are_unique_and_never_empty() {
        assert_eq!(
            scenario_names(&awkward_scenarios()),
            [
                "1_item_is_shown",
                "1_item_is_shown_2",
                "it_s_a_c_new_path",
                "true",
                "scenario"
            ]
        );
    }

    #[test]
    fn generated_rust_compiles_with_awkward_scenarios() {
        let dir = tempfile::TempDir::new().unwrap();
        let source = dir.path().join("us1.rs");
        std::fs::write(&source, render_awkward("cargo")).unwrap();
        let output =
            std::process::Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
                .args([
                    "--test",
                    "--edition",
                    "2024",
                    "--crate-type",
                    "lib",
                    "--emit",
                ])
                .arg("metadata")
                .arg("--out-dir")
                .arg(dir.path())
                .arg(&source)
                // Other tests change the process's current directory to a temporary
                // one that may be deleted by now, where rustc refuses to run.
                .current_dir(dir.path())
                .output()
                .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn generated_javascript_python_and_go_escape_awkward_scenarios() {
        let js = render_awkward("jest");
        assert!(
            js.contains(r"describe('US1: User\'s cart', () => {"),
            "{js}"
        );
        assert!(
            js.contains(r#"test('it\'s a C:\\new "path"', () => {"#),
            "{js}"
        );

        let python = render_awkward("pytest");
        assert!(
            python.contains("def test_1_item_is_shown_2(self):"),
            "{python}"
        );
        assert!(python.contains(r#"When: opening C:\\users"#), "{python}");
        assert!(python.contains(r#"Given: a user's \"cart\""#), "{python}");

        let go = render_awkward("go");
        assert!(go.contains("package acceptance\n"), "{go}");
        assert!(go.contains("func TestUS11ItemIsShown("), "{go}");
        assert!(go.contains("func TestUS11ItemIsShown2("), "{go}");
    }

    #[test]
    fn every_scaffold_is_counted_and_starts_as_not_implemented() {
        for name in [
            "jest", "vitest", "mocha", "pytest", "cargo", "go", "generic",
        ] {
            let framework = framework_from_name(name).unwrap();
            let file = test_file_name(1, "User's cart", &framework);
            assert!(is_test_file(Path::new(&file)), "{file}");
            assert!(is_generated_name(&file), "{file}");
            assert!(
                render_awkward(name).contains("STATUS: NOT IMPLEMENTED"),
                "{name}"
            );
        }
        assert!(!is_generated_name("users.rs"));
        assert!(!is_generated_name("us_states.rs"));
    }

    #[test]
    fn extract_scenarios_from_spec() {
        let spec = sample_spec();
        let scenarios = extract_scenarios(&spec);
        assert_eq!(scenarios.len(), 3);
        assert_eq!(scenarios[0].story_index, 1);
        assert_eq!(scenarios[0].story_title, "Add a new task");
        assert_eq!(scenarios[2].story_index, 2);
    }

    #[test]
    fn scenario_splits_given_when_then() {
        let spec = sample_spec();
        let scenarios = extract_scenarios(&spec);
        assert_eq!(scenarios[0].given, "the app is open");
        assert!(scenarios[0].when.contains("user types a task title"));
        assert!(scenarios[0].then.contains("task appears in the list"));
    }

    #[test]
    fn scenario_with_missing_when_skipped() {
        let spec = ParsedSpec {
            user_stories: vec![UserStory {
                title: "Bad".into(),
                priority: "P1".into(),
                acceptance_scenarios: vec!["no markers here at all".into()],
            }],
            requirements: vec![],
            clarification_markers: vec![],
            entities: vec![],
            raw: String::new(),
        };
        let scenarios = extract_scenarios(&spec);
        assert!(scenarios.is_empty());
    }

    #[test]
    fn empty_spec_returns_no_scenarios() {
        let spec = ParsedSpec {
            user_stories: vec![],
            requirements: vec![],
            clarification_markers: vec![],
            entities: vec![],
            raw: String::new(),
        };
        assert!(extract_scenarios(&spec).is_empty());
    }

    // ── Framework Detection Tests ──

    #[test]
    fn detect_jest_from_package_json() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            r#"{"devDependencies":{"jest":"^29"}}"#,
        )
        .unwrap();
        let fw = detect_framework(dir.path());
        assert_eq!(fw.id, FrameworkId::Jest);
        assert_eq!(fw.file_extension, ".test.js");
    }

    #[test]
    fn detect_typescript_with_tsconfig() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            r#"{"devDependencies":{"jest":"^29"}}"#,
        )
        .unwrap();
        std::fs::write(dir.path().join("tsconfig.json"), "{}").unwrap();
        let fw = detect_framework(dir.path());
        assert_eq!(fw.id, FrameworkId::Jest);
        assert_eq!(fw.language, "TypeScript");
        assert_eq!(fw.file_extension, ".test.ts");
    }

    #[test]
    fn detect_cargo_test() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
        let fw = detect_framework(dir.path());
        assert_eq!(fw.id, FrameworkId::CargoTest);
    }

    #[test]
    fn detect_pytest() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("pyproject.toml"), "").unwrap();
        let fw = detect_framework(dir.path());
        assert_eq!(fw.id, FrameworkId::Pytest);
    }

    #[test]
    fn detect_go_test() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("go.mod"), "module x").unwrap();
        let fw = detect_framework(dir.path());
        assert_eq!(fw.id, FrameworkId::GoTest);
    }

    #[test]
    fn detect_generic_when_no_files() {
        let dir = TempDir::new().unwrap();
        let fw = detect_framework(dir.path());
        assert_eq!(fw.id, FrameworkId::Generic);
    }

    #[test]
    fn framework_from_name_override() {
        assert_eq!(framework_from_name("jest").unwrap().id, FrameworkId::Jest);
        assert_eq!(
            framework_from_name("pytest").unwrap().id,
            FrameworkId::Pytest
        );
        assert_eq!(
            framework_from_name("cargo").unwrap().id,
            FrameworkId::CargoTest
        );
        assert_eq!(framework_from_name("go").unwrap().id, FrameworkId::GoTest);
        assert!(framework_from_name("unknown").is_none());
    }

    // ── Slugification Tests ──

    #[test]
    fn slugify_underscores() {
        assert_eq!(
            slugify("task appears in list", &SlugStyle::Underscores),
            "task_appears_in_list"
        );
    }

    #[test]
    fn slugify_strips_special_chars() {
        assert_eq!(
            slugify("it's a \"test\"!", &SlugStyle::Underscores),
            "it_s_a_test"
        );
    }

    #[test]
    fn slugify_preserved_keeps_spaces() {
        assert_eq!(
            slugify("task appears in list", &SlugStyle::Preserved),
            "task appears in list"
        );
    }

    #[test]
    fn slugify_max_80_chars() {
        let long = "a ".repeat(50);
        let slug = slugify(&long, &SlugStyle::Underscores);
        assert!(slug.len() <= 80);
    }

    #[test]
    fn slugify_long_multibyte_title_does_not_panic() {
        // 'é' is 2 bytes; byte 80 can land mid-char
        let long = "é".repeat(60);
        let slug = slugify(&long, &SlugStyle::Underscores);
        assert!(slug.len() <= 80);
    }

    #[test]
    fn test_file_name_long_multibyte_title_does_not_panic() {
        // "a" + 30×'é' → 2-byte chars start at odd offsets, so byte 40 is
        // guaranteed to fall in the middle of a character.
        let title = format!("a{}", "é".repeat(30));
        let fw = framework_from_name("generic").unwrap();
        let name = test_file_name(1, &title, &fw);
        assert!(name.starts_with("us1_"));
        assert!(name.ends_with(".test.txt"));
    }

    // ── Template Rendering Tests ──

    #[test]
    fn jest_template_valid_syntax() {
        let spec = sample_spec();
        let scenarios = extract_scenarios(&spec);
        let us1: Vec<_> = scenarios.iter().filter(|s| s.story_index == 1).collect();
        let fw = framework_from_name("jest").unwrap();
        let output = render_test_file(
            "001-todo",
            1,
            "Add a new task",
            "P1",
            &us1.iter().map(|s| (*s).clone()).collect::<Vec<_>>(),
            &fw,
        );
        assert!(output.contains("describe('US1: Add a new task'"));
        assert!(output.contains("test('"));
        assert!(output.contains("// Given:"));
        assert!(output.contains("// When:"));
        assert!(output.contains("// Then:"));
        assert!(output.contains("throw new Error('TODO: implement this test')"));
    }

    #[test]
    fn pytest_template_valid_syntax() {
        let scenarios = vec![AcceptanceScenario {
            given: "app is open".into(),
            when: "user clicks add".into(),
            then: "task appears".into(),
            story_index: 1,
            story_title: "Add task".into(),
            story_priority: "P1".into(),
        }];
        let fw = framework_from_name("pytest").unwrap();
        let output = render_test_file("001-todo", 1, "Add task", "P1", &scenarios, &fw);
        assert!(output.contains("class Test"));
        assert!(output.contains("def test_"));
        assert!(output.contains("raise NotImplementedError"));
    }

    #[test]
    fn cargo_template_valid_syntax() {
        let scenarios = vec![AcceptanceScenario {
            given: "app is open".into(),
            when: "user clicks".into(),
            then: "task appears".into(),
            story_index: 1,
            story_title: "Add task".into(),
            story_priority: "P1".into(),
        }];
        let fw = framework_from_name("cargo").unwrap();
        let output = render_test_file("001-todo", 1, "Add task", "P1", &scenarios, &fw);
        assert!(output.contains("#[cfg(test)]"));
        assert!(output.contains("#[test]"));
        assert!(output.contains("fn task_appears"));
        assert!(output.contains("todo!("));
    }

    #[test]
    fn go_template_valid_syntax() {
        let scenarios = vec![AcceptanceScenario {
            given: "app is open".into(),
            when: "user clicks".into(),
            then: "task appears".into(),
            story_index: 1,
            story_title: "Add task".into(),
            story_priority: "P1".into(),
        }];
        let fw = framework_from_name("go").unwrap();
        let output = render_test_file("001-todo", 1, "Add task", "P1", &scenarios, &fw);
        assert!(output.contains("package acceptance"));
        assert!(output.contains("import \"testing\""));
        assert!(output.contains("func TestUS1"));
        assert!(output.contains("t.Fatal("));
    }

    #[test]
    fn generic_template_valid() {
        let scenarios = vec![AcceptanceScenario {
            given: "app open".into(),
            when: "click".into(),
            then: "result".into(),
            story_index: 1,
            story_title: "Test".into(),
            story_priority: "P1".into(),
        }];
        let fw = framework_from_name("generic").unwrap();
        let output = render_test_file("001", 1, "Test", "P1", &scenarios, &fw);
        assert!(output.contains("TEST \"result\""));
        assert!(output.contains("GIVEN:"));
        assert!(output.contains("STATUS: NOT IMPLEMENTED"));
    }

    // ── File Name Tests ──

    #[test]
    fn test_file_name_format() {
        let fw = framework_from_name("jest").unwrap();
        let name = test_file_name(1, "Add a new task", &fw);
        assert_eq!(name, "us1_add_a_new_task.test.js");
    }

    #[test]
    fn test_file_name_truncated() {
        let fw = framework_from_name("pytest").unwrap();
        let long_title =
            "a very long story title that exceeds the maximum allowed length for file names";
        let name = test_file_name(1, long_title, &fw);
        assert!(name.len() < 60); // slug 40 + prefix + ext
    }
}
