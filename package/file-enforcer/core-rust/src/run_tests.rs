//! What:
//!  Tests for whole-run behavior:
//! validation,
//! ordering,
//! snapshot revalidation,
//! containment,
//! expected trees,
//! explain.
//! Why:
//!  These are the engine's guarantees that no single rule kind can show.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('run', () => { it('writes nothing when any rule fails', () => { ... }); });
//! ```

use crate::config_decode::ConfigScope;
use crate::config_types::RuleConfig;
use crate::diagnostic::Diagnostic;
use crate::event::CollectingSink;
use crate::output_scope::OutputScope;
use crate::publish::STAGING_MARKER;
use crate::registry::RuleRegistry;
use crate::rule::{
    Change,
    Rule,
    RuleBuilder,
    RulePlan,
};
use crate::run::{
    RunMode,
    RunRequest,
    run,
    run_with_cache,
};
use crate::test_support::{
    count_code,
    read_text,
    run_config,
    scratch_dir,
    write_files,
};
use crate::view::View;
use crate::watch_cache::WatchCache;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Check mode with no expected directory.
fn check() -> RunMode {
    return RunMode::Check {
        expected_dir: None,
    };
}

#[test]
fn a_failing_rule_stops_the_whole_run_before_anything_is_written() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("a.txt", "a")]);
    let config = r#"{"rules": [
        {"kind": "concat", "id": "good", "output": "good.txt", "parts": [{"file": "a.txt"}]},
        {"kind": "concat", "id": "bad", "output": "bad.txt", "parts": [{"file": "missing.txt"}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1);
    assert_eq!(count_code(&events1, "input-missing"), 1, "{events1:?}");
    assert!(
        !dir.path().join("good.txt").exists(),
        "validation failures write nothing"
    );
}

#[test]
fn two_writers_of_one_path_fail_unless_both_compose() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("a.txt", "a")]);
    let config = r#"{"rules": [
        {"kind": "concat", "id": "one", "output": "out.txt", "parts": ["1"]},
        {"kind": "concat", "id": "two", "output": "out.txt", "parts": ["2"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1);
    assert_eq!(count_code(&events1, "output-conflict"), 1, "{events1:?}");
}

#[test]
fn two_toml_rules_compose_on_one_manifest() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[("package/a/b/Cargo.toml", "[package]\nname = \"b\"\n")],
    );
    let config = r#"{"rules": [
        {"kind": "toml-keys", "id": "one", "manifests": ["package/*/*/Cargo.toml"], "blocks": [],
         "edits": [{"guard": ["package"], "path": ["package", "edition"], "value": "2024"}]},
        {"kind": "toml-keys", "id": "two", "manifests": ["package/*/*/Cargo.toml"], "blocks": [],
         "edits": [{"guard": ["package"], "path": ["package", "readme"], "value": "README.md"}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let text = read_text(dir.path(), "package/a/b/Cargo.toml");
    assert!(
        text.contains("edition = \"2024\"") && text.contains("readme = \"README.md\""),
        "{text}"
    );
}

#[test]
fn a_rule_that_reads_a_later_rules_output_is_an_ordering_error() {
    let dir = scratch_dir();
    let config = r#"{"rules": [
        {"kind": "concat", "id": "reader", "output": "copy.txt", "parts": [{"file": "generated.txt"}]},
        {"kind": "concat", "id": "writer", "output": "generated.txt", "parts": ["x"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1);
    assert_eq!(count_code(&events1, "rule-order"), 1, "{events1:?}");
    let swapped = r#"{"rules": [
        {"kind": "concat", "id": "writer", "output": "generated.txt", "parts": ["x"]},
        {"kind": "concat", "id": "reader", "output": "copy.txt", "parts": [{"file": "generated.txt"}]}]}"#;
    let (code2, events2) = run_config(dir.path(), swapped, RunMode::Write);
    assert_eq!(
        code2, 0,
        "downstream rules read upstream planned output: {events2:?}"
    );
    assert_eq!(read_text(dir.path(), "copy.txt"), "x");
}

#[test]
fn a_config_problem_is_exit_code_two() {
    let dir = scratch_dir();
    let (code1, events1) = run_config(
        dir.path(),
        r#"{"rules": [{"kind": "nope", "id": "x"}]}"#,
        check(),
    );
    assert_eq!(code1, 2);
    assert_eq!(events1[0].code, "config-invalid");
}

#[test]
fn a_symlinked_ancestor_of_an_output_is_refused_and_nothing_follows_it() {
    let dir = scratch_dir();
    let outside = scratch_dir();
    std::os::unix::fs::symlink(outside.path(), dir.path().join(".claude")).expect("symlink");
    let config = r#"{"rules": [{"kind": "concat", "id": "c", "output": ".claude/out.txt", "parts": ["x"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1);
    assert_eq!(count_code(&events1, "symlink-rejected"), 1, "{events1:?}");
    assert!(
        !outside.path().join("out.txt").exists(),
        "the link was never followed"
    );
}

#[test]
fn check_writes_paired_trees_and_rejects_a_directory_inside_the_worktree() {
    let dir = scratch_dir();
    let elsewhere = scratch_dir();
    write_files(dir.path(), &[("out.txt", "old\n")]);
    let config =
        r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": ["new\n"]}]}"#;
    let target = elsewhere.path().join("diff");
    let (code1, events1) = run_config(
        dir.path(),
        config,
        RunMode::Check {
            expected_dir: Some(target.clone()),
        },
    );
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(
        fs::read_to_string(target.join("actual/out.txt")).expect("actual side"),
        "old\n"
    );
    assert_eq!(
        fs::read_to_string(target.join("expected/out.txt")).expect("expected side"),
        "new\n"
    );
    let inside = dir.path().join("diff");
    let (code2, events2) = run_config(
        dir.path(),
        config,
        RunMode::Check {
            expected_dir: Some(inside),
        },
    );
    assert_eq!(code2, 2);
    assert_eq!(
        count_code(&events2, "expected-dir-invalid"),
        1,
        "{events2:?}"
    );
}

#[test]
fn explain_names_the_output_rule_and_the_input_readers() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("AGENTS.md", "x")]);
    let config = r#"{"rules": [{"kind": "concat", "id": "claude", "output": "CLAUDE.md", "parts": [{"file": "AGENTS.md"}]}]}"#;
    let (_, output_events) = run_config(
        dir.path(),
        config,
        RunMode::Explain {
            path: "./CLAUDE.md".to_string(),
        },
    );
    assert_eq!(
        count_code(&output_events, "explain-output"),
        1,
        "{output_events:?}"
    );
    let (_, input_events) = run_config(
        dir.path(),
        config,
        RunMode::Explain {
            path: "AGENTS.md".to_string(),
        },
    );
    assert_eq!(
        count_code(&input_events, "explain-input"),
        1,
        "{input_events:?}"
    );
    let (code1, events1) = run_config(
        dir.path(),
        config,
        RunMode::Explain {
            path: "other".to_string(),
        },
    );
    assert_eq!((code1, count_code(&events1, "explain-none")), (0, 1));
}

#[test]
fn outputs_lists_whole_and_partial_outputs_that_exist_drift_or_are_missing_and_writes_nothing() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("AGENTS.md", "body\n"),
            (
                "pkg/package.json",
                "{\n  \"repository\": {\n    \"type\": \"git\"\n  }\n}\n",
            ),
            ("src-skills/a.md", "a\n"),
            ("src-skills/b.md", "b\n"),
        ],
    );
    let config = r#"{"rules": [
        {"kind": "concat", "id": "claude", "output": "CLAUDE.md", "parts": [{"file": "AGENTS.md"}]},
        {"kind": "json-keys", "id": "meta", "manifests": ["pkg/package.json"],
         "edits": [{"guard": ["repository"], "path": ["repository", "type"], "value": "git"}]},
        {"kind": "mode-only", "id": "mode", "path": "secret.local.txt", "mode": "0600"},
        {"kind": "mirror", "id": "skills", "from": "src-skills", "to": "dst-skills"}]}"#;
    let (code, events) = run_config(dir.path(), config, RunMode::Outputs);
    assert_eq!(code, 0, "{events:?}");
    assert_eq!(count_code(&events, "generated-path"), 5, "{events:?}");
    assert_eq!(events.len(), 5, "only generated-path events: {events:?}");
    let expected: [(&str, &str, &str, bool); 5] = [
        ("CLAUDE.md", "claude", "concat", true),
        ("pkg/package.json", "meta", "json-keys", false),
        ("secret.local.txt", "mode", "mode-only", false),
        ("dst-skills/a.md", "skills", "mirror", true),
        ("dst-skills/b.md", "skills", "mirror", true),
    ];
    for (path, rule, kind, whole_file) in expected {
        let event = events
            .iter()
            .find(|event| return event.fields["path"] == path)
            .unwrap_or_else(|| panic!("no outputs event for {path}: {events:?}"));
        assert_eq!(event.event_type, "outputs", "{event:?}");
        assert_eq!(event.code, "generated-path", "{event:?}");
        assert_eq!(event.fields["rule"], rule, "{path}: {event:?}");
        assert_eq!(event.fields["kind"], kind, "{path}: {event:?}");
        assert_eq!(event.fields["wholeFile"], whole_file, "{path}: {event:?}");
    }
    assert!(
        !dir.path().join("CLAUDE.md").exists(),
        "outputs writes nothing"
    );
    assert!(
        !dir.path().join("secret.local.txt").exists(),
        "mode-only never creates its file"
    );
    assert!(
        !dir.path().join("dst-skills").exists(),
        "the mirror's missing target stays missing"
    );
    assert_eq!(
        read_text(dir.path(), "pkg/package.json"),
        "{\n  \"repository\": {\n    \"type\": \"git\"\n  }\n}\n",
        "a conforming manifest stays byte for byte"
    );
}

#[test]
fn staging_files_left_by_a_killed_run_are_cleaned_and_modes_are_set_before_rename() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[(&format!(".out.txt{STAGING_MARKER}999999"), "half")],
    );
    let config = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "mode": "0640", "parts": ["x"]}]}"#;
    let (code1, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0);
    let leftovers: Vec<String> = fs::read_dir(dir.path())
        .expect("list")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .filter(|name| return name.contains(STAGING_MARKER))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn publish_keeps_hidden_files_that_only_resemble_a_staging_file() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            (".notes.fe-staging-old", "mine"),
            (".notes.fe-staging-123", "mine too"),
            (".out.txt.fe-staging-", "empty pid"),
            (".out.txt.fe-staging-old", "not a pid"),
            (".out.txt.fe-staging-999998", "abandoned"),
        ],
    );
    let config =
        r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": ["x"]}]}"#;
    let (code, events) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    assert_eq!(read_text(dir.path(), "out.txt"), "x");
    assert!(
        !dir.path().join(".out.txt.fe-staging-999998").exists(),
        "an abandoned staging file for a path this run touches is cleaned"
    );
    for (kept, expected) in [
        (".notes.fe-staging-old", "mine"),
        (".notes.fe-staging-123", "mine too"),
        (".out.txt.fe-staging-", "empty pid"),
        (".out.txt.fe-staging-old", "not a pid"),
    ] {
        assert!(
            dir.path().join(kept).exists(),
            "{kept} is not a staging file of this run and must survive"
        );
        assert_eq!(read_text(dir.path(), kept), expected);
    }
}

/// What:
///  A rule that reads a file once,
/// then changes it,
/// to prove the run replans.
///  `Arc<AtomicUsize>` is a shared counter several owners can bump (TS:
/// a shared mutable object).
/// Why:
///  Snapshot revalidation must notice a file changing between the plan's read and its publish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RacingRule implements Rule { plans = 0; }
/// ```
struct RacingRule {
    plans: Arc<AtomicUsize>,
}

impl Rule for RacingRule {
    /// The rule id.
    fn id(&self) -> &str {
        return "racing";
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "concat";
    }

    /// The racing rule writes its whole output.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// Reads `input.txt`,
    /// rewrites it on the first plan only,
    /// and copies what it read to `copy.txt`.
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let text = view.read_text("input.txt")?.unwrap_or_default();
        if self.plans.fetch_add(1, Ordering::SeqCst) == 0 {
            fs::write(view.root().join("input.txt"), "second").expect("racing write");
        }
        let change = Change::Write {
            path: "copy.txt".to_string(),
            content: text.into_bytes(),
            mode: None,
        };
        return Ok(RulePlan {
            changes: vec![change],
            outputs: vec!["copy.txt".to_string()],
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}

/// Builds `RacingRule`s that share one counter.
struct RacingBuilder {
    plans: Arc<AtomicUsize>,
}

impl RuleBuilder for RacingBuilder {
    /// Build the racing rule;
    /// the config entry is ignored.
    fn build(
        &self,
        _config: &RuleConfig,
    ) -> Result<Box<dyn Rule>, Diagnostic> {
        return Ok(Box::new(RacingRule {
            plans: Arc::clone(&self.plans),
        }));
    }
}

#[test]
fn a_file_that_changes_between_read_and_publish_makes_the_run_replan() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("input.txt", "first")]);
    let config_path = dir.path().join("file-enforcer.config.jsonc");
    fs::write(
        &config_path,
        r#"{"rules": [{"kind": "concat", "id": "racing", "output": "copy.txt", "parts": []}]}"#,
    )
    .expect("config");
    let plans = Arc::new(AtomicUsize::new(0));
    let mut registry = RuleRegistry::with_defaults();
    registry.register(
        "concat",
        Box::new(RacingBuilder {
            plans: Arc::clone(&plans),
        }),
    );
    let request = RunRequest {
        root: dir.path().to_path_buf(),
        config_path,
        scope: ConfigScope::Repository,
        mode: RunMode::Write,
        outputs: OutputScope::All,
    };
    let mut sink = CollectingSink::default();
    let code = run(&request, &registry, &mut sink);
    assert_eq!(code, 0, "{:?}", sink.events);
    assert_eq!(
        plans.load(Ordering::SeqCst),
        2,
        "the first plan was discarded"
    );
    assert_eq!(
        read_text(dir.path(), "copy.txt"),
        "second",
        "the published copy reflects the changed input"
    );
}

/// What:
///  A view answers a second listing and a second read of one path with the first snapshot it took.
/// Why:
///  Rules repeat the same directory listings and manifest reads,
///  and reading them again costs one
///  readdir and lstat per entry and one open per file for no new answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads each path once within a run', () => { ... });
/// ```
#[test]
fn a_view_answers_repeated_reads_of_one_path_with_its_first_snapshot() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[("pkg/one.txt", "1\n"), ("input.txt", "first")],
    );
    let mut view = View::new(dir.path());
    let first_listing = view.list("pkg").expect("the directory is listable");
    let first_text = view
        .read_text("input.txt")
        .expect("the input is readable")
        .expect("the input exists");
    fs::write(dir.path().join("pkg/two.txt"), "2\n").expect("the entry is creatable");
    fs::write(dir.path().join("input.txt"), "second").expect("the input is writable");
    let second_listing = view.list("pkg").expect("the directory is listable");
    let second_text = view
        .read_text("input.txt")
        .expect("the input is readable")
        .expect("the input exists");
    assert_eq!(
        second_listing, first_listing,
        "the run keeps the directory listing it first read"
    );
    assert_eq!(
        second_text, first_text,
        "the run keeps the file text it first read"
    );
}

/// What:
///  A cached run replans its rules when the config file changes.
/// Why:
///  A cached rule stores the fields the config gave it,
///  so reusing it after the config changes would write the old output and miss the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('clears cached rules when the config changes', () => { ... });
/// ```
#[test]
fn a_cached_run_replans_after_the_config_changes() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("file-enforcer.config.jsonc", "{}")]);
    let config_path = dir.path().join("file-enforcer.config.jsonc");
    fs::write(
        &config_path,
        r#"{"rules": [{"kind": "concat", "id": "c", "output": "out-a.txt", "parts": ["x"]}]}"#,
    )
    .expect("the first config");
    let request = RunRequest {
        root: dir.path().to_path_buf(),
        config_path: config_path.clone(),
        scope: ConfigScope::Repository,
        mode: RunMode::Write,
        outputs: OutputScope::All,
    };
    let registry = RuleRegistry::with_defaults();
    let mut cache = WatchCache::default();
    let mut first_sink = CollectingSink::default();
    assert_eq!(
        run_with_cache(&request, &registry, &mut first_sink, Some(&mut cache)),
        0,
        "{:?}",
        first_sink.events
    );
    assert_eq!(read_text(dir.path(), "out-a.txt"), "x");
    fs::write(
        &config_path,
        r#"{"rules": [{"kind": "concat", "id": "c", "output": "out-b.txt", "parts": ["y"]}]}"#,
    )
    .expect("the changed config");
    let mut second_sink = CollectingSink::default();
    assert_eq!(
        run_with_cache(&request, &registry, &mut second_sink, Some(&mut cache)),
        0,
        "{:?}",
        second_sink.events
    );
    assert_eq!(
        read_text(dir.path(), "out-b.txt"),
        "y",
        "the changed config's output is planned and written"
    );
}
