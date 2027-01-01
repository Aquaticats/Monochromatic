//! Controls for native preparation:
//! real state unchanged,
//! the shadow's shape,
//! no hook of any kind run,
//! and no shadow left behind.

use super::*;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::{
    capture_invocation_base,
    capture_invocation_layout,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_convergence::{
    CommitConvergence,
    CommitConvergenceInput,
    converge_commit_policies,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::initialize_commit_index;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::write_private_tree;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::private_index_stage::{
    PrivateStage,
    stage_correction,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::PolicyConfig;
/// The tool-cache exemption entry these checks are built with.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::no_controls;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::shipped_checks;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    Correction,
    LifecycleContent,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repeating_a_pass_until_it_settles::Convergence;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::StageRequest;
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::git_facts;
use crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::create_shadow_repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_answer::QueryAnswer;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

/// A fixed transaction ID of the shape the registry accepts.
const TRANSACTION: &str = "0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10";

/// The bound every query of real Git in this file's controls runs under.
/// Why `FIXTURE_GIT_BOUND`:
///  it is this crate's own bound for one real-Git query of a control,
///  sixty seconds sized from the longest `fsync` stall a trivial command showed on this host (4.74 s,
///  `doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so this file names the crate's own constant rather than a number of its own.
const REAL_GIT_BOUND: std::time::Duration = FIXTURE_GIT_BOUND;

/// The longest a fixture `ssh-keygen` may run here.
/// Why twenty seconds:
///  the ed25519 key it writes took 4 to 5 ms in five runs on the rented machine this round sized it on
///  (measured 2026-12-08,
///  worst 5 ms),
///  so twenty seconds is four thousand times the measured worst and only a hang reaches it;
///  it is also the ceiling `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/quoting_bytes_for_a_shell_command_tests.rs` gives its own shell that answers in milliseconds.
const SSH_KEYGEN_BOUND: std::time::Duration = std::time::Duration::from_secs(20);

/// Everything one preparation fixture produced.
struct Fixture {
    /// Repository the transaction selects.
    repo: PathBuf,
    /// Shadow repository of the transaction.
    shadow: PathBuf,
    /// Invocation capture.
    capture: InvocationCapture,
    /// Private commit index,
    /// staged for `a.txt` only.
    commit_index: PathBuf,
    /// The commit's own scratch directory,
    /// which holds the file the native-commit configuration travels in.
    scratch: PathBuf,
    /// Intended tree of the private index.
    intended_tree: String,
}

/// The repository one preparation fixture commits in:
/// `a.txt` committed on `main`,
/// an upstream and an `onbranch` include,
/// and a change to `a.txt` in the worktree.
fn prepared_repository(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/repo.git",
        ],
    );
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/main", base.as_str()],
    );
    git(repo.as_path(), &["config", "branch.main.remote", "origin"]);
    git(
        repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/main"],
    );
    std::fs::write(
        repo.join(".git").join("branch.config"),
        "[x]\n\tv = onbranch\n",
    )
    .expect("include");
    std::fs::OpenOptions::new()
        .append(true)
        .open(repo.join(".git").join("config"))
        .and_then(|mut file| {
            use std::io::Write;
            return file.write_all(b"[includeIf \"onbranch:main\"]\n\tpath = branch.config\n");
        })
        .expect("include config");
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    return repo;
}

/// A repository with `a.txt` committed,
/// the change to `a.txt` staged privately,
/// and a shadow ready to prepare.
fn prepared_fixture(root: &Path) -> Fixture {
    return preparation_fixture(root, prepared_repository(root));
}

/// The private index,
/// the capture and the shadow of a repository,
/// taken after everything the invocation would have read is in place.
fn preparation_fixture(
    root: &Path,
    repo: PathBuf,
) -> Fixture {
    let context: GitContext = git_context();
    return preparation_fixture_with(&context, root, repo);
}

/// `preparation_fixture` in the configuration layers `context` names,
/// so a control captures and prepares under the same global configuration real Git read.
fn preparation_fixture_with(
    context: &GitContext,
    root: &Path,
    repo: PathBuf,
) -> Fixture {
    // The base is whatever the repository's branch holds now, which is the state the invocation saw.
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let layout = capture_invocation_layout(context, repo.as_path(), false).expect("layout");
    let capture: InvocationCapture =
        capture_invocation_base(context, repo.as_path(), layout).expect("capture");
    let transaction: PathBuf = root.join(format!("transaction-{TRANSACTION}"));
    std::fs::create_dir_all(&transaction).expect("transaction");
    let shadow: PathBuf = create_shadow_repository(
        context,
        repo.as_path(),
        &capture,
        TRANSACTION,
        transaction.as_path(),
    )
    .expect("shadow");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: transaction.join("captured.index"),
        commit_index: transaction.join("commit.index"),
        object_directory: shadow.join("objects"),
    };
    let pathspecs: Vec<OsString> = vec![OsString::from("a.txt")];
    let selection: IndexSelection = IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: pathspecs.as_slice(),
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base.as_str(),
    };
    initialize_commit_index(
        context,
        repo.as_path(),
        capture.layout.repository_root.as_path(),
        capture.layout.real_index_path.as_path(),
        &indexes,
        &selection,
    )
    .expect("private index");
    let intended_tree: String = write_private_tree(
        context,
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
    return Fixture {
        repo,
        shadow,
        capture,
        commit_index: indexes.commit_index,
        scratch: transaction.clone(),
        intended_tree,
    };
}

/// What:
///  A commit is built in the shadow of a repository whose directory name is not UTF-8.
/// Why:
///   The shadow lives under that Git directory,
///  and its name reached Git through `display()`,
///  which spelled the byte as U+FFFD and named a directory that does not exist:
///  Git answered "not a git repository" and the commit was not made.
#[test]
fn a_commit_names_the_shadow_by_its_bytes() {
    if !in_a_fixture_root_taking_any_name(
        "the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_preparation::tests::a_commit_names_the_shadow_by_its_bytes",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let root: PathBuf = fixture("commit-preparation-not-utf8");
    let repo: PathBuf = root.join(std::ffi::OsString::from_vec(b"rep\xefo".to_vec()));
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    let prepared: Fixture = preparation_fixture(root.as_path(), repo.clone());
    let commit: PreparedCommit = prepare(&prepared, &["--message=prepared"])
        .expect("the shadow builds the commit for a repository whose name is not UTF-8");
    assert!(!commit.oid.is_empty(), "the commit names an object");
    remove(root.as_path());
}

/// Runs the preparation of a fixture.
fn prepare(
    fixture: &Fixture,
    commit_args: &[&str],
) -> Result<PreparedCommit, PreparationError> {
    let context: GitContext = git_context();
    return prepare_with(&context, fixture, commit_args);
}

/// `prepare` with the configuration layers `context` names.
fn prepare_with(
    context: &GitContext,
    fixture: &Fixture,
    commit_args: &[&str],
) -> Result<PreparedCommit, PreparationError> {
    let commit_arguments: Vec<OsString> = commit_args.iter().map(OsString::from).collect();
    let request: PreparationRequest = PreparationRequest {
        capture: &fixture.capture,
        shadow: fixture.shadow.as_path(),
        commit_index: fixture.commit_index.as_path(),
        scratch: fixture.scratch.as_path(),
        global_args: &[],
        commit_args: commit_arguments.as_slice(),
        object_directory: None,
    };
    let code: i32 = run_native_commit(context, fixture.repo.as_path(), &request)?;
    if code != 0 {
        return Err(PreparationError::Git(GitFailure(format!(
            "git commit exited {code}"
        ))));
    }
    return read_prepared_commit(context, fixture.shadow.as_path()).map_err(PreparationError::Git);
}

/// The context of `git_context` with `GIT_CONFIG_GLOBAL` naming a file holding `text`,
/// so the capture and the native commit read the same global layer real Git reads.
fn context_with_global(
    root: &Path,
    text: &str,
) -> GitContext {
    let global: PathBuf = root.join("global.config");
    std::fs::write(global.as_path(), text).expect("global configuration");
    let mut context: GitContext = git_context();
    context.overlay.retain(|(name, _)| {
        return name != "GIT_CONFIG_GLOBAL";
    });
    context.overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_GLOBAL"),
        global.into_os_string(),
    ));
    return context;
}

/// Run real Git with the layers a context names,
/// so a control sees the configuration the person's Git saw.
fn git_in_layers(
    context: &GitContext,
    directory: &Path,
    arguments: &[&str],
) -> std::process::Output {
    // What: the fixture Git run with the variables a context names, built before it is run.
    // Why:  `output_of_within_bound` starts the child and ends a Git that never answers at `REAL_GIT_BOUND`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).cwd(directory).envClear().env('PATH', '/usr/bin:/bin');
    // ```
    let mut command = std::process::Command::new(REAL_GIT);
    command
        .current_dir(directory)
        .env_clear()
        .env("PATH", "/usr/bin:/bin");
    for (name, value) in context.overlay.iter() {
        command.env(name, value);
    }
    command.args(arguments);
    // What: the output of that one query, or a failure when the ceiling ended it.
    // Why:  `&mut command` lends the built command to the helper, which starts the child and reaps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outputOfWithinBound(command, REAL_GIT_BOUND).expect('native Git control');
    // ```
    return output_of_within_bound(&mut command, REAL_GIT_BOUND).expect("native Git control");
}

/// The name Git gives the commit object `raw` once it writes it into `repo`'s object database,
/// under `REAL_GIT_BOUND`.
/// Why `real_git_within`:
///  it hands the object's bytes to `git hash-object --stdin` from a thread of its own
///  and ends the query at the bound,
///  so a Git that never answers fails the control instead of holding the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCommitObject(repo, raw) { const answer = realGitWithin(REAL_GIT, repo, HERMETIC, ['hash-object', '-t', 'commit', '-w', '--stdin'], raw, REAL_GIT_BOUND); assert(answer.ending === 'Itself'); return text(answer.output.stdout).trim(); }
/// ```
fn write_commit_object(
    repo: &Path,
    raw: &str,
) -> String {
    // What: the two variables the query is given, which keep the host's own Git configuration out of the object.
    // Why:  `real_git_within` starts the query with an empty environment, so every variable it needs stands here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = [['GIT_CONFIG_NOSYSTEM', '1'], ['GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG]];
    // ```
    let environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
    ];
    // What: the words `git hash-object` is run with, as owned operating-system text.
    // Why:  `-t commit` hashes the bytes as a commit object, and `--stdin` reads them from the helper's thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['hash-object', '-t', 'commit', '-w', '--stdin'];
    // ```
    let arguments: Vec<OsString> = vec![
        OsString::from("hash-object"),
        OsString::from("-t"),
        OsString::from("commit"),
        OsString::from("-w"),
        OsString::from("--stdin"),
    ];
    // What: the answer of that one query, which the helper ends at `REAL_GIT_BOUND`.
    // Why:  `Some(raw.as_bytes())` hands the object's bytes to the query's standard input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = realGitWithin(REAL_GIT, repo, environment, arguments, raw, REAL_GIT_BOUND);
    // ```
    let answer: QueryAnswer = real_git_within(
        Path::new(REAL_GIT),
        Some(repo),
        environment.as_slice(),
        arguments.as_slice(),
        Some(raw.as_bytes()),
        REAL_GIT_BOUND,
    );
    // What: the status that says the query ended on its own rather than at the bound.
    // Why:  a query the bound ended printed no object name, and this control must fail naming that.
    assert_eq!(
        answer.ending,
        QueryEnding::Itself,
        "`git hash-object -t commit` did not answer within its bound"
    );
    return String::from_utf8_lossy(answer.output.stdout.as_slice())
        .trim()
        .to_string();
}

/// How many times the stand-in signer of a fixture ran.
fn signer_calls(calls: &Path) -> usize {
    return std::fs::read_to_string(calls).map_or(0, |text| {
        return text.lines().count();
    });
}

/// Append `bytes` to a file a fixture already wrote.
fn append_to(
    path: &Path,
    bytes: &[u8],
) {
    use std::io::Write;
    std::fs::OpenOptions::new()
        .append(true)
        .open(path)
        .and_then(|mut file| {
            return file.write_all(bytes);
        })
        .expect("append to the file");
}

/// Preparation leaves the real refs,
/// the real index and the worktree bytes unchanged,
///  and the prepared commit lives in the shadow.
#[test]
fn preparation_leaves_real_refs_index_and_worktree_unchanged() {
    let root: PathBuf = fixture("commit-preparation-success");
    let fixture: Fixture = prepared_fixture(root.as_path());
    let refs_before: String = git_text(fixture.repo.as_path(), &["for-each-ref"]);
    let index_before: Vec<u8> =
        std::fs::read(fixture.repo.join(".git").join("index")).expect("index");
    let head_before: String = git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]);
    let prepared: PreparedCommit = prepare(&fixture, &["-m", "message"]).expect("prepared");
    assert_eq!(
        git_text(fixture.repo.as_path(), &["for-each-ref"]),
        refs_before
    );
    assert_eq!(
        git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]),
        head_before
    );
    assert_eq!(
        std::fs::read(fixture.repo.join(".git").join("index")).expect("index"),
        index_before
    );
    assert_eq!(
        std::fs::read_to_string(fixture.repo.join("a.txt")).expect("worktree"),
        "changed\n"
    );
    assert_eq!(prepared.tree_oid, fixture.intended_tree);
    assert!(!prepared.signed);
    assert_eq!(
        git_text(fixture.shadow.as_path(), &["rev-parse", "HEAD"]),
        prepared.oid
    );
    remove(root.as_path());
}

/// The native command names the shadow and turns traditional hooks off,
/// and names no work tree.
#[test]
fn native_commit_arguments_name_the_shadow_and_turn_traditional_hooks_off() {
    let capture_root: PathBuf = fixture("commit-preparation-arguments");
    let repo: PathBuf = repository(capture_root.as_path(), "repo");
    let context = git_context();
    let layout = capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let capture: InvocationCapture =
        capture_invocation_base(&context, repo.as_path(), layout).expect("capture");
    let commit_arguments: Vec<OsString> = vec![OsString::from("-m"), OsString::from("x")];
    let global: Vec<OsString> = vec![OsString::from("-c"), OsString::from("a.b=1")];
    let request: PreparationRequest = PreparationRequest {
        capture: &capture,
        shadow: Path::new("/s"),
        commit_index: Path::new("/i"),
        scratch: Path::new("/c"),
        global_args: global.as_slice(),
        commit_args: commit_arguments.as_slice(),
        object_directory: None,
    };
    assert_eq!(
        native_commit_arguments(&request).expect("the configuration travels"),
        vec![
            "-c",
            "a.b=1",
            "--git-dir=/s",
            "-c",
            "core.hooksPath=/dev/null/cli-git-no-hooks",
            "commit",
            "-m",
            "x",
        ]
    );
    remove(capture_root.as_path());
}

/// The prepared commit's signature is read from its header block only,
/// not from the message.
#[test]
fn signature_is_read_from_the_header_block_only() {
    let root: PathBuf = fixture("commit-preparation-signed");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let shadow: PathBuf = root.join("shadow");
    std::fs::create_dir(&shadow).expect("shadow");
    git(&shadow, &["init", "--bare", "--quiet", "--template="]);
    std::fs::write(
        shadow.join("objects").join("info").join("alternates"),
        format!("{}\n", repo.join(".git").join("objects").display()),
    )
    .expect("alternates");
    git(&shadow, &["update-ref", "refs/heads/main", head.as_str()]);
    git(&shadow, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    let prepared: PreparedCommit =
        read_prepared_commit(&git_context(), shadow.as_path()).expect("read");
    assert_eq!(prepared.oid, head);
    assert!(!prepared.signed);
    remove(root.as_path());
}

/// The shadow object store of a fixture,
/// where the commit path writes its corrected blobs.
fn shadow_objects(fixture: &Fixture) -> PathBuf {
    return fixture.shadow.join("objects");
}

/// The exact bytes the prepared commit's tree holds for a path,
/// read from the shadow repository.
fn shadow_text(
    fixture: &Fixture,
    commit: &str,
    path: &str,
) -> String {
    let shadow: String = fixture.shadow.display().to_string();
    let output: std::process::Output = git(
        fixture.repo.as_path(),
        &[
            "--git-dir",
            shadow.as_str(),
            "show",
            format!("{commit}:{path}").as_str(),
        ],
    );
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// Runs the commit path's convergence over the fixture's private commit index.
fn converge_fixture(fixture: &Fixture) -> CommitConvergence {
    let objects: PathBuf = shadow_objects(fixture);
    let overlay: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("GIT_DIR"),
            fixture.repo.join(".git").into_os_string(),
        ),
        (
            OsString::from("GIT_WORK_TREE"),
            fixture.repo.as_os_str().to_os_string(),
        ),
        (
            OsString::from("GIT_INDEX_FILE"),
            fixture.commit_index.as_os_str().to_os_string(),
        ),
        (
            OsString::from("GIT_OBJECT_DIRECTORY"),
            objects.as_os_str().to_os_string(),
        ),
    ];
    let facts = git_facts(std::path::Path::new(REAL_GIT), &[], overlay.as_slice());
    let mut checks = shipped_checks(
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
            cwd: fixture.repo.as_path(),
            index: fixture.commit_index.as_path(),
            object_directory: Some(objects.as_path()),
        },
        pack: None,
    });
}

/// The final-newline correction the commit path writes reaches the prepared commit's tree.
#[test]
fn the_final_newline_correction_reaches_the_prepared_commit() {
    let root: PathBuf = fixture("preparation-final-newline");
    let mut prepared_for: Fixture = prepared_fixture(root.as_path());
    let objects: PathBuf = shadow_objects(&prepared_for);
    let uncorrected: Correction = Correction {
        path: b"a.txt".to_vec(),
        mode: CandidateMode::Regular,
        before: Rc::from(b"changed\n".as_slice()),
        after: Rc::from(b"changed".as_slice()),
    };
    let stage: PrivateStage<'_> = PrivateStage {
        context: &git_context(),
        cwd: prepared_for.repo.as_path(),
        index: prepared_for.commit_index.as_path(),
        object_directory: Some(objects.as_path()),
    };
    assert_eq!(
        stage_correction(&stage, &uncorrected),
        Ok(()),
        "the uncorrected bytes are staged"
    );
    let outcome: CommitConvergence = converge_fixture(&prepared_for);
    assert_eq!(
        outcome.convergence,
        Convergence::Settled {
            changed_passes: 1
        },
        "{:?}",
        outcome.pass.events
    );
    prepared_for.intended_tree = write_private_tree(
        &git_context(),
        prepared_for.repo.as_path(),
        prepared_for.commit_index.as_path(),
        objects.as_path(),
    )
    .expect("the corrected tree");
    let prepared: PreparedCommit = prepare(&prepared_for, &["--quiet", "-m", "corrected"])
        .expect("the corrected commit prepares");
    assert_eq!(
        shadow_text(&prepared_for, prepared.oid.as_str(), "a.txt"),
        "changed\n"
    );
    remove(root.as_path());
}

/// Both signature header spellings mark the prepared commit as signed,
/// and a signature-looking message line does not.
#[test]
fn either_signature_header_marks_the_commit_signed() {
    let root: PathBuf = fixture("commit-preparation-headers");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let parent: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let shadow: PathBuf = root.join("shadow");
    std::fs::create_dir(&shadow).expect("shadow");
    git(&shadow, &["init", "--bare", "--quiet", "--template="]);
    std::fs::write(
        shadow.join("objects").join("info").join("alternates"),
        format!("{}\n", repo.join(".git").join("objects").display()),
    )
    .expect("alternates");
    git(&shadow, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    let commit_with = |extra: &str, message: &str| -> String {
        let raw: String = format!(
            "tree {}\nparent {}\nauthor A <a@example.invalid> 1 +0000\ncommitter A <a@example.invalid> 1 +0000\n{extra}\n{message}\n",
            tree.trim(),
            parent.trim()
        );
        // What: the name Git gives that commit object once it writes the object into the real repository.
        // Why:  `write_commit_object` runs that one query under `REAL_GIT_BOUND`, so a Git that never answers fails
        //       this control at the bound instead of holding the suite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return writeCommitObject(repo, raw);
        // ```
        return write_commit_object(repo.as_path(), raw.as_str());
    };
    let signed_with = |extra: &str, message: &str| -> bool {
        let oid: String = commit_with(extra, message);
        git(&shadow, &["update-ref", "refs/heads/main", oid.as_str()]);
        return read_prepared_commit(&git_context(), shadow.as_path())
            .expect("read")
            .signed;
    };
    assert!(signed_with(
        "gpgsig -----BEGIN PGP SIGNATURE-----\n -----END PGP SIGNATURE-----\n",
        "m"
    ));
    assert!(signed_with(
        "gpgsig-sha256 -----BEGIN PGP SIGNATURE-----\n -----END PGP SIGNATURE-----\n",
        "m"
    ));
    assert!(!signed_with(
        "",
        "gpgsig in the message\n\ngpgsig-sha256 too"
    ));
    remove(root.as_path());
}

/// Each preparation failure displays its own words.
#[test]
fn each_preparation_failure_displays_its_own_words() {
    assert_eq!(
        PreparationError::Git(GitFailure(String::from("git words"))).to_string(),
        "git words"
    );
}

/// The shadow shows what a policy and a commit need:
/// `HEAD` at the base,
/// the upstream,
/// the `onbranch:` include,
/// and its own Git directory.
#[test]
fn the_shadow_shows_head_upstream_include_and_git_dir() {
    let root: PathBuf = fixture("commit-preparation-shadow-view");
    let prepared: Fixture = prepared_fixture(root.as_path());
    let base: String = git_text(prepared.repo.as_path(), &["rev-parse", "HEAD"]);
    let shadow: String = format!("--git-dir={}", prepared.shadow.display());
    let in_shadow = |arguments: &[&str]| {
        let mut all: Vec<&str> = vec![shadow.as_str()];
        all.extend_from_slice(arguments);
        return git_text(prepared.repo.as_path(), all.as_slice());
    };
    assert_eq!(in_shadow(&["rev-parse", "HEAD"]).trim(), base);
    assert_eq!(
        in_shadow(&["rev-parse", "--abbrev-ref", "@{upstream}"]).trim(),
        "origin/main"
    );
    assert_eq!(in_shadow(&["config", "--get", "x.v"]).trim(), "onbranch");
    assert_eq!(
        in_shadow(&["rev-parse", "--git-dir"]).trim(),
        prepared.shadow.display().to_string()
    );
    remove(root.as_path());
}

/// What:
///  A commit whose signing program never answers,
///  prepared in `root`,
///  with the signer the commit command names.
/// Why:
///   The two ceiling controls differ only in whether the notice thread may start,
/// so they share the step that outlasts its ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { fixture, globalArgs, commitArgs } = aCommitWhoseSignerNeverAnswers(root);
/// ```
#[cfg(unix)]
fn a_commit_whose_signer_never_answers(root: &Path) -> (Fixture, Vec<OsString>, Vec<OsString>) {
    let fixture: Fixture = prepared_fixture(root);
    let signer: PathBuf = root.join("slow-signer");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        signer.as_path(),
        b"#!/bin/sh\nexec sleep 60\n",
    );
    let global_args: Vec<OsString> = vec![
        OsString::from("-c"),
        OsString::from(format!("gpg.program={}", signer.display())),
    ];
    let commit_args: Vec<OsString> = vec![OsString::from("-S"), OsString::from("--message=x")];
    return (fixture, global_args, commit_args);
}

/// A configured hook for every hook event,
/// whatever its name,
/// does not run in the native commit,
/// and the commit succeeds:
/// the shadow's own config switches every event off.
#[cfg(unix)]
#[test]
fn a_configured_hook_for_every_event_does_not_run_in_the_native_commit() {
    let root: PathBuf = fixture("commit-preparation-no-hooks");
    let prepared: Fixture = prepared_fixture(root.as_path());
    let marker: PathBuf = root.join("hook-ran");
    for (index, event) in crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::HOOK_EVENTS.iter().enumerate() {
        let script: String = format!(
            "#!/bin/sh\necho {event} >> '{}'\nexit 7\n",
            marker.display()
        );
        let path: PathBuf = root.join(format!("hook-{index}"));
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
            path.as_path(),
            script.as_bytes(),
        );
        git(
            prepared.repo.as_path(),
            &[
                "config",
                format!("hook.named-{index}.event").as_str(),
                event,
            ],
        );
        git(
            prepared.repo.as_path(),
            &[
                "config",
                format!("hook.named-{index}.command").as_str(),
                path.to_str().expect("UTF-8"),
            ],
        );
    }
    prepare(&prepared, &["--quiet", "-m", "message"])
        .expect("no hook runs, so none can refuse the commit");
    assert!(
        !marker.exists(),
        "a hook ran: {:?}",
        std::fs::read_to_string(&marker)
    );
    remove(root.as_path());
}

/// A scratch commit whose signing program never answers is stopped at its ceiling,
/// says so in words that name what was kept,
/// leaves no process below the command,
/// and changes neither the real refs nor the real index:
/// the person's work is as it was and the same command can be run again.
#[test]
fn a_scratch_commit_that_outlasts_its_ceiling_is_stopped_and_changes_nothing() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_scratch_commit_that_outlasts_its_ceiling_is_stopped_and_changes_nothing",
        || {
            let root: PathBuf = fixture("commit-preparation-ceiling");
            let (fixture, global_args, commit_args): (Fixture, Vec<OsString>, Vec<OsString>) =
                a_commit_whose_signer_never_answers(root.as_path());
            let refs_before: String = git_text(fixture.repo.as_path(), &["for-each-ref"]);
            let index_before: Vec<u8> =
                std::fs::read(fixture.repo.join(".git").join("index")).expect("index");
            let request: PreparationRequest = PreparationRequest {
                capture: &fixture.capture,
                shadow: fixture.shadow.as_path(),
                commit_index: fixture.commit_index.as_path(),
                scratch: fixture.scratch.as_path(),
                global_args: global_args.as_slice(),
                commit_args: commit_args.as_slice(),
                object_directory: None,
            };
            let began: std::time::Instant = std::time::Instant::now();
            let outcome = run_native_commit_within(
                &git_context(),
                fixture.repo.as_path(),
                &request,
                std::time::Duration::from_millis(1500),
            );
            let lasted: std::time::Duration = began.elapsed();
            let Err(PreparationError::Git(GitFailure(said))) = outcome else {
                panic!("a step that outlasted its ceiling was not turned into a stop: {outcome:?}");
            };
            assert!(
                lasted < std::time::Duration::from_secs(20),
                "the stop did not end the step: {lasted:?}"
            );
            assert!(
                said.contains("was stopped after") && said.contains("nothing was committed"),
                "{said}"
            );
            assert!(
                said.contains("signs the commit"),
                "a signed commit's stop names the signer: {said}"
            );
            assert!(
                monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::descendants_of(
                    i32::try_from(std::process::id()).expect("pid")
                )
                .is_empty(),
                "a process was left below the command"
            );
            assert_eq!(
                git_text(fixture.repo.as_path(), &["for-each-ref"]),
                refs_before
            );
            assert_eq!(
                std::fs::read(fixture.repo.join(".git").join("index")).expect("index"),
                index_before
            );
            remove(root.as_path());
        },
    );
}

/// The repository's own `gpg.openpgp.program` beats a global legacy `gpg.program`,
/// because both name the OpenPGP program and the repository's entry comes later,
/// so the shadow's native commit must sign with the repository's program and never start the global one.
#[test]
fn the_repository_openpgp_program_beats_the_legacy_global_program() {
    let root: PathBuf = fixture("commit-preparation-legacy-gpg-program");
    let repo: PathBuf = prepared_repository(root.as_path());
    let calls: PathBuf = root.join("signer-calls");
    let signer: PathBuf = root.join("stand-in-gpg");
    let script: String = format!(
        "#!/bin/sh\ncat > /dev/null\necho call >> '{}'\necho '[GNUPG:] SIG_CREATED ' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nstand-in\\n-----END PGP SIGNATURE-----\\n'\n",
        calls.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        signer.as_path(),
        script.as_bytes(),
    );
    let context: GitContext = context_with_global(
        root.as_path(),
        "[gpg]\n\tprogram = /does-not-exist/cli-git-fixture\n",
    );
    for (setting, value) in [
        ("gpg.openpgp.program", signer.to_str().expect("UTF-8")),
        ("commit.gpgsign", "true"),
        ("user.signingkey", "fixture"),
    ] {
        git(repo.as_path(), &["config", setting, value]);
    }
    // The positive control: real Git signs this repository's commit with its own program, and starts the global one never.
    let control: std::process::Output = git_in_layers(
        &context,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=real control",
        ],
    );
    assert!(
        control.status.success(),
        "{}",
        String::from_utf8_lossy(&control.stderr)
    );
    assert!(
        git_text(repo.as_path(), &["cat-file", "commit", "HEAD"]).contains("\ngpgsig "),
        "the repository's program must sign the control, or this control proves nothing"
    );
    let after_control: usize = signer_calls(calls.as_path());
    assert_eq!(
        after_control, 1,
        "real Git ran the repository's program once"
    );
    let fixture: Fixture = preparation_fixture_with(&context, root.as_path(), repo);
    let prepared: PreparedCommit = prepare_with(
        &context,
        &fixture,
        &["--allow-empty", "--message=shadow control"],
    )
    .expect("prepared");
    assert!(
        prepared.signed,
        "the repository's program must sign in the shadow too"
    );
    assert_eq!(
        signer_calls(calls.as_path()),
        after_control + 1,
        "the shadow ran the repository's program, not the global one"
    );
    remove(root.as_path());
}

/// A trailer subsection holding an equals sign,
/// such as `[trailer "review=bot"]`,
/// names a key that a `key=value` setting cannot carry:
/// Git splits such a setting at its first equals sign,
/// so the configured trailer has to reach the shadow another way.
#[test]
fn a_trailer_subsection_holding_an_equals_sign_keeps_its_configuration() {
    let root: PathBuf = fixture("commit-preparation-trailer-equals");
    let repo: PathBuf = prepared_repository(root.as_path());
    let included: PathBuf = root.join("trailer.config");
    std::fs::write(
        included.as_path(),
        "[trailer \"review=bot\"]\n\tkey = Reviewed-by\n\tcmd = printf reviewer\n",
    )
    .expect("trailer configuration");
    // Only this exact Git directory selects the file, which is what no longer matches in the shadow.
    let condition: String = format!("includeIf.gitdir:{}/.git.path", repo.display());
    git(
        repo.as_path(),
        &[
            "config",
            condition.as_str(),
            included.to_str().expect("UTF-8"),
        ],
    );
    let trailer: &str = "review=bot: given";
    // The positive control: real Git adds the configured trailer for this token.
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=real control",
            "--trailer",
            trailer,
        ],
    );
    let control: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        control.contains("Reviewed-by: reviewer"),
        "the configured trailer must be added, or this control proves nothing: {control}"
    );
    let fixture: Fixture = preparation_fixture(root.as_path(), repo);
    prepare(
        &fixture,
        &[
            "--allow-empty",
            "--message=shadow control",
            "--trailer",
            trailer,
        ],
    )
    .expect("prepared");
    let shadow: String = git_text(fixture.shadow.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        shadow.contains("Reviewed-by: reviewer"),
        "the shadow must add the configured trailer too: {shadow}"
    );
    remove(root.as_path());
}

/// A configured value that no single argument can carry stays in the configuration files,
/// so the shadow's native commit starts and commits as real Git does.
#[test]
fn a_configuration_value_longer_than_one_argument_does_not_stop_the_native_commit() {
    let root: PathBuf = fixture("commit-preparation-long-value");
    let repo: PathBuf = prepared_repository(root.as_path());
    let value: String = "x".repeat(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::argument_limit::one_argument_limit() * 2);
    append_to(
        repo.join(".git").join("config").as_path(),
        format!("[trailer \"unused\"]\n\tkey = {value}\n").as_bytes(),
    );
    // The positive control: real Git reads the value from its file, never uses it, and commits.
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=real control",
        ],
    );
    let fixture: Fixture = preparation_fixture(root.as_path(), repo);
    let prepared: PreparedCommit =
        prepare(&fixture, &["--message=shadow control"]).expect("prepared");
    assert_eq!(prepared.tree_oid, fixture.intended_tree);
    remove(root.as_path());
}

/// A throwaway SSH signing key and the configuration that signs with it,
/// in a file an exact `gitdir` condition includes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = sshKeygen(root); const included = writeSigningConfig(root, key);
/// git(repo, ['config', `includeIf.gitdir:${repo}/.git.path`, included]);
/// ```
fn signing_included_by_exact_gitdir(
    root: &Path,
    repo: &Path,
) -> PathBuf {
    let key: PathBuf = root.join("signing-key");
    // What: the fixture `ssh-keygen` that writes the throwaway signing key, built before it is run.
    // Why:  `output_of_within_bound` starts the child and ends a generator that never answers at `SSH_KEYGEN_BOUND`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('ssh-keygen').args(['-q', '-t', 'ed25519', '-N', '', '-C', 'fixture', '-f', key]);
    // ```
    let mut command: std::process::Command = std::process::Command::new("ssh-keygen");
    command
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "fixture", "-f"])
        .arg(&key);
    // What: the output of that one generator, or a failure when the ceiling ended it.
    // Why:  `&mut command` lends the built command to the helper, which starts the child and reaps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = outputOfWithinBound(command, SSH_KEYGEN_BOUND).expect('ssh-keygen starts');
    // ```
    let made: std::process::Output =
        output_of_within_bound(&mut command, SSH_KEYGEN_BOUND).expect("ssh-keygen starts");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let included: PathBuf = root.join("signing.config");
    std::fs::write(
        included.as_path(),
        format!(
            "[commit]\n\tgpgSign = true\n[gpg]\n\tformat = ssh\n[user]\n\tsigningKey = {}\n",
            key.display()
        ),
    )
    .expect("signing configuration");
    // Only this exact Git directory selects the file, which is what no longer matches in the shadow.
    let condition: String = format!("includeIf.gitdir:{}/.git.path", repo.display());
    git(
        repo,
        &[
            "config",
            condition.as_str(),
            included.to_str().expect("UTF-8"),
        ],
    );
    return included;
}

/// A commit whose signing comes from an exact `gitdir` conditional include is signed by the shadow's native commit too:
/// the person asked for a signature,
/// and a clean unsigned commit would answer a different request.
#[test]
fn signing_from_an_exact_gitdir_include_reaches_the_shadow() {
    let root: PathBuf = fixture("commit-preparation-gitdir-signing");
    // What:
    // `TMPDIR` names the folder Git writes the text into that `ssh-keygen` signs.
    // Why:
    // the temporary folder of a test stands in its empty home below `/tmp`,
    // and the access rules of this repository's computers keep `ssh-keygen` out of that place.
    // They let it work in the build folder, where this fixture stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.env.TMPDIR = root;
    // ```
    // SAFETY: nextest runs each test in a process of its own, and this one has started no thread that reads the environment.
    unsafe { std::env::set_var("TMPDIR", root.as_path()) };
    let repo: PathBuf = prepared_repository(root.as_path());
    signing_included_by_exact_gitdir(root.as_path(), repo.as_path());
    // The positive control: real Git, in the real Git directory, signs this repository's commits.
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=native control",
        ],
    );
    let native: String = git_text(repo.as_path(), &["cat-file", "commit", "HEAD"]);
    assert!(
        native.contains("\ngpgsig "),
        "the exact gitdir include must sign, or this control proves nothing"
    );
    // The capture reads the configuration after the include is in place, as the invocation's does.
    let fixture: Fixture = preparation_fixture(root.as_path(), repo);
    // The shadow's own native commit must sign for the same reason.
    let prepared: PreparedCommit =
        prepare(&fixture, &["--allow-empty", "--message=shadow control"]).expect("prepared");
    assert!(
        prepared.signed,
        "the shadow must not turn the person's signing request into an unsigned commit"
    );
    remove(root.as_path());
}

/// A configured `[trailer ""]` is valid configuration real Git accepts,
/// so a commit carrying it through the shadow must not fail:
/// the key `trailer..key` is a trailer whose subsection is empty,
/// and it is written as the quoted empty subsection it is.
#[test]
fn an_empty_trailer_subsection_does_not_stop_the_native_commit() {
    let root: PathBuf = fixture("commit-preparation-empty-subsection");
    let repo: PathBuf = prepared_repository(root.as_path());
    // Git writes the empty subsection itself, as `[trailer ""]`.
    git(repo.as_path(), &["config", "trailer..key", "X-Empty"]);
    // The positive control: real Git commits with this configuration in place.
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=real control",
        ],
    );
    let fixture: Fixture = preparation_fixture(root.as_path(), repo);
    let prepared: PreparedCommit =
        prepare(&fixture, &["--message=shadow control"]).expect("prepared");
    assert_eq!(prepared.tree_oid, fixture.intended_tree);
    remove(root.as_path());
}

/// An `x509` signing program named in the exact `gitdir` include is the one the shadow's native commit runs:
/// a person who configured a signer does not get the default program,
/// which on this host does not exist at all.
#[test]
fn an_x509_program_from_an_exact_gitdir_include_reaches_the_shadow() {
    let root: PathBuf = fixture("commit-preparation-x509-signing");
    let repo: PathBuf = prepared_repository(root.as_path());
    let calls: PathBuf = root.join("signer-calls");
    let signer: PathBuf = root.join("stand-in-gpgsm");
    let script: String = format!(
        "#!/bin/sh\ncat > /dev/null\necho call >> '{}'\necho '[GNUPG:] SIG_CREATED ' >&2\nprintf -- '-----BEGIN SIGNED MESSAGE-----\\n\\nstand-in\\n-----END SIGNED MESSAGE-----\\n'\n",
        calls.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        signer.as_path(),
        script.as_bytes(),
    );
    let included: PathBuf = root.join("signing.config");
    std::fs::write(
        included.as_path(),
        format!(
            "[commit]\n\tgpgSign = true\n[gpg]\n\tformat = x509\n[gpg \"x509\"]\n\tprogram = {}\n[user]\n\tsigningKey = fixture\n",
            signer.display()
        ),
    )
    .expect("signing configuration");
    // Only this exact Git directory selects the file, which is what no longer matches in the shadow.
    let condition: String = format!("includeIf.gitdir:{}/.git.path", repo.display());
    git(
        repo.as_path(),
        &[
            "config",
            condition.as_str(),
            included.to_str().expect("UTF-8"),
        ],
    );
    // The positive control: real Git signs this repository's commit with the configured program.
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=real control",
        ],
    );
    assert!(
        git_text(repo.as_path(), &["cat-file", "commit", "HEAD"]).contains("\ngpgsig "),
        "the configured x509 program must sign the control, or this control proves nothing"
    );
    let after_control: usize = signer_calls(calls.as_path());
    assert_eq!(
        after_control, 1,
        "real Git ran the configured x509 program once"
    );
    let fixture: Fixture = preparation_fixture(root.as_path(), repo);
    let prepared: PreparedCommit =
        prepare(&fixture, &["--allow-empty", "--message=shadow control"]).expect("prepared");
    assert!(
        prepared.signed,
        "the shadow must sign with the configured x509 program too"
    );
    assert_eq!(
        signer_calls(calls.as_path()),
        after_control + 1,
        "the shadow ran the configured x509 program, not the default one"
    );
    remove(root.as_path());
}

/// What:
///  A commit whose notice thread the system refused still has a ceiling,
///  because the wait that owns the step ends it.
/// Why:
///   The notice thread is what ends a step at its ceiling,
/// and a process at its thread limit starts none.
///  The ceiling then had no enforcer at all:
/// a step that outlived it waited with no bound over it,
/// which is finding 1 of the fifth review of this step.
///  The bound must not depend on a thread that the same resource pressure refuses,
/// so the wait that owns the child ends it,
/// and it can,
/// because a number cannot be reused while its child is unreaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // refuseTheNextNoticeThread(); await expect(runNativeCommitWithin({ ceiling: 1500 })).rejects.toThrow('was stopped after')
/// ```
#[cfg(unix)]
#[test]
fn a_scratch_commit_whose_notice_thread_was_refused_is_stopped_at_its_ceiling() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_scratch_commit_whose_notice_thread_was_refused_is_stopped_at_its_ceiling",
        || {
            let root: PathBuf = fixture("commit-preparation-ceiling-no-notice");
            let (fixture, global_args, commit_args): (Fixture, Vec<OsString>, Vec<OsString>) =
                a_commit_whose_signer_never_answers(root.as_path());
            let refs_before: String = git_text(fixture.repo.as_path(), &["for-each-ref"]);
            let request: PreparationRequest = PreparationRequest {
                capture: &fixture.capture,
                shadow: fixture.shadow.as_path(),
                commit_index: fixture.commit_index.as_path(),
                scratch: fixture.scratch.as_path(),
                global_args: global_args.as_slice(),
                commit_args: commit_args.as_slice(),
                object_directory: None,
            };
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice::refuse_the_next_notice_thread(1);
            let began: std::time::Instant = std::time::Instant::now();
            let outcome = run_native_commit_within(
                &git_context(),
                fixture.repo.as_path(),
                &request,
                std::time::Duration::from_millis(1500),
            );
            let lasted: std::time::Duration = began.elapsed();
            let Err(PreparationError::Git(GitFailure(said))) = outcome else {
                panic!(
                    "a step that outlasted its ceiling waited with nothing to stop it: {outcome:?} after {lasted:?}"
                );
            };
            assert!(
                lasted < std::time::Duration::from_secs(20),
                "the step ran on past its ceiling although no notice thread enforced it: {lasted:?}"
            );
            assert!(
                said.contains("was stopped after") && said.contains("nothing was committed"),
                "{said}"
            );
            assert!(
                monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::descendants_of(
                    i32::try_from(std::process::id()).expect("pid")
                )
                .is_empty(),
                "a process was left below the command"
            );
            assert_eq!(
                git_text(fixture.repo.as_path(), &["for-each-ref"]),
                refs_before
            );
            remove(root.as_path());
        },
    );
}

/// The ceiling a control gives a scratch step it means to outlast:
/// short enough that a loaded host still reaches it.
const A_CEILING_A_STEP_OUTLASTS: std::time::Duration = std::time::Duration::from_millis(300);

/// The bound a control plants for a step the kernel holds,
/// and the longest a control waits for the step to be ended at it.
/// Longer than the bound and far under the five minutes the shipped bound allows.
const A_STALL_BOUND: std::time::Duration = std::time::Duration::from_millis(1_200);

/// How many times the bound the step is ended at the control holds its end past that bound.
///  More than once,
///  so the wait that owns the step is still waiting when the control lets the kernel's release go,
///  and a command that stopped waiting earlier answers before the control did.
const A_HOLD_OUTLASTS_THE_BOUND_BY: u32 = 2;

/// How many of one look's pauses the command may take to answer once the control let the step's end go.
///  A pause of the wait after a stop is one `AFTER_THE_STOP`,
///  and the notice's own end waits two half-second bounds,
///  so the answer is owed in a few of these;
///  thirty of them is a window a host that wakes this test's own thread late spends,
///  and the release's promise of an answer stays untouched.
const A_LOOKS_THE_ANSWER_MAY_TAKE: u32 = 30;

/// How long a control waits for a stand-in signer to name itself in the file it writes.
const A_SIGNER_STARTS: std::time::Duration = std::time::Duration::from_secs(20);

/// What:
///  A stand-in signing program that writes its own process number and the number of the step that started it,
///  and then takes its time.
/// Why:
///   No run on this host can put a process into uninterruptible sleep (`BOX`),
///  and a control of a scratch step that outlasts its ceiling needs a program below the step that is slow:
///  the signer is the one program the step starts that the commit's own configuration can replace.
///  What a control states is the kernel's answer about this program or about the step that started it,
///  and the step's number is the one fact a control of a hold on the step itself has no other way to read.
///  Both numbers are written once and end with a line break,
///  so a reader takes a number that was really written rather than the first half of one still being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { fixture, globalArgs, commitArgs, numberFile } = aSignerThatReportsItself(root, 2);
/// ```
#[cfg(unix)]
fn a_signer_that_reports_itself(
    root: &Path,
    seconds: &str,
) -> (Fixture, Vec<OsString>, Vec<OsString>, PathBuf) {
    let fixture: Fixture = prepared_fixture(root);
    let signer: PathBuf = root.join("slow-signer");
    let number_file: PathBuf = root.join("signer-number");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s %s\\n' \"$$\" \"$PPID\" > '{}'\ncat > /dev/null\nsleep {seconds}\necho '[GNUPG:] SIG_CREATED ' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nstand-in\\n-----END PGP SIGNATURE-----\\n'\n",
        number_file.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        signer.as_path(),
        script.as_bytes(),
    );
    let global_args: Vec<OsString> = vec![
        OsString::from("-c"),
        OsString::from(format!("gpg.program={}", signer.display())),
        OsString::from("-c"),
        OsString::from("user.signingkey=fixture"),
    ];
    let commit_args: Vec<OsString> = vec![OsString::from("-S"), OsString::from("--message=x")];
    return (fixture, global_args, commit_args, number_file);
}

/// What:
///  The two process numbers a stand-in signer writes:
///  its own,
///  and the step that started it.
/// Why:
///  A control of a program below the step states the kernel's answer about that program,
///  and a control of the step's own hold states it about the step,
///  which is the process the kernel calls the signer's parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSignerAndTheStep = { signer: number; step: number };
/// ```
#[cfg(unix)]
struct TheSignerAndTheStep {
    /// The signing program's own number.
    signer: i32,
    /// The number of the `git commit` that started it.
    step: i32,
}

/// What:
///  The two numbers a stand-in signer wrote,
///  waited for no longer than `bound`,
///  so a signer that never started fails the control instead of hanging it.
/// Why:
///  A number read from a line the signer is still writing is the first half of another process's number,
///  and a control that stated the kernel's answer about it would name a process this control never started.
///  Only a line that ended is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { signer, step } = theSignerAndTheStepIn(file, 20_000);
/// ```
#[cfg(unix)]
fn the_signer_and_the_step_in(
    file: &Path,
    bound: std::time::Duration,
) -> TheSignerAndTheStep {
    let deadline: std::time::Instant = std::time::Instant::now() + bound;
    loop {
        if let Ok(text) = std::fs::read_to_string(file)
            && let Some(numbers) = the_two_numbers_in(text.as_str())
        {
            return numbers;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the stand-in signer never wrote its number to {}",
            file.display()
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// What:
///  The signer's number and the step's number,
///  read from the line the signer wrote,
///  and nothing at all until that line ended.
/// Why:
///  The two numbers are one line,
///  so the end of the text is the end of the line:
///  a file that does not end there is one the signer is still writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numbers = theTwoNumbersIn('1234 1230\n'); // { signer: 1234, step: 1230 }
/// ```
#[cfg(unix)]
fn the_two_numbers_in(text: &str) -> Option<TheSignerAndTheStep> {
    let written: &str = text.strip_suffix('\n')?;
    let mut numbers = written.split_whitespace();
    let signer: i32 = numbers.next()?.parse().ok()?;
    let step: i32 = numbers.next()?.parse().ok()?;
    return Some(TheSignerAndTheStep {
        signer,
        step,
    });
}

/// The process number a stand-in signer wrote for itself,
/// waited for no longer than `bound`,
/// so a signer that never started fails the control instead of hanging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const number = theNumberIn(file, 20_000);
/// ```
#[cfg(unix)]
fn the_number_in(
    file: &Path,
    bound: std::time::Duration,
) -> i32 {
    return the_signer_and_the_step_in(file, bound).signer;
}

/// What:
///  A commit whose scratch step outlasts its ceiling while the kernel holds the program below it lands,
///  and the branch it prepared holds exactly one commit.
/// Why:
///   On 2026-11-11 an ordinary commit failed this way and the same command succeeded eleven seconds later:
///  the step was slow,
///  not stuck,
///  and the ceiling ended a commit that would have landed.
///  The control states the kernel's answer about the signer,
///  which is the whole of what a stalled disk gives the step,
///  and the commit,
///  the signer and the shadow repository are real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { fixture, ... } = aSignerThatReportsItself(root, 2); theKernelHolds(number); const code = runNativeCommitWithin({ ceiling: 300 }); expect(code).toBe(0); expect(shadowCount(`${base}..HEAD`)).toBe(1)
/// ```
#[cfg(unix)]
#[test]
fn a_scratch_commit_the_kernel_holds_past_its_ceiling_lands_exactly_one_commit() {
    let _look_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::take_the_window();
    let _notice_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::take_the_window();
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::plant_the_stall_ceiling(
        A_LONGER_STALL_BOUND,
    );
    let root: PathBuf = fixture("commit-preparation-a-disk-wait");
    let (fixture, global_args, commit_args, number_file): (
        Fixture,
        Vec<OsString>,
        Vec<OsString>,
        PathBuf,
    ) = a_signer_that_reports_itself(root.as_path(), "2");
    let base: String = git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]);
    let request: PreparationRequest = PreparationRequest {
        capture: &fixture.capture,
        shadow: fixture.shadow.as_path(),
        commit_index: fixture.commit_index.as_path(),
        scratch: fixture.scratch.as_path(),
        global_args: global_args.as_slice(),
        commit_args: commit_args.as_slice(),
        object_directory: None,
    };
    let planting = {
        let watched: PathBuf = number_file.clone();
        std::thread::spawn(move || {
            let number: i32 = the_number_in(watched.as_path(), A_SIGNER_STARTS);
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
                number, "gpg",
            );
        })
    };
    let outcome: Result<i32, PreparationError> = run_native_commit_within(
        &git_context(),
        fixture.repo.as_path(),
        &request,
        A_CEILING_A_STEP_OUTLASTS,
    );
    planting.join().expect("the control's thread");
    assert_eq!(
        outcome.expect("a commit whose step the kernel held past its ceiling lands"),
        0
    );
    let shadow: String = format!("--git-dir={}", fixture.shadow.display());
    let made: String = git_text(
        fixture.repo.as_path(),
        &[
            shadow.as_str(),
            "rev-list",
            "--count",
            format!("{base}..HEAD").as_str(),
        ],
    );
    assert_eq!(made.trim(), "1", "the commit was made once and not twice");
    assert_eq!(
        git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        base,
        "the person's branch is where it was"
    );
    remove(root.as_path());
}

/// What:
///  A commit whose scratch step the kernel never releases is ended at the bound it is waited for,
///  answers only once the kernel lets it go,
///  and says the step was already waited for before it was stopped.
/// Why:
///   A step nothing will release still ends the command,
///  never the other way round;
///  the bound a control plants is a second,
///  so a step ended at its ceiling instead of the bound fails this control by time alone.
///  The control states both of the facts a call a signal cannot end gives the wait:
///  the kernel's answer about the step's state,
///  which no run on this host can produce (`BOX`),
///  and the step's end not collected until the control lets it go.
///  Without the second the step acts on the stop at once,
///  the wait after that stop returns before its first look,
///  and the control passes on a wait it never made.
///  The control lets that end go at twice the bound,
///  and what it times after that is the command's answer and never the kernel's release:
///  the release waits for the kernel with no bound (`SPEC.md`,
///  the owner's 2026-11-10 answer,
///  "Keep waiting and say so"),
///  so no window of a control's can bound the wait the kernel's own call makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const began = now(); holdTheReap(); const outcome = runNativeCommitWithin({ ceiling: 300 }); expect(began.elapsed() >= 2_400).toBe(true); expect(outcome.message).toContain('held it in a disk wait')
/// ```
#[cfg(unix)]
#[test]
fn a_scratch_commit_the_kernel_never_releases_is_ended_with_a_message() {
    let _look_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::take_the_window();
    let _notice_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::take_the_window();
    let _reap_window: std::sync::MutexGuard<'_, ()> =
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window(
        );
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::plant_the_stall_ceiling(
        A_STALL_BOUND,
    );
    let root: PathBuf = fixture("commit-preparation-never-released");
    let (fixture, global_args, commit_args, number_file): (
        Fixture,
        Vec<OsString>,
        Vec<OsString>,
        PathBuf,
    ) = a_signer_that_reports_itself(root.as_path(), "600");
    let refs_before: String = git_text(fixture.repo.as_path(), &["for-each-ref"]);
    let request: PreparationRequest = PreparationRequest {
        capture: &fixture.capture,
        shadow: fixture.shadow.as_path(),
        commit_index: fixture.commit_index.as_path(),
        scratch: fixture.scratch.as_path(),
        global_args: global_args.as_slice(),
        commit_args: commit_args.as_slice(),
        object_directory: None,
    };
    // What: The step's end is not collected until the control lets it go.
    // Why:  A step inside a call a signal cannot end acts on `SIGKILL` only when that call returns,
    //       so this is the other half of what such a hold gives the wait,
    //       and it is held before the step starts so no wait of the command can meet it unheld.
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
    let let_go_at: std::time::Duration = A_STALL_BOUND * A_HOLD_OUTLASTS_THE_BOUND_BY;
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(let_go_at);
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go(
        );
    });
    let planting = {
        let watched: PathBuf = number_file.clone();
        std::thread::spawn(move || {
            let step: i32 = the_signer_and_the_step_in(watched.as_path(), A_SIGNER_STARTS).step;
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
                step, "git",
            );
        })
    };
    let began: std::time::Instant = std::time::Instant::now();
    let outcome: Result<i32, PreparationError> = run_native_commit_within(
        &git_context(),
        fixture.repo.as_path(),
        &request,
        A_CEILING_A_STEP_OUTLASTS,
    );
    let lasted: std::time::Duration = began.elapsed();
    planting.join().expect("the control's thread");
    letting_go.join().expect("the control's thread");
    let Err(PreparationError::Git(GitFailure(said))) = outcome else {
        panic!("a step the kernel never released was not turned into a stop: {outcome:?}");
    };
    assert!(
        lasted >= let_go_at,
        "the command answered at {lasted:?}, and the control let the kernel's release of the step go only at {let_go_at:?}: the command never waited for the kernel"
    );
    assert!(
        lasted
            < let_go_at
                + monochromatic_starting_and_watching_programs::reaping_a_step_that_a_kill_signal_did_not_end::wait_after_the_stop_saying_the_kernel_holds_it::AFTER_THE_STOP
                    * A_LOOKS_THE_ANSWER_MAY_TAKE,
        "the kernel's release of the step was let go at {let_go_at:?} and the command answered only at {lasted:?}: nothing the kernel holds keeps it"
    );
    assert!(
        said.contains("was stopped after") && said.contains("nothing was committed"),
        "{said}"
    );
    assert!(
        said.contains("held it in a disk wait"),
        "the words do not say the step was already waited for: {said}"
    );
    assert_eq!(
        git_text(fixture.repo.as_path(), &["for-each-ref"]),
        refs_before,
        "the person's refs are as they were"
    );
    remove(root.as_path());
}

/// What:
///  A stop of a step the kernel held says it was already waited for,
///  even when the system refused the notice's thread.
/// Why:
///   The bound the step ran under is the wait's own when no notice thread kept it,
///  and a stop that named the shorter ceiling would say the wrapper ended a step at a bound it had already passed.
///  The refusal is the system's answer at a process's thread limit,
///  and a control plants it,
///  as the ceiling's own controls do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // refuseTheNextNoticeThread(); plantTheStallCeiling(1_200); const outcome = runNativeCommitWithin({ ceiling: 300 }); expect(outcome.message).toContain('held it in a disk wait')
/// ```
#[cfg(unix)]
#[test]
fn a_scratch_commit_whose_notice_thread_was_refused_still_says_the_step_was_waited_for() {
    let _look_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::take_the_window();
    let _notice_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::take_the_window();
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::plant_the_stall_ceiling(
        A_STALL_BOUND,
    );
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice::refuse_the_next_notice_thread(1);
    let root: PathBuf = fixture("commit-preparation-refused-and-held");
    let (fixture, global_args, commit_args, number_file): (
        Fixture,
        Vec<OsString>,
        Vec<OsString>,
        PathBuf,
    ) = a_signer_that_reports_itself(root.as_path(), "600");
    let request: PreparationRequest = PreparationRequest {
        capture: &fixture.capture,
        shadow: fixture.shadow.as_path(),
        commit_index: fixture.commit_index.as_path(),
        scratch: fixture.scratch.as_path(),
        global_args: global_args.as_slice(),
        commit_args: commit_args.as_slice(),
        object_directory: None,
    };
    let planting = {
        let watched: PathBuf = number_file.clone();
        std::thread::spawn(move || {
            let number: i32 = the_number_in(watched.as_path(), A_SIGNER_STARTS);
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
                number, "gpg",
            );
        })
    };
    let began: std::time::Instant = std::time::Instant::now();
    let outcome: Result<i32, PreparationError> = run_native_commit_within(
        &git_context(),
        fixture.repo.as_path(),
        &request,
        A_CEILING_A_STEP_OUTLASTS,
    );
    let lasted: std::time::Duration = began.elapsed();
    planting.join().expect("the control's thread");
    let Err(PreparationError::Git(GitFailure(said))) = outcome else {
        panic!("a step the kernel never released was not turned into a stop: {outcome:?}");
    };
    assert!(
        lasted >= A_STALL_BOUND,
        "the step was ended at its ceiling instead of the bound it is waited for: {lasted:?}"
    );
    assert!(
        said.contains("held it in a disk wait"),
        "a stop with no notice thread does not say the step was waited for: {said}"
    );
    remove(root.as_path());
}

/// How many looks a control refuses before the ceiling of the wait that owns the step comes:
/// more than the notice's thread makes that early,
/// so the look that decides the ceiling cannot succeed.
const A_FEW_LOOKS_THAT_CANNOT_BE_MADE: usize = 6;

/// A ceiling long enough that the notice's own planted ceiling comes well first,
/// so the wait that owns the step decides after it.
const A_CEILING_THE_NOTICE_DECIDES_FIRST: std::time::Duration = std::time::Duration::from_secs(6);

/// The longer ceiling a control gives a step that ends by itself,
/// far enough above the step that a loaded host cannot reach it and fail the control by time alone.
///  The shipped bound is five minutes;
///  a control whose bound is close to the step's own length fails on ordinary load,
///  because a commit under a busy host takes longer than the step alone.
const A_LONGER_STALL_BOUND: std::time::Duration = std::time::Duration::from_secs(120);

/// What:
///  A commit whose scratch step the kernel holds,
///  and whose look at its ceiling could not be made,
///  lands when the step ends.
/// Why:
///   Finding 1 of the 2026-11-12 review of the stand-aside:
///  a look that failed was read as "not held",
///  so the wait killed a step the kernel held at the usual ceiling,
///  and a commit that would have landed failed.
///  A look that failed decides nothing,
///  and the look is made again.
///  What a control states is the kernel's answer about the signer,
///  which is the whole of what a stalled disk gives the step,
///  and the commit,
///  the signer and the shadow repository are real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { fixture, ... } = aSignerThatReportsItself(root, 2); plantLooksThatCannotBeMade(6); theKernelHolds(number); const code = runNativeCommitWithin({ ceiling: 300 }); expect(code).toBe(0)
/// ```
#[cfg(unix)]
#[test]
fn a_scratch_commit_whose_ceiling_look_failed_lands_when_the_step_ends() {
    let _look_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::take_the_window();
    let _notice_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::take_the_window();
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::plant_the_stall_ceiling(
        A_LONGER_STALL_BOUND,
    );
    let root: PathBuf = fixture("commit-preparation-a-look-that-failed");
    let (fixture, global_args, commit_args, number_file): (
        Fixture,
        Vec<OsString>,
        Vec<OsString>,
        PathBuf,
    ) = a_signer_that_reports_itself(root.as_path(), "2");
    let base: String = git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]);
    let request: PreparationRequest = PreparationRequest {
        capture: &fixture.capture,
        shadow: fixture.shadow.as_path(),
        commit_index: fixture.commit_index.as_path(),
        scratch: fixture.scratch.as_path(),
        global_args: global_args.as_slice(),
        commit_args: commit_args.as_slice(),
        object_directory: None,
    };
    // Every look before the ceiling of the wait that owns the step fails, as `/proc` under a descriptor or memory limit does.
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::plant_looks_that_cannot_be_made(
        A_FEW_LOOKS_THAT_CANNOT_BE_MADE,
    );
    let planting = {
        let watched: PathBuf = number_file.clone();
        std::thread::spawn(move || {
            let number: i32 = the_number_in(watched.as_path(), A_SIGNER_STARTS);
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
                number, "gpg",
            );
        })
    };
    let outcome: Result<i32, PreparationError> = run_native_commit_within(
        &git_context(),
        fixture.repo.as_path(),
        &request,
        A_CEILING_A_STEP_OUTLASTS,
    );
    planting.join().expect("the control's thread");
    assert_eq!(
        outcome.expect(
            "a look that failed decides nothing, so a step the kernel held is waited for and lands"
        ),
        0
    );
    assert_eq!(
        git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        base,
        "the person's branch is where it was"
    );
    remove(root.as_path());
}

/// What:
///  A commit whose notice stood aside for a step the kernel held,
///  and whose wait then did not find the kernel holding it,
///  lands,
///  and no stop claims a wait that did not happen.
/// Why:
///   Finding 2 of the 2026-11-12 review of the stand-aside:
///  the two enforcers decided separately,
///  so one could stand aside while the other ended the step at the usual ceiling,
///  and the words then named the longer bound and said the step was waited for to it.
///  The stand-aside is one decision both enforcers read,
///  so the wait may not undo it,
///  and the step lands when its signer ends.
///  The kernel's hold is stated and then taken away,
///  which is a step that leaves that state and comes back to its work,
///  and no run on this host can make a real process do either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { fixture, ... } = aSignerThatReportsItself(root, 8); theKernelHolds(number); plantTheCeiling(0); await sleep(2_000); theKernelLetsGo(); const code = runNativeCommitWithin({ ceiling: 4_000 }); expect(code).toBe(0)
/// ```
#[cfg(unix)]
#[test]
fn a_ceiling_that_stood_aside_is_not_undone_by_the_other_enforcer() {
    let _look_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::take_the_window();
    let _notice_window: std::sync::MutexGuard<'_, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::take_the_window();
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::plant_the_stall_ceiling(
        A_LONGER_STALL_BOUND,
    );
    let root: PathBuf = fixture("commit-preparation-enforcers-that-met-different-states");
    let (fixture, global_args, commit_args, number_file): (
        Fixture,
        Vec<OsString>,
        Vec<OsString>,
        PathBuf,
    ) = a_signer_that_reports_itself(root.as_path(), "8");
    let base: String = git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]);
    let request: PreparationRequest = PreparationRequest {
        capture: &fixture.capture,
        shadow: fixture.shadow.as_path(),
        commit_index: fixture.commit_index.as_path(),
        scratch: fixture.scratch.as_path(),
        global_args: global_args.as_slice(),
        commit_args: commit_args.as_slice(),
        object_directory: None,
    };
    let planting = {
        let watched: PathBuf = number_file.clone();
        std::thread::spawn(move || {
            let number: i32 = the_number_in(watched.as_path(), A_SIGNER_STARTS);
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
                number, "gpg",
            );
            // The notice's own ceiling comes at its next look, while the kernel is still said to hold the signer,
            // so the notice stands aside before the wait's ceiling.
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window::plant_the_ceiling(
                std::time::Duration::ZERO,
            );
            std::thread::sleep(A_CEILING_THE_NOTICE_DECIDES_FIRST / 2);
            // The signer is at work again when the wait's own ceiling comes, so the two enforcers meet different states.
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_lets_go();
        })
    };
    let outcome: Result<i32, PreparationError> = run_native_commit_within(
        &git_context(),
        fixture.repo.as_path(),
        &request,
        A_CEILING_THE_NOTICE_DECIDES_FIRST,
    );
    planting.join().expect("the control's thread");
    assert_eq!(
        outcome.expect(
            "a ceiling that stood aside is honoured by the other enforcer, and the step lands"
        ),
        0
    );
    assert_eq!(
        git_text(fixture.repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        base,
        "the person's branch is where it was"
    );
    remove(root.as_path());
}

/// How many branches the reference-count control adds to its larger repository.
///
/// The number is the fixture's,
/// and the control's claim is that no Git child a preparation starts is asked about it.
const MANY_REFS_ABOVE_THE_FIXTURE: usize = 700;

/// What:
///  How many branches one repository lists,
///  which is the size the control varies.
///
/// Why:
///   The count is derived from the repository,
/// so a fixture that grows keeps the control honest instead of pinning a number.
fn reference_count(repo: &Path) -> usize {
    return git_text(repo, &["for-each-ref", "--format=%(refname)"])
        .lines()
        .count();
}

/// What:
///  The preparation of one fixture under a recording context:
///  the Git starts it made,
///  and how many refs its repository holds.
///
/// Why:
///   Both halves of the claim are read from the fixture itself,
/// so neither is a wall-clock assertion.
#[cfg(unix)]
fn preparation_starts(
    root: &Path,
    above_the_fixture: usize,
) -> (Vec<String>, usize) {
    let repo: PathBuf = prepared_repository(root);
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    for index in 0..above_the_fixture {
        let name: String = format!("refs/heads/measured-{index:04}");
        git(
            repo.as_path(),
            &["update-ref", name.as_str(), head.as_str()],
        );
    }
    git(repo.as_path(), &["pack-refs", "--all"]);
    // The recorder's own context names no repository, and a start that carries its input from a private file needs the
    //  repository's scratch directory (`scratch_location.rs`). A commit is always given one
    //  (`service_land_attempt_values.rs` names the batch's own common directory), so this fixture names the one it is
    //  about, as `the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs` and `a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_pass.rs` do.
    let (recorded, log) =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recording_context(
            root,
        );
    let context = crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext {
        common_dir: Some(repo.join(".git")),
        ..recorded
    };
    let prepared: Fixture = preparation_fixture_with(&context, root, repo.clone());
    prepare_with(&context, &prepared, &["--message=measured"])
        .expect("the shadow builds the commit");
    return (
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        ),
        reference_count(repo.as_path()),
    );
}

/// A commit of one branch starts the same Git children whatever the repository's ref count,
/// and none of them is asked about the repository's references.
///
/// On 2026-11-12 one `git for-each-ref` over every ref was a child of every commit and took 3.8 to 26.4
/// seconds on a busy host while real Git answered the same question in 4 to 5 milliseconds;
/// this control holds the count of starts,
/// and what they are asked,
///  to the fixture rather than to the clock.
#[cfg(unix)]
#[test]
fn a_commit_starts_no_git_child_over_the_whole_ref_store() {
    let small_root: PathBuf = fixture("commit-preparation-refs-small");
    let large_root: PathBuf = fixture("commit-preparation-refs-large");
    let (small_starts, small_refs) = preparation_starts(small_root.as_path(), 0);
    let (large_starts, large_refs) =
        preparation_starts(large_root.as_path(), MANY_REFS_ABOVE_THE_FIXTURE);
    // The starts are compared by the step each one is, never by a path of its fixture.
    let labels = |starts: &[String]| -> Vec<String> {
        return starts
            .iter()
            .map(|start| {
                let words: Vec<OsString> = start.split(' ').map(OsString::from).collect();
                return crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::git_step_label(words.as_slice());
            })
            .collect();
    };
    let over_every_ref: Vec<&String> = large_starts
        .iter()
        .chain(small_starts.iter())
        .filter(|start| {
            return start.starts_with("for-each-ref")
                || start.contains(" for-each-ref")
                || start.contains(" rev-list ")
                || start.starts_with("rev-list ");
        })
        .collect();
    assert!(over_every_ref.is_empty(), "{over_every_ref:?}");
    assert!(
        large_refs > small_refs + MANY_REFS_ABOVE_THE_FIXTURE - 1,
        "{small_refs} then {large_refs}"
    );
    assert_eq!(
        labels(&small_starts),
        labels(&large_starts),
        "a repository of {large_refs} refs against one of {small_refs}"
    );
    remove(small_root.as_path());
    remove(large_root.as_path());
}
