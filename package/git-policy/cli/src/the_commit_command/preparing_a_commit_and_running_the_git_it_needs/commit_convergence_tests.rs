//! Controls for the commit path's convergence over a private index:
//!  a final-newline correction lands in the private index,
//!  a second convergence over the settled index changes nothing,
//!  and a correction the index cannot take stops the path as a patch conflict.

use super::*;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::PolicyConfig;
/// The tool-cache exemption entry these checks are built with.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::no_controls;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::shipped_checks;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::StageRequest;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::git_facts;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use std::path::{
    Path,
    PathBuf,
};

/// The private index variable name,
/// as the overlay of every private Git command carries it.
const INDEX_VARIABLE: &str = "GIT_INDEX_FILE";

/// The overlay that points every Git command of the facts at the repository and its private index.
fn overlay(
    repo: &Path,
    index: &Path,
) -> Vec<(OsString, OsString)> {
    return vec![
        (
            OsString::from("GIT_DIR"),
            repo.join(".git").into_os_string(),
        ),
        (
            OsString::from("GIT_WORK_TREE"),
            repo.as_os_str().to_os_string(),
        ),
        (
            OsString::from(INDEX_VARIABLE),
            index.as_os_str().to_os_string(),
        ),
    ];
}

/// A repository whose `HEAD` holds `a.txt` with `base\n`,
/// and whose private index holds `staged` for it.
fn scene(
    name: &str,
    staged: &[u8],
) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let index: PathBuf = root.join("private-index");
    let mut read: GitRequest = GitRequest::new(repo.as_path(), &["read-tree", "HEAD"]);
    read.without_prefix = true;
    read.index = Some(index.clone());
    let output = run_git(&git_context(), &read).expect("read-tree starts");
    assert!(output.succeeded(), "{}", output.error_text());
    let stage: PrivateStage<'_> = PrivateStage {
        context: &git_context(),
        cwd: repo.as_path(),
        index: index.as_path(),
        object_directory: None,
    };
    let entry: Correction = Correction {
        path: b"a.txt".to_vec(),
        mode: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode::Regular,
        before: std::rc::Rc::from(b"base\n".as_slice()),
        after: std::rc::Rc::from(staged),
    };
    assert_eq!(
        stage_correction(&stage, &entry),
        Ok(()),
        "the staged text is written"
    );
    return (root, repo, index);
}

/// The blob the private index holds for `a.txt`,
/// read through the private index.
fn private_text(
    repo: &Path,
    index: &Path,
) -> String {
    let mut show: GitRequest = GitRequest::new(repo, &["show", ":a.txt"]);
    show.without_prefix = true;
    show.index = Some(index.to_path_buf());
    let output = run_git(&git_context(), &show).expect("show starts");
    assert!(output.succeeded(), "{}", output.error_text());
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// Runs the commit-path convergence over the index with the shipped policies.
fn converge_index(
    repo: &Path,
    index: &Path,
    object_directory: Option<&Path>,
) -> CommitConvergence {
    let facts = git_facts(Path::new(REAL_GIT), &[], overlay(repo, index).as_slice());
    let mut checks: ShippedChecks<_> = shipped_checks(
        facts,
        os_arguments(&[]),
        LifecycleContent::Requested(CandidateRequest::Staged(vec![OsString::from("a.txt")])),
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    let request: StageRequest = StageRequest {
        trigger: Trigger::PreForward,
        config: PolicyConfig::defaults(),
        controls: no_controls(),
        selected: Vec::new(),
    };
    return converge_commit_policies(CommitConvergenceInput {
        request: &request,
        checks: &mut checks,
        stage: PrivateStage {
            context: &git_context(),
            cwd: repo,
            index,
            object_directory,
        },
        pack: None,
    });
}

/// What:
///  The commit's patch-enabled pass lands the Markdown rewrite the policy promises,
///  and the committed blob holds the object URL.
/// Why:
///  The hint beside the finding says "the commit applies the linter's corrections itself",
///  the repository's own configuration says the rewrite happens inside the commit transaction,
///  and the owner decided on 2026-09-06 that the pre-forward policy autofixes staged Markdown inside the commit;
///  a commit that only warns hands the person the original link instead.
///  The person's working file deliberately holds other prose,
///  so a correction taken from it would show here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await stage('README.md', '![image](image.png)\n'); const outcome = await convergeCommitPolicies(...); expect(outcome.changedPaths).toEqual(['README.md']); expect(await show('HEAD:README.md')).toContain('https://lfs.example.com/org/repo/');
/// ```
#[test]
fn the_markdown_rewrite_lands_in_the_commit_index() {
    let (root, repo, index): (PathBuf, PathBuf, PathBuf) =
        scene("commit-markdown-rewrite", b"changed\n");
    // The repository that declares an endpoint, tracks PNGs with LFS and holds the image the candidate links.
    std::fs::write(
        repo.join(".lfsconfig"),
        b"[lfs]\nurl = https://lfs.example.com/org/repo\n",
    )
    .expect("endpoint");
    std::fs::write(repo.join(".gitattributes"), b"*.png filter=lfs\n").expect("attributes");
    std::fs::write(repo.join("image.png"), b"image bytes").expect("image");
    let staged: &str = "![image](image.png)\n";
    std::fs::write(repo.join("README.md"), staged).expect("candidate");
    let mut add: GitRequest = GitRequest::new(repo.as_path(), &["add", "--", "README.md"]);
    add.without_prefix = true;
    add.index = Some(index.clone());
    assert!(
        run_git(&git_context(), &add)
            .expect("private add")
            .succeeded()
    );
    // The working file is not what the commit holds: the correction must come from the staged bytes.
    std::fs::write(repo.join("README.md"), b"unstaged prose\n").expect("unstaged text");
    let facts = git_facts(
        Path::new(REAL_GIT),
        &[],
        overlay(repo.as_path(), index.as_path()).as_slice(),
    );
    let mut checks: ShippedChecks<_> = shipped_checks(
        facts,
        os_arguments(&[]),
        LifecycleContent::Requested(CandidateRequest::Staged(vec![OsString::from("README.md")])),
        Vec::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    let config: crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::CliGitConfig =
        crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::turning_settings_text_into_typed_settings::parse_config(r#"{"policies":{"markdown/autofix":"warn"}}"#)
            .expect("policy config");
    let request: StageRequest = StageRequest {
        trigger: Trigger::PreForward,
        config: config.policies,
        controls: no_controls(),
        selected: Vec::new(),
    };
    let outcome: CommitConvergence = converge_commit_policies(CommitConvergenceInput {
        request: &request,
        checks: &mut checks,
        stage: PrivateStage {
            context: &git_context(),
            cwd: repo.as_path(),
            index: index.as_path(),
            object_directory: None,
        },
        pack: None,
    });
    assert_eq!(
        outcome.convergence,
        Convergence::Settled {
            changed_passes: 1
        },
        "{:?}",
        outcome.pass.events
    );
    assert_eq!(outcome.changed_paths, vec![b"README.md".to_vec()]);
    let mut show: GitRequest = GitRequest::new(repo.as_path(), &["show", ":README.md"]);
    show.without_prefix = true;
    show.index = Some(index.clone());
    let committed: Vec<u8> = run_git(&git_context(), &show).expect("staged blob").stdout;
    let text: String = String::from_utf8_lossy(committed.as_slice()).into_owned();
    assert!(
        text.starts_with("![image](https://lfs.example.com/org/repo/"),
        "the staged Markdown holds the object URL: {text}"
    );
    assert!(
        !text.contains("unstaged"),
        "the working file's prose never enters the commit: {text}"
    );
    remove(root.as_path());
}

/// The final-newline correction is written into the private index,
/// and the path is reported once.
#[test]
fn the_final_newline_correction_lands_in_the_private_index() {
    let (root, repo, index): (PathBuf, PathBuf, PathBuf) =
        scene("commit-convergence-newline", b"changed");
    let outcome: CommitConvergence = converge_index(repo.as_path(), index.as_path(), None);
    assert_eq!(
        outcome.convergence,
        Convergence::Settled {
            changed_passes: 1
        },
        "{:?}",
        outcome.pass.events
    );
    assert_eq!(outcome.changed_paths, vec![b"a.txt".to_vec()]);
    assert_eq!(private_text(repo.as_path(), index.as_path()), "changed\n");
    remove(root.as_path());
}

/// Converging a settled private index changes nothing and reports no paths.
#[test]
fn a_settled_private_index_is_left_unchanged() {
    let (root, repo, index): (PathBuf, PathBuf, PathBuf) =
        scene("commit-convergence-settled", b"already\n");
    let outcome: CommitConvergence = converge_index(repo.as_path(), index.as_path(), None);
    assert_eq!(
        outcome.convergence,
        Convergence::Settled {
            changed_passes: 0
        },
        "{:?}",
        outcome.pass.events
    );
    assert!(outcome.changed_paths.is_empty());
    assert_eq!(private_text(repo.as_path(), index.as_path()), "already\n");
    remove(root.as_path());
}

/// Whether an engine failure event names a patch conflict on the path.
fn names_conflict(
    events: &[PolicyEvent],
    path_name: &str,
) -> bool {
    for event in events {
        if let PolicyEvent::EngineFailure {
            code: EngineFailureCode::PatchConflict,
            path: Some(path),
            ..
        } = event
            && path.text() == path_name
        {
            return true;
        }
    }
    return false;
}

/// A correction whose blob cannot be written stops the path as `patch-conflict`,
/// naming the path.
#[test]
fn a_correction_the_index_cannot_take_is_a_patch_conflict() {
    let (root, repo, index): (PathBuf, PathBuf, PathBuf) =
        scene("commit-convergence-conflict", b"changed");
    let blocked: PathBuf = root.join("not-a-directory");
    std::fs::write(&blocked, b"a file").expect("blocker");
    let outcome: CommitConvergence =
        converge_index(repo.as_path(), index.as_path(), Some(blocked.as_path()));
    assert_eq!(outcome.convergence, Convergence::Blocked);
    let coded: bool = names_conflict(outcome.pass.events.as_slice(), "a.txt");
    assert!(coded, "{:?}", outcome.pass.events);
    remove(root.as_path());
}

/// The loop's cycle check reads the stored states through `snapshots_equal`:
///  a correction and its reversal store a state equal to the uncorrected one,
///  and no other pair of the three states is equal.
#[test]
fn stored_states_compare_equal_exactly_when_the_corrected_bytes_match() {
    let (root, repo, index): (PathBuf, PathBuf, PathBuf) =
        scene("commit-convergence-states", b"changed");
    let facts = git_facts(
        Path::new(REAL_GIT),
        &[],
        overlay(repo.as_path(), index.as_path()).as_slice(),
    );
    let mut checks: ShippedChecks<_> = shipped_checks(
        facts,
        os_arguments(&[]),
        LifecycleContent::Requested(CandidateRequest::Staged(vec![OsString::from("a.txt")])),
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    let request: StageRequest = StageRequest {
        trigger: Trigger::PreForward,
        config: PolicyConfig::defaults(),
        controls: no_controls(),
        selected: Vec::new(),
    };
    checks.can_apply_patches = true;
    let context = git_context();
    let mut passes: CommitPasses<'_, _> = CommitPasses::new(CommitConvergenceInput {
        request: &request,
        checks: &mut checks,
        stage: PrivateStage {
            context: &context,
            cwd: repo.as_path(),
            index: index.as_path(),
            object_directory: None,
        },
        pack: None,
    });
    assert_eq!(passes.run_pass(0), ConvergencePass::Proposed);
    assert!(passes.apply(1), "the final-newline correction is written");
    let reversal: Correction = Correction {
        path: b"a.txt".to_vec(),
        mode: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode::Regular,
        before: std::rc::Rc::from(b"changed\n".as_slice()),
        after: std::rc::Rc::from(b"changed".as_slice()),
    };
    passes.checks.content.propose(reversal);
    assert!(passes.apply(2), "the reversal is written");
    assert!(
        !passes.snapshots_equal(0, 1),
        "the corrected state differs from the uncorrected one"
    );
    assert!(
        !passes.snapshots_equal(1, 2),
        "the reversed state differs from the corrected one"
    );
    assert!(
        passes.snapshots_equal(0, 2),
        "the reversed state repeats the uncorrected one"
    );
    assert!(passes.snapshots_equal(1, 1), "a state equals itself");
    remove(root.as_path());
}

/// A correction names its file by bytes,
/// so a name that is not UTF-8 reaches the private index unchanged
///  and is listed back with the same bytes.
#[test]
fn a_correction_of_a_name_that_is_not_utf8_is_written_by_its_bytes() {
    let (root, repo, index): (PathBuf, PathBuf, PathBuf) =
        scene("commit-convergence-odd-name", b"changed\n");
    let stage: PrivateStage<'_> = PrivateStage {
        context: &git_context(),
        cwd: repo.as_path(),
        index: index.as_path(),
        object_directory: None,
    };
    let entry: Correction = Correction {
        path: b"caf\xe9.txt".to_vec(),
        mode: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode::Regular,
        before: std::rc::Rc::from(b"".as_slice()),
        after: std::rc::Rc::from(b"odd\n".as_slice()),
    };
    assert_eq!(stage_correction(&stage, &entry), Ok(()));
    let mut listing: GitRequest = GitRequest::new(repo.as_path(), &["ls-files", "-z"]);
    listing.without_prefix = true;
    listing.index = Some(index.clone());
    let output = run_git(&git_context(), &listing).expect("ls-files starts");
    let names: Vec<&[u8]> = output
        .stdout
        .split(|byte| {
            return *byte == 0;
        })
        .filter(|name| {
            return !name.is_empty();
        })
        .collect();
    assert_eq!(names, vec![b"a.txt".as_slice(), b"caf\xe9.txt".as_slice()]);
    remove(root.as_path());
}

/// The patch-conflict failure names a file whose name is not UTF-8 by its readable text and its exact bytes.
#[test]
fn a_patch_conflict_over_a_name_that_is_not_utf8_carries_the_exact_bytes() {
    let pass: PassResult = patch_conflict_pass(&[], b"caf\xe9.txt", String::from("cause"));
    let [
        PolicyEvent::EngineFailure {
            message,
            path: Some(path),
            ..
        },
    ] = pass.events.as_slice()
    else {
        panic!("expected one engine failure with a path: {:?}", pass.events);
    };
    assert_eq!(
        message,
        "Policy patch for caf\u{fffd}.txt does not apply to the private index: cause"
    );
    assert_eq!(
        (path.text(), path.exact()),
        ("caf\u{fffd}.txt", Some(b"caf\xe9.txt".as_slice()))
    );
}
