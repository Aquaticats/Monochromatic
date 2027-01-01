//! What:
//!  Controls for the changed-package version check on a commit path.
//! Why:
//!  The policy must stay clean off main and for lifecycles that apply no correction,
//!  and on main it must propose the patch rise for changed shipped content,
//!  keep a higher hand-written version,
//!  skip a test-only change of a built-output package,
//!  and report a version it cannot raise automatically.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(checkChangedPackageVersion(check)).toEqual({ kind: 'findings', findings: [] });
//! ```
/// The check under test.
use super::ChangedPackageCheck;
/// The modes a correction keeps.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// What a lifecycle asks the candidate layer for.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// The registry configuration the generator writes,
///  and its repository path.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_test_support::{
    CONFIG_PATH,
    config_text,
};
/// The finding and outcome types of a check.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
/// The shared candidates,
///  corrections and lifecycle content.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    Correction,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyNote,
    PolicyOutcome,
};
/// Scripted facts that prepare candidates with real Git.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    main_worktree,
    scripted_facts,
};
/// The lifecycle points.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// Shared fixture directories and real Git.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Shared byte handles.
use std::rc::Rc;

const MANIFEST: &str = "package/module/pkg/package.json";
const SOURCE: &str = "package/module/pkg/src/index.ts";

fn manifest(
    version: &str,
    files: &str,
) -> String {
    return format!(
        "{{\n  \"name\": \"@s/pkg\",\n  \"version\": \"{version}\",\n  \"files\": [{files}]\n}}\n"
    );
}

fn write(
    repo: &Path,
    path: &str,
    text: &str,
) {
    let file: PathBuf = repo.join(path);
    std::fs::create_dir_all(file.parent().expect("parent")).expect("directories");
    std::fs::write(file, text).expect("file");
}

/// A repository on `main` with one package committed at `version`.
fn workspace(
    name: &str,
    version: &str,
    files: &str,
) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), MANIFEST, &manifest(version, files));
    write(repo.as_path(), SOURCE, "export const value = 1;\n");
    write(
        repo.as_path(),
        "package/module/pkg/src/index.unit.test.ts",
        "test(1);\n",
    );
    write(repo.as_path(), CONFIG_PATH, &config_text(&["@s/pkg"]));
    git(repo.as_path(), &["add", "--all"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=workspace"],
    );
    return (root, repo);
}

/// The commit path's lifecycle for `paths`,
/// with the real index beside it.
fn commit_naming(
    repo: &Path,
    paths: &[&str],
) -> (LifecycleContent, PathBuf) {
    let head: String = String::from_utf8_lossy(git(repo, &["rev-parse", "HEAD"]).stdout.as_slice())
        .trim()
        .to_string();
    let base = crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::parse_object_id(head.as_bytes())
        .expect("a commit name");
    let changed: Vec<Vec<u8>> = paths
        .iter()
        .map(|path: &&str| return path.as_bytes().to_vec())
        .collect();
    return (
        LifecycleContent::Requested(CandidateRequest::StagedAtBase {
            base: Some(base),
            paths: changed,
        }),
        repo.join(".git/index"),
    );
}

fn facts_in(
    repo: &Path,
    branch: Option<&str>,
) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.to_path_buf());
    facts.location = Ok(main_worktree(repo.to_str().expect("text path"), ""));
    facts.head_reference = Ok(branch.map(String::from));
    return facts;
}

fn run_commit_check(
    name: &str,
    version: &str,
    files: &str,
    change: fn(&Path),
    changed: &[&str],
    branch: Option<&str>,
) -> (PolicyOutcome, Vec<Correction>) {
    let (root, repo): (PathBuf, PathBuf) = workspace(name, version, files);
    change(repo.as_path());
    let (lifecycle, real_index): (LifecycleContent, PathBuf) =
        commit_naming(repo.as_path(), changed);
    let mut add: Vec<&str> = vec!["add", "--"];
    add.extend_from_slice(changed);
    git(repo.as_path(), add.as_slice());
    let mut facts: ScriptedFacts = facts_in(repo.as_path(), branch);
    let mut content: ContentState = ContentState::new();
    let outcome: PolicyOutcome = super::check_changed_package_version(ChangedPackageCheck {
        content: &mut content,
        lifecycle: &lifecycle,
        facts: &mut facts,
        trigger: Trigger::PreForward,
        forwards_commit: true,
        real_index: Some(real_index.as_path()),
    });
    let proposals: Vec<Correction> = content.take_proposals();
    remove(root.as_path());
    return (outcome, proposals);
}

fn changed_source(repo: &Path) {
    write(repo, SOURCE, "export const value = 2;\n");
}

fn changed_source_and_higher_version(repo: &Path) {
    write(repo, SOURCE, "export const value = 2;\n");
    write(repo, MANIFEST, &manifest("1.1.0", "\"src\""));
}

fn changed_test_only(repo: &Path) {
    write(
        repo,
        "package/module/pkg/src/index.unit.test.ts",
        "test(2);\n",
    );
}

#[test]
fn a_lifecycle_that_does_not_commit_is_clean() {
    let mut content: ContentState = ContentState::new();
    let lifecycle: LifecycleContent = LifecycleContent::None;
    let mut facts: ScriptedFacts = scripted_facts();
    let outcome: PolicyOutcome = super::check_changed_package_version(ChangedPackageCheck {
        content: &mut content,
        lifecycle: &lifecycle,
        facts: &mut facts,
        trigger: Trigger::PreForward,
        forwards_commit: false,
        real_index: None,
    });
    assert_eq!(outcome, PolicyOutcome::Findings(Vec::new()));
}

#[test]
fn a_branch_other_than_main_is_clean() {
    let mut content: ContentState = ContentState::new();
    let lifecycle: LifecycleContent = LifecycleContent::None;
    let mut facts: ScriptedFacts = scripted_facts();
    facts.head_reference = Ok(Some(String::from("refs/heads/feature")));
    let outcome: PolicyOutcome = super::check_changed_package_version(ChangedPackageCheck {
        content: &mut content,
        lifecycle: &lifecycle,
        facts: &mut facts,
        trigger: Trigger::PreForward,
        forwards_commit: true,
        real_index: None,
    });
    assert_eq!(outcome, PolicyOutcome::Findings(Vec::new()));
}

#[test]
fn a_commit_on_main_proposes_the_patch_rise() {
    let (outcome, proposals): (PolicyOutcome, Vec<Correction>) = run_commit_check(
        "changed-commit-main",
        "1.0.0",
        "\"src\"",
        changed_source,
        &[SOURCE],
        Some("refs/heads/main"),
    );
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(vec![PolicyFinding {
            code: "changed-package-version-stale",
            message: String::from(
                "@s/pkg ships changed content on main; bump it from 1.0.0 to 1.0.1 in the same commit.",
            ),
            path: Some(EventPath::display(MANIFEST)),
            location: None,
            fix_available: true,
            commit_correction: None,
        }])
    );
    assert_eq!(
        proposals,
        vec![Correction {
            path: MANIFEST.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            before: Rc::from(manifest("1.0.0", "\"src\"").as_bytes()),
            after: Rc::from(manifest("1.0.1", "\"src\"").as_bytes()),
        }]
    );
}

#[test]
fn a_higher_hand_written_version_stays() {
    let (outcome, proposals): (PolicyOutcome, Vec<Correction>) = run_commit_check(
        "changed-commit-higher",
        "1.0.0",
        "\"src\"",
        changed_source_and_higher_version,
        &[SOURCE, MANIFEST],
        Some("refs/heads/main"),
    );
    assert_eq!(outcome, PolicyOutcome::Findings(Vec::new()));
    assert_eq!(proposals, Vec::<Correction>::new());
}

#[test]
fn a_test_only_change_of_a_built_output_package_is_clean() {
    let (outcome, proposals): (PolicyOutcome, Vec<Correction>) = run_commit_check(
        "changed-commit-test-only",
        "1.0.0",
        "\"dist/final\"",
        changed_test_only,
        &["package/module/pkg/src/index.unit.test.ts"],
        Some("refs/heads/main"),
    );
    assert_eq!(outcome, PolicyOutcome::Findings(Vec::new()));
    assert_eq!(proposals, Vec::<Correction>::new());
}

#[test]
fn an_unsupported_version_is_named_and_left_alone() {
    let (outcome, proposals): (PolicyOutcome, Vec<Correction>) = run_commit_check(
        "changed-commit-unsupported",
        "1.0.0-alpha",
        "\"src\"",
        changed_source,
        &[SOURCE],
        Some("refs/heads/main"),
    );
    let PolicyOutcome::FindingsWithNotes {
        findings,
        notes,
    } = outcome
    else {
        panic!("a note is expected, got {outcome:?}");
    };
    assert_eq!(findings, Vec::<PolicyFinding>::new());
    assert_eq!(proposals, Vec::<Correction>::new());
    assert_eq!(notes.len(), 1);
    let note: &PolicyNote = &notes[0];
    assert_eq!(note.path, None);
    assert!(
        note.message.contains("@s/pkg")
            && note.message.contains("1.0.0-alpha")
            && note.message.contains("bump it by hand"),
        "{}",
        note.message
    );
}
