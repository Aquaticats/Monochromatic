//! What:
//!  Controls for the catalog-specifier check over real candidates:
//!  it asks chromapm in the two calls chromapm documents,
//!  with the exchange files of chromapm's own samples,
//!  and hands back the findings with their words and exact path bytes.
//! Why:
//!  chromapm owns the rule and its wording;
//!  these controls prove the policy gives it the snapshot's paths and bytes,
//!  starts it once for changed files it wants nothing of,
//!  and never repeats a rule itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await check(oneManifestSample)).toEqual([{ code: 'disallowed-specifier', path: 'package.json' }]);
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
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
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
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The hint controls and the stage controls live in sibling files.
#[path = "policy_catalog_specifiers_path_tests.rs"]
mod path_cases;

/// The policy inside the stage:
/// severities,
/// skips and escapes.
#[path = "policy_catalog_specifiers_stage_tests.rs"]
mod stage_cases;

/// The stand-in `chromapm` that compares its input with the sample exchange and prints the sample's answer.
const STAND_IN: &str = include_str!("catalog_specifier_stand_in.py");

/// The bytes of one file of chromapm's sample exchange.
pub(super) fn sample_file(
    scenario: &str,
    name: &str,
) -> Vec<u8> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../chromapm/cli/tests/what_other_programs_read")
        .join(scenario)
        .join(name);
    return std::fs::read(path.as_path()).expect("sample exchange file");
}

/// Read one length-prefixed byte string from a frame stream.
fn read_blob(
    bytes: &[u8],
    cursor: &mut usize,
) -> Vec<u8> {
    let mut length_bytes: [u8; 8] = [0; 8];
    length_bytes.copy_from_slice(&bytes[*cursor..*cursor + 8]);
    *cursor += 8;
    let length: usize = usize::try_from(u64::from_be_bytes(length_bytes))
        .expect("a frame length fits this machine");
    let value: Vec<u8> = bytes[*cursor..*cursor + length].to_vec();
    *cursor += length;
    return value;
}

/// The frames of one sample exchange,
/// each with its exact path bytes and its content when present.
fn sample_frames(scenario: &str) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
    let bytes: Vec<u8> = sample_file(scenario, "frames");
    let mut frames: Vec<(Vec<u8>, Option<Vec<u8>>)> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < bytes.len() {
        let path: Vec<u8> = read_blob(bytes.as_slice(), &mut cursor);
        let presence: u8 = bytes[cursor];
        cursor += 1;
        let content: Option<Vec<u8>> = match presence {
            0 => None,
            1 => Some(read_blob(bytes.as_slice(), &mut cursor)),
            other => panic!("a frame's presence byte is {other}"),
        };
        frames.push((path, content));
    }
    return frames;
}

/// The content one sample frame gives a path.
pub(super) fn sample_content(
    scenario: &str,
    path: &[u8],
) -> Vec<u8> {
    for (frame_path, content) in sample_frames(scenario) {
        if frame_path == path {
            return content.expect("the wanted sample frame holds content");
        }
    }
    panic!(
        "the sample {scenario} holds no frame for {}",
        String::from_utf8_lossy(path)
    );
}

/// The first finding line of one sample exchange as JSON.
fn sample_finding(scenario: &str) -> serde_json::Value {
    let text: String =
        String::from_utf8(sample_file(scenario, "findings")).expect("sample findings are text");
    let line: &str = text.lines().next().expect("the sample has a finding");
    return serde_json::from_str(line).expect("the sample finding is JSON");
}

/// The number of times the fixture's stand-in `chromapm` started.
pub(super) fn chromapm_starts(root: &Path) -> usize {
    return std::fs::read_to_string(root.join("chromapm-bin/chromapm.started"))
        .map(|text| return text.lines().count())
        .unwrap_or(0);
}

/// Write the stand-in `chromapm` and one sample exchange into `bin`,
/// and answer the environment naming it.
fn install_stand_in(
    bin: &Path,
    scenario: &str,
) -> Vec<(OsString, OsString)> {
    std::fs::create_dir_all(bin).expect("stand-in folder");
    let sample: PathBuf = bin.join("sample");
    let _ = std::fs::remove_dir_all(sample.as_path());
    std::fs::create_dir_all(sample.as_path()).expect("sample folder");
    for name in ["changed-paths", "wanted-paths", "frames", "findings"] {
        let source: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../chromapm/cli/tests/what_other_programs_read")
            .join(scenario)
            .join(name);
        std::fs::copy(source.as_path(), sample.join(name)).expect("sample file copy");
    }
    let all_tracked: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../chromapm/cli/tests/what_other_programs_read")
        .join(scenario)
        .join("all-tracked");
    if all_tracked.exists() {
        std::fs::copy(all_tracked.as_path(), sample.join("all-tracked"))
            .expect("all-tracked sample copy");
    }
    if scenario == "unfinished-commit" {
        std::fs::write(sample.join("unfinished"), b"").expect("unfinished marker");
    }
    let program: PathBuf = bin.join("chromapm");
    std::fs::write(program.as_path(), STAND_IN.as_bytes()).expect("stand-in chromapm");
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("stand-in mode");
    let path: OsString = OsString::from(format!("{}:/usr/bin:/bin", bin.display()));
    return vec![(OsString::from("PATH"), path)];
}

/// Write the stand-in `chromapm` into the fixture's own folder and answer the environment naming it.
pub(super) fn stand_in_environment(
    root: &Path,
    scenario: &str,
) -> Vec<(OsString, OsString)> {
    return install_stand_in(root.join("chromapm-bin").as_path(), scenario);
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

/// The check's outcome for one lifecycle over `repo` and one sample exchange.
fn outcome_in(
    repo: &Path,
    lifecycle: LifecycleContent,
    scenario: &str,
) -> PolicyOutcome {
    let mut facts: ScriptedFacts = facts_over(repo);
    let environment: Vec<(OsString, OsString)> =
        stand_in_environment(repo.parent().expect("fixture root"), scenario);
    let start: StartDirectory = StartDirectory::at(repo);
    return check_catalog_specifiers(
        &mut ContentState::new(),
        &lifecycle,
        &mut facts,
        environment.as_slice(),
        &start,
    );
}

/// The check's outcome for `git add` with these paths in `repo`.
pub(super) fn add_outcome(
    repo: &Path,
    values: &[OsString],
    scenario: &str,
) -> PolicyOutcome {
    return outcome_in(
        repo,
        LifecycleContent::Requested(CandidateRequest::Add(values.to_vec())),
        scenario,
    );
}

/// The check's outcome for these paths of `repo` as one whole,
/// as a direct check and a commit judge them.
fn direct_outcome(
    repo: &Path,
    values: &[OsString],
    scenario: &str,
) -> PolicyOutcome {
    return outcome_in(
        repo,
        LifecycleContent::Requested(CandidateRequest::Direct(values.to_vec())),
        scenario,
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

/// Commit the sample's unchanged workspace file as the repository's base.
pub(super) fn commit_sample_workspace(repo: &Path) {
    write(
        repo,
        "pnpm-workspace.yaml",
        sample_content(
            "one-manifest-with-a-literal-version",
            b"pnpm-workspace.yaml",
        )
        .as_slice(),
    );
    git(repo, &["add", "--", "pnpm-workspace.yaml"]);
    git(repo, &["commit", "--quiet", "--message=base"]);
}

/// The path as the event form of a UTF-8 name.
fn event(path: &str) -> EventPath {
    return EventPath::from_git_bytes(path.as_bytes());
}

/// The one-manifest exchange reaches the engine with the sample's code,
/// path and message,
/// after the two calls chromapm documents.
#[test]
fn the_one_manifest_sample_exchange_reaches_the_engine_with_its_words() {
    let root: PathBuf = fixture("catalog-sample-one-manifest");
    let repo: PathBuf = repository(root.as_path(), "repo");
    commit_sample_workspace(repo.as_path());
    write(
        repo.as_path(),
        "package.json",
        sample_content("one-manifest-with-a-literal-version", b"package.json").as_slice(),
    );
    write(repo.as_path(), "README.md", b"changed\n");
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["package.json", "README.md"]),
        "one-manifest-with-a-literal-version",
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![("disallowed-specifier", event("package.json"))]
    );
    let expected: serde_json::Value = sample_finding("one-manifest-with-a-literal-version");
    assert_eq!(
        found[0].message,
        expected["message"].as_str().expect("message")
    );
    assert_eq!(chromapm_starts(root.as_path()), 2);
    remove(root.as_path());
}

/// The workspace-changed exchange takes the all-tracked call and reports the manifest's missing entry.
#[test]
fn the_workspace_changed_exchange_takes_the_all_tracked_call() {
    let root: PathBuf = fixture("catalog-sample-workspace");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), "README.md", b"README\n");
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        sample_content(
            "workspace-file-changed",
            b"package/example/cli/package.json",
        )
        .as_slice(),
    );
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        sample_content(
            "one-manifest-with-a-literal-version",
            b"pnpm-workspace.yaml",
        )
        .as_slice(),
    );
    git(
        repo.as_path(),
        &[
            "add",
            "--",
            "README.md",
            "package/example/cli/package.json",
            "pnpm-workspace.yaml",
        ],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        sample_content("workspace-file-changed", b"pnpm-workspace.yaml").as_slice(),
    );
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["pnpm-workspace.yaml"]),
        "workspace-file-changed",
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![(
            "missing-catalog-entry",
            event("package/example/cli/package.json")
        )]
    );
    let expected: serde_json::Value = sample_finding("workspace-file-changed");
    assert_eq!(
        found[0].message,
        expected["message"].as_str().expect("message")
    );
    assert_eq!(chromapm_starts(root.as_path()), 3);
    remove(root.as_path());
}

/// A `git add` passes `--unfinished`,
/// which wants only the changed manifest and judges spelling only.
#[test]
fn the_unfinished_exchange_passes_unfinished_and_wants_only_the_changed_manifest() {
    let root: PathBuf = fixture("catalog-sample-unfinished");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        sample_content("unfinished-commit", b"package/example/cli/package.json").as_slice(),
    );
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    let found: Vec<PolicyFinding> = findings_of(add_outcome(
        repo.as_path(),
        &os(&["package/example/cli/package.json", "pnpm-workspace.yaml"]),
        "unfinished-commit",
    ));
    assert_eq!(found, Vec::<PolicyFinding>::new());
    assert_eq!(chromapm_starts(root.as_path()), 2);
    remove(root.as_path());
}

/// A push uses the same unfinished call,
/// so each published commit is judged by its own spelling only.
#[test]
fn a_push_uses_the_unfinished_exchange() {
    let root: PathBuf = fixture("catalog-sample-push");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "package/example/cli/package.json",
        sample_content("unfinished-commit", b"package/example/cli/package.json").as_slice(),
    );
    write(
        repo.as_path(),
        "pnpm-workspace.yaml",
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    );
    git(
        repo.as_path(),
        &[
            "add",
            "--",
            "package/example/cli/package.json",
            "pnpm-workspace.yaml",
        ],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=pushed"]);
    let text: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let commit: ObjectId = parse_object_id(text.trim().as_bytes()).expect("commit object name");
    let outcome: PolicyOutcome = outcome_in(
        repo.as_path(),
        LifecycleContent::Requested(CandidateRequest::Pushed(PushedScope {
            commits: vec![commit],
            trees: Vec::new(),
        })),
        "unfinished-commit",
    );
    assert_eq!(findings_of(outcome), Vec::<PolicyFinding>::new());
    assert_eq!(chromapm_starts(root.as_path()), 2);
    remove(root.as_path());
}

/// An unsupported manifest name is judged by name alone,
/// with the sample's answer.
#[test]
fn the_package_yaml_exchange_reports_unsupported_by_name() {
    let root: PathBuf = fixture("catalog-sample-package-yaml");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(
        repo.as_path(),
        "deep/package.yaml",
        sample_content("a-package-yaml", b"deep/package.yaml").as_slice(),
    );
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["deep/package.yaml"]),
        "a-package-yaml",
    ));
    assert_eq!(
        code_and_path(found.as_slice()),
        vec![("unsupported-manifest-format", event("deep/package.yaml"))]
    );
    let expected: serde_json::Value = sample_finding("a-package-yaml");
    assert_eq!(
        found[0].message,
        expected["message"].as_str().expect("message")
    );
    assert_eq!(chromapm_starts(root.as_path()), 2);
    remove(root.as_path());
}

/// Changed files chromapm wants nothing of cost one start and no second call.
#[test]
fn nothing_wanted_costs_one_start_and_no_second_call() {
    let root: PathBuf = fixture("catalog-sample-nothing-wanted");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), "README.md", b"README\n");
    write(repo.as_path(), "package-lock.json", b"{}\n");
    let found: Vec<PolicyFinding> = findings_of(direct_outcome(
        repo.as_path(),
        &os(&["README.md", "package-lock.json"]),
        "nothing-wanted",
    ));
    assert_eq!(found, Vec::<PolicyFinding>::new());
    assert_eq!(chromapm_starts(root.as_path()), 1);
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
