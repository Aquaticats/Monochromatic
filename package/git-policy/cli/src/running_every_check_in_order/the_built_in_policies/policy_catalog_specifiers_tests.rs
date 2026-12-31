//! What:
//!  Controls for the catalog-specifier check over real candidates:
//!  every kind of finding the shared rule reports reaches the engine,
//!  files that are not manifests are left alone,
//!  and the three unsupported manifest names are reported by name.
//! Why:
//!  The rule itself is tested in `monochromatic-catalog-specifier`;
//!  these controls prove this policy hands it the right files and the candidate bytes,
//!  and that unreadable candidates fail the policy instead of passing it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await check(['disallowed/package.json'])).toEqual([{ code: 'disallowed-specifier', path: 'disallowed/package.json' }]);
//! ```
#![cfg(unix)]

/// Import the module under test.
use super::check_catalog_specifiers;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PushedScope,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    ObjectId,
    parse_object_id,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    main_worktree,
    scripted_facts,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Symlinks,
/// non-UTF-8 names and the shared helpers live in the sibling control file.
#[path = "policy_catalog_specifiers_path_tests.rs"]
mod path_cases;

/// The policy inside the stage:
/// severities,
/// skips and escapes.
#[path = "policy_catalog_specifiers_stage_tests.rs"]
mod stage_cases;

/// The stand-in `chromapm` that answers the policy over the framed snapshot bytes.
const STAND_IN: &str = include_str!("catalog_specifier_stand_in.py");

/// Write the stand-in `chromapm` into the fixture's own folder and answer the environment naming it.
pub(super) fn stand_in_environment(root: &Path) -> Vec<(OsString, OsString)> {
    let bin: PathBuf = root.join("chromapm-bin");
    std::fs::create_dir_all(bin.as_path()).expect("stand-in folder");
    let program: PathBuf = bin.join("chromapm");
    std::fs::write(program.as_path(), STAND_IN.as_bytes()).expect("stand-in chromapm");
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("stand-in mode");
    let path: OsString = OsString::from(format!("{}:/usr/bin:/bin", bin.display()));
    return vec![(OsString::from("PATH"), path)];
}

/// A scripted provider whose location is `repo` and whose content is prepared there.
pub(super) fn facts_over(repo: &Path) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.to_path_buf());
    facts.location = Ok(main_worktree(
        repo.to_str().expect("fixture path is UTF-8"),
        "",
    ));
    return facts;
}

/// The check's outcome for `git add` with these paths in `repo`.
pub(super) fn add_outcome(
    repo: &Path,
    values: &[OsString],
) -> PolicyOutcome {
    let mut facts: ScriptedFacts = facts_over(repo);
    let environment: Vec<(OsString, OsString)> =
        stand_in_environment(repo.parent().expect("fixture root"));
    let start: StartDirectory = StartDirectory::at(repo);
    return check_catalog_specifiers(
        &mut ContentState::new(),
        &LifecycleContent::Requested(CandidateRequest::Add(values.to_vec())),
        &mut facts,
        environment.as_slice(),
        &start,
    );
}

/// The check's outcome for these paths of `repo` as one whole,
/// as a direct check and a commit judge them:
/// with the workspace file of the same snapshot.
fn direct_outcome(
    repo: &Path,
    values: &[OsString],
) -> PolicyOutcome {
    let mut facts: ScriptedFacts = facts_over(repo);
    let environment: Vec<(OsString, OsString)> =
        stand_in_environment(repo.parent().expect("fixture root"));
    let start: StartDirectory = StartDirectory::at(repo);
    return check_catalog_specifiers(
        &mut ContentState::new(),
        &LifecycleContent::Requested(CandidateRequest::Direct(values.to_vec())),
        &mut facts,
        environment.as_slice(),
        &start,
    );
}

/// The findings of an outcome that was evaluated;
///  any other outcome fails the test with what it was.
pub(super) fn findings_of(outcome: PolicyOutcome) -> Vec<PolicyFinding> {
    match outcome {
        PolicyOutcome::Findings(found) => return found,
        other => panic!("the check must be evaluated, not {other:?}"),
    }
}

/// The code and the exact pathname of each finding,
/// in order.
pub(super) fn code_and_path(found: &[PolicyFinding]) -> Vec<(&'static str, EventPath)> {
    let mut pairs: Vec<(&'static str, EventPath)> = Vec::new();
    for finding in found {
        pairs.push((
            finding.code,
            finding.path.clone().expect("a finding names its file"),
        ));
    }
    return pairs;
}

/// Text arguments as operating-system text.
pub(super) fn os(values: &[&str]) -> Vec<OsString> {
    let mut converted: Vec<OsString> = Vec::new();
    for value in values {
        converted.push(OsString::from(value));
    }
    return converted;
}

/// Write a file below the repository,
/// creating its directory.
pub(super) fn write(
    repo: &Path,
    path: &str,
    bytes: &[u8],
) {
    let file: PathBuf = repo.join(path);
    std::fs::create_dir_all(file.parent().expect("parent")).expect("directories");
    std::fs::write(file, bytes).expect("file");
}

/// The path as the event form of a UTF-8 name.
fn event(path: &str) -> EventPath {
    return EventPath::from_git_bytes(path.as_bytes());
}

/// Every kind of finding the rule reports reaches the engine with its kebab-case code,
/// the file and the rule's own sentence,
/// and a clean manifest reports nothing.
#[test]
fn every_kind_of_finding_reaches_the_engine() {
    let root: PathBuf = fixture("catalog-kinds");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "disallowed/package.json",
        br#"{"dependencies": {"zod": "^4.6.7"}}"#,
    );
    write(
        repo.as_path(),
        "duplicate/package.json",
        br#"{"devDependencies": {"a": "catalog:", "a": "catalog:"}}"#,
    );
    write(repo.as_path(), "invalid/package.json", b"[]");
    write(
        repo.as_path(),
        "malformed/package.json",
        br#"{"dependencies": []}"#,
    );
    write(
        repo.as_path(),
        "nonstring/package.json",
        br#"{"optionalDependencies": {"a": 1}}"#,
    );
    write(
        repo.as_path(),
        "ok/package.json",
        br#"{"dependencies": {"a": "catalog:", "b": "catalog:team", "c": "workspace:*"}, "peerDependencies": {"a": "*"}}"#,
    );
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'zod': '>=4.6.7'\n",
    );
    git(repo.as_path(), &["add", "--", "pnpm-workspace.yaml"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=workspace"],
    );
    write(
        repo.as_path(),
        "package/noentry/cli/package.json",
        br#"{"dependencies": {"missing": "catalog:"}}"#,
    );
    write(repo.as_path(), "unsupported/package.json5", b"{}");
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&[
            "disallowed",
            "duplicate",
            "invalid",
            "malformed",
            "nonstring",
            "ok",
            "package/noentry/cli",
            "unsupported",
        ]),
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![
            ("disallowed-specifier", event("disallowed/package.json")),
            ("duplicate-key", event("duplicate/package.json")),
            ("invalid-manifest", event("invalid/package.json")),
            ("malformed-section", event("malformed/package.json")),
            ("non-string-specifier", event("nonstring/package.json")),
            (
                "missing-catalog-entry",
                event("package/noentry/cli/package.json")
            ),
            (
                "unsupported-manifest-format",
                event("unsupported/package.json5")
            ),
        ]
    );
    for finding in &found {
        assert!(!finding.fix_available, "{}", finding.code);
        assert_eq!(finding.location, None);
        let shown: String = String::from(finding.path.as_ref().expect("path").text());
        assert!(
            finding.message.starts_with(shown.as_str()),
            "{}",
            finding.message
        );
    }
    // The sentence is the rule's: the section, the dependency, the offending value and the remedy.
    assert!(
        found[0]
            .message
            .contains("dependencies `zod` is \"^4.6.7\""),
        "{}",
        found[0].message
    );
    assert!(
        found[0].message.contains("workspace:*"),
        "{}",
        found[0].message
    );
    remove(root.as_path());
}

/// Files that are not manifests are never read,
/// whatever they hold,
/// and a directory named like a manifest is not one.
#[test]
fn files_that_are_not_manifests_are_ignored() {
    let root: PathBuf = fixture("catalog-ignored");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let literal: &[u8] = br#"{"dependencies": {"zod": "^4.6.7"}}"#;
    for path in [
        "package-lock.json",
        "my-package.yaml",
        "package.json.bak",
        "docs/package.jsonc",
        "docs/mypackage.json",
        "package.yaml/readme.txt",
        "package.json5/readme.txt",
        "pnpm-workspace.yaml",
    ] {
        write(repo.as_path(), path, literal);
    }
    let found: Vec<PolicyFinding> = findings_of(add_outcome(
        repo.as_path(),
        &os(&[
            "package-lock.json",
            "my-package.yaml",
            "package.json.bak",
            "docs",
            "package.yaml",
            "package.json5",
            "pnpm-workspace.yaml",
        ]),
    ));
    assert_eq!(found, Vec::<PolicyFinding>::new());
    remove(root.as_path());
}

/// `package.json5`,
/// `package.yaml` and `package.yml` are reported wherever they sit,
/// whatever bytes they hold,
///  at the root and in a nested directory.
#[test]
fn the_three_unsupported_manifest_names_are_reported() {
    let root: PathBuf = fixture("catalog-unsupported");
    let repo: PathBuf = repository(root.as_path(), "repo");
    for path in [
        "package.json5",
        "package.yaml",
        "package.yml",
        "deep/er/package.json5",
        "deep/er/package.yaml",
        "deep/er/package.yml",
    ] {
        write(repo.as_path(), path, b"\xff\xfe not text, never read");
    }
    let found: Vec<PolicyFinding> = findings_of(add_outcome(
        repo.as_path(),
        &os(&["package.json5", "package.yaml", "package.yml", "deep"]),
    ));
    let mut expected: Vec<(&'static str, EventPath)> = Vec::new();
    for path in [
        "deep/er/package.json5",
        "deep/er/package.yaml",
        "deep/er/package.yml",
        "package.json5",
        "package.yaml",
        "package.yml",
    ] {
        expected.push(("unsupported-manifest-format", event(path)));
    }
    assert_eq!(code_and_path(found.as_slice()), expected);
    remove(root.as_path());
}

/// A manifest removed in the index cannot add a literal version,
/// so a deletion is not checked.
///  A manifest that is changed again is.
#[test]
fn a_deleted_manifest_is_not_checked() {
    let root: PathBuf = fixture("catalog-deleted");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "package.json",
        br#"{"dependencies": {"zod": "^4.6.7"}}"#,
    );
    write(repo.as_path(), "package.yaml", b"name: x\n");
    git(repo.as_path(), &["add", "package.json", "package.yaml"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=manifests"],
    );
    std::fs::remove_file(repo.join("package.json")).expect("remove manifest");
    std::fs::remove_file(repo.join("package.yaml")).expect("remove yaml");
    let found: Vec<PolicyFinding> = findings_of(add_outcome(
        repo.as_path(),
        &os(&["package.json", "package.yaml"]),
    ));
    assert_eq!(found, Vec::<PolicyFinding>::new());
    // Changed again, both are checked.
    write(
        repo.as_path(),
        "package.json",
        br#"{"dependencies": {"zod": "^5"}}"#,
    );
    write(repo.as_path(), "package.yaml", b"name: y\n");
    let again: Vec<PolicyFinding> = findings_of(add_outcome(
        repo.as_path(),
        &os(&["package.json", "package.yaml"]),
    ));
    assert_eq!(
        code_and_path(again.as_slice()),
        vec![
            ("disallowed-specifier", event("package.json")),
            ("unsupported-manifest-format", event("package.yaml")),
        ]
    );
    remove(root.as_path());
}

/// A manifest is judged with the workspace file of its snapshot,
/// not with the working folder's copy when the two differ.
#[test]
fn a_manifest_uses_the_snapshot_workspace_not_the_worktree_one() {
    let root: PathBuf = fixture("catalog-snapshot");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    );
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    git(
        repo.as_path(),
        &[
            "add",
            "--",
            "pnpm-workspace.yaml",
            "package/example/cli/package.json",
        ],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=initial"]);
    // The index loses the entry while the worktree copy keeps it.
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    git(repo.as_path(), &["add", "--", "pnpm-workspace.yaml"]);
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    );
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}, "type": "module"}"#,
    );
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["package/example/cli/package.json"]),
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![(
            "missing-catalog-entry",
            event("package/example/cli/package.json")
        )]
    );
    assert!(
        found[0].message.contains("fast-xml-parser"),
        "{}",
        found[0].message
    );
    assert!(
        found[0].message.contains("catalog 'default'"),
        "{}",
        found[0].message
    );
    // The reverse direction: the snapshot has the entry while the worktree copy lacks it.
    git(repo.as_path(), &["add", "--", "pnpm-workspace.yaml"]);
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}, "sideEffects": false}"#,
    );
    let passed: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["package/example/cli/package.json"]),
    ));
    assert_eq!(passed, Vec::<PolicyFinding>::new());
    remove(root.as_path());
}

/// Removing a catalog entry still in use is refused even when only the workspace file changes.
#[test]
fn removing_an_entry_still_in_use_is_refused() {
    let root: PathBuf = fixture("catalog-removed");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    );
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    git(
        repo.as_path(),
        &[
            "add",
            "--",
            "pnpm-workspace.yaml",
            "package/example/cli/package.json",
        ],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=initial"]);
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["pnpm-workspace.yaml"]),
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![(
            "missing-catalog-entry",
            event("package/example/cli/package.json")
        )]
    );
    assert!(
        found[0]
            .message
            .contains("package/example/cli/package.json"),
        "{}",
        found[0].message
    );
    remove(root.as_path());
}

/// A reference outside the workspace package patterns is not judged for membership,
/// while a member's missing entry is refused and names an override that is not an entry.
#[test]
fn an_outside_manifest_is_not_judged_and_an_override_is_not_an_entry() {
    let root: PathBuf = fixture("catalog-outside-override");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\noverrides:\n  'fast-xml-parser': '>=5.7.0'\n",
    );
    write(
        repo.as_path(),
        "package-paused/webapp-search/exa-search/package.json",
        br#"{"dependencies": {"tsdown": "catalog:"}}"#,
    );
    git(
        repo.as_path(),
        &[
            "add",
            "--",
            "pnpm-workspace.yaml",
            "package-paused/webapp-search/exa-search/package.json",
        ],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=initial"]);
    write(
        repo.as_path(),
        "package-paused/webapp-search/exa-search/package.json",
        br#"{"dependencies": {"tsdown": "catalog:"}, "type": "module"}"#,
    );
    let paused: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["package-paused/webapp-search/exa-search/package.json"]),
    ));
    assert_eq!(paused, Vec::<PolicyFinding>::new());
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["package/example/cli/package.json"]),
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![(
            "missing-catalog-entry",
            event("package/example/cli/package.json")
        )]
    );
    assert!(
        found[0].message.contains("overrides"),
        "{}",
        found[0].message
    );
    assert!(
        found[0].message.contains("not a catalog entry"),
        "{}",
        found[0].message
    );
    remove(root.as_path());
}

/// The direct `check --all` path that CI's push checks run refuses a missing catalog entry too.
#[test]
fn a_direct_check_refuses_a_missing_catalog_entry() {
    let root: PathBuf = fixture("catalog-direct-missing");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    let mut facts: ScriptedFacts = facts_over(repo.as_path());
    let environment: Vec<(OsString, OsString)> =
        stand_in_environment(root.as_path());
    let start: StartDirectory = StartDirectory::at(repo.as_path());
    let outcome: PolicyOutcome = check_catalog_specifiers(
        &mut ContentState::new(),
        &LifecycleContent::Requested(CandidateRequest::Direct(os(&[":/"])),
        &mut facts,
        environment.as_slice(),
        &start,
    );
    let found: Vec<PolicyFinding> = findings_of(outcome);
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![(
            "missing-catalog-entry",
            event("package/example/cli/package.json")
        )]
    );
    remove(root.as_path());
}

/// A push judges spelling only:
/// an older commit's manifest that used a catalog entry passes
/// even when a newer push removes both that manifest and the entry,
/// because each commit was judged with its own list when it was made.
#[test]
fn a_push_judges_spelling_only_with_the_two_commits() {
    let root: PathBuf = fixture("catalog-push-two-commits");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    );
    git(repo.as_path(), &["add", "--", "pnpm-workspace.yaml"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    git(
        repo.as_path(),
        &["add", "--", "package/example/cli/package.json"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=older"]);
    let older_text: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let older: ObjectId = parse_object_id(older_text.trim().as_bytes()).expect("older commit");
    std::fs::remove_file(repo.join("package/example/cli/package.json")).expect("remove manifest");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=newer"]);
    let newer_text: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let newer: ObjectId = parse_object_id(newer_text.trim().as_bytes()).expect("newer commit");
    let mut facts: ScriptedFacts = facts_over(repo.as_path());
    let environment: Vec<(OsString, OsString)> =
        stand_in_environment(root.as_path());
    let start: StartDirectory = StartDirectory::at(repo.as_path());
    let outcome: PolicyOutcome = check_catalog_specifiers(
        &mut ContentState::new(),
        &LifecycleContent::Requested(CandidateRequest::Pushed(PushedScope {
            commits: vec![older, newer],
            trees: Vec::new(),
        })),
        &mut facts,
        environment.as_slice(),
        &start,
    );
    let found: Vec<PolicyFinding> = findings_of(outcome);
    assert_eq!(found, Vec::<PolicyFinding>::new());
    remove(root.as_path());
}

/// A `git add` of a new manifest passes while the list still lacks its entry,
/// because the list can be staged next or named by the commit;
/// the same files judged as one whole are refused,
/// and a wrong spelling is refused at the `git add` too.
#[test]
fn a_git_add_judges_the_spelling_and_leaves_the_entry_to_the_commit() {
    let root: PathBuf = fixture("catalog-add-order");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    git(repo.as_path(), &["add", "--", "pnpm-workspace.yaml"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=initial"]);
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    let manifest: Vec<OsString> = os(&["package/example/cli/package.json"]);
    let at_add: Vec<PolicyFinding> = findings_of(add_outcome(repo.as_path(), &manifest));
    assert_eq!(at_add, Vec::<PolicyFinding>::new());
    let as_a_whole: Vec<PolicyFinding> = findings_of(direct_outcome(repo.as_path(), &manifest));
    assert_eq!(
        code_and_path(as_a_whole.as_slice()),
        vec![(
            "missing-catalog-entry",
            event("package/example/cli/package.json")
        )]
    );
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "^5.7.0"}}"#,
    );
    let wrong_spelling: Vec<PolicyFinding> = findings_of(add_outcome(repo.as_path(), &manifest));
    assert_eq!(
        code_and_path(wrong_spelling.as_slice()),
        vec![(
            "disallowed-specifier",
            event("package/example/cli/package.json")
        )]
    );
    remove(root.as_path());
}

/// A workspace file that is present but not valid leaves the rule unchecked and the commit going.
#[test]
fn an_unreadable_workspace_file_leaves_the_rule_unchecked() {
    let root: PathBuf = fixture("catalog-bad-workspace");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), "pnpm-workspace.yaml", b"catalog: []\n");
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    );
    let outcome: PolicyOutcome = direct_outcome(
        repo.as_path(),
        &os(&["pnpm-workspace.yaml", "package/example/cli/package.json"]),
    );
    match outcome {
        PolicyOutcome::Skipped {
            message,
            path,
        } => {
            assert_eq!(path, None);
            assert!(message.contains("not checked"), "{message}");
            assert!(message.contains("pnpm-workspace.yaml"), "{message}");
        }
        other => panic!("the policy must skip the check, not {other:?}"),
    }
    remove(root.as_path());
}

/// Without candidates nothing is prepared;
/// candidates that cannot be prepared fail the policy and never pass it.
#[test]
fn no_candidates_check_nothing_and_unreadable_candidates_fail() {
    let mut idle: ScriptedFacts = scripted_facts();
    let empty_environment: Vec<(OsString, OsString)> = Vec::new();
    let start: StartDirectory = StartDirectory::at(Path::new("/"));
    assert_eq!(
        check_catalog_specifiers(
            &mut ContentState::new(),
            &LifecycleContent::None,
            &mut idle,
            empty_environment.as_slice(),
            &start,
        ),
        PolicyOutcome::Findings(Vec::new())
    );
    assert_eq!(idle.asked, Vec::<String>::new());
    assert_eq!(
        check_catalog_specifiers(
            &mut ContentState::new(),
            &LifecycleContent::Requested(CandidateRequest::Add(Vec::new())),
            &mut scripted_facts(),
            empty_environment.as_slice(),
            &start,
        ),
        PolicyOutcome::Failed {
            code: EngineFailureCode::ContentUnavailable,
            message: String::from("the scripted facts prepare no candidates"),
            path: None,
        }
    );
}
