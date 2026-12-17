//! What:
//!  What a commit does when the finished shadow it was handed goes between its hand-out and its last write,
//!  through the built executable and the real service:
//!  a tree that goes after the commit's own question of it and before its first write,
//!  one that goes while Git builds in it,
//!  and one that goes after Git built the commit and before it is read back.
//! Why:
//!  The tree is the wrapper's own cache,
//!  so nothing another process of the repository does to it may end a commit with a nonzero status
//!  (`SPEC.md`,
//!  "Merges and commits never fail").
//!  A commit whose grammar has left a tree that is gone builds once more in another tree and lands,
//!  and its record says so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! pauseAt('shadow-handed'); await rm(handed, { recursive: true }); release(); expect(await commit()).toLand();
//! pauseAt('shadow-readable'); await rm(handed, { recursive: true }); release(); expect(await commit()).toLand();
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::TIMING_FILE;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SHADOW_DRAWN_FOLDER;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for the paused wrapper to arrive,
/// far beyond a healthy run.
const PATIENCE: Duration = Duration::from_secs(60);

/// A repository with the service that serves it,
/// an edit the next commit names,
/// and where the paused wrapper leaves its markers.
struct Case {
    fixture: Fixture,
    repo: PathBuf,
    service: FixtureService,
    markers: PathBuf,
}

/// A repository with one commit on `main`,
/// and a file the next commit changes.
fn case(name: &str) -> Case {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["config", "commit.verbose", "false"],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "maintenance.autoDetach", "false"],
    );
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("markers");
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Case {
        fixture,
        repo,
        service,
        markers,
    };
}

/// The drawn trees the worktree's drawn folder holds now.
fn drawn_trees(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    return entries
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .filter(|path| {
            return path.is_dir()
                && path.file_name().is_some_and(|name| {
                    return name.to_string_lossy().starts_with("drawn-");
                });
        })
        .collect();
}

/// The command that commits the next edit,
/// under the service's runtime and with the marker variable armed for `phase`.
fn a_commit_paused_at(
    case: &Case,
    phase: &str,
    message: &str,
) -> Command {
    let mut command: Command = wrapped_commit(
        &case.fixture,
        case.repo.as_path(),
        &[
            "commit",
            "--quiet",
            &format!("--message={message}"),
            "--",
            "a.txt",
        ],
    );
    command.env("XDG_RUNTIME_DIR", &case.service.runtime);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:pause:{}", case.markers.display()),
    );
    return command;
}

/// What:
///  A repository whose service drew the next commit's tree,
///  with the edit that commit names,
///  and where the drawn tree is.
/// Why:
///   The draw happens beside the landing that answers a commit,
///  so a control needs one commit made before the one it means to hold.
fn a_repository_with_a_drawn_tree(name: &str) -> (Case, PathBuf) {
    let case: Case = case(name);
    std::fs::write(case.repo.join("a.txt"), "base\none\n").expect("the first edit");
    git(&case.fixture, case.repo.as_path(), &["add", "--", "a.txt"]);
    let mut first: Command = wrapped_commit(
        &case.fixture,
        case.repo.as_path(),
        &["commit", "--quiet", "--message=one", "--", "a.txt"],
    );
    first.env("XDG_RUNTIME_DIR", &case.service.runtime);
    let landed: Observed = observe(&mut first, b"");
    assert_eq!(
        landed.code,
        Some(0),
        "the commit that makes the service draw: {}",
        stderr_of(&landed)
    );
    let folder: PathBuf = case
        .repo
        .join(".git")
        .join(SHADOW_DRAWN_FOLDER)
        .join("main");
    let began: Instant = Instant::now();
    let mut drawn: Vec<PathBuf> = drawn_trees(folder.as_path());
    while drawn.is_empty() {
        assert!(
            began.elapsed() < PATIENCE,
            "the service drew the next commit's tree ahead of it"
        );
        std::thread::sleep(Duration::from_millis(10));
        drawn = drawn_trees(folder.as_path());
    }
    assert_eq!(
        drawn.len(),
        1,
        "a stock of one is what the draw keeps: {drawn:?}"
    );
    assert!(
        the_service_can_hand_a_tree_out(&case),
        "this control did not run: the fixture's service listens on an abstract socket (its runtime directory is too long for a \
         socket path), and a commit asks an abstract service for no drawn tree (`service_client_shadow_hand_out.rs`), so no \
         tree is handed and this control's scenario cannot happen here"
    );
    let handed: PathBuf = drawn.remove(0);
    std::fs::write(case.repo.join("a.txt"), "base\none\ntwo\n").expect("the second edit");
    git(&case.fixture, case.repo.as_path(), &["add", "--", "a.txt"]);
    return (case, handed);
}

/// What:
///  Whether this fixture's service listens at a named socket,
///  which is the only shape in which a commit is handed a drawn tree.
/// Why:
///   A service on an abstract socket hands nothing (`service_client_shadow_hand_out.rs`),
///  so a control of the handed-tree loss would fail for want of a tree or,
///  worse,
///  pass without the loss it names.
fn the_service_can_hand_a_tree_out(case: &Case) -> bool {
    let git_dir: PathBuf = case.repo.join(".git");
    let instance: String = instance_of(git_dir.as_path());
    return matches!(
        socket_address_of(case.service.runtime.as_path(), instance.as_str()),
        Bind::Path(_named)
    );
}

/// What:
///  Whether the commit wrote its own ref store into `tree`,
///  which is what a commit that builds in a handed tree does and a commit that left the tree stocked never does.
/// Why:
///   A control that removes "the tree the commit is building in" must know that this is that tree.
fn the_commit_built_in(tree: &Path) -> bool {
    return tree.join("packed-refs").is_file();
}

/// The last timing record the repository wrote.
fn last_record(repo: &Path) -> serde_json::Value {
    let path: PathBuf = repo.join(".git").join(TIMING_FILE);
    let text: String = std::fs::read_to_string(path.as_path()).expect("the commit's timing record");
    let last: &str = text
        .lines()
        .filter(|line| {
            return !line.trim().is_empty();
        })
        .next_back()
        .expect("one record");
    return serde_json::from_str(last).expect("a record of one commit");
}

/// What:
///  A commit that is handed a drawn tree and loses it after its own question of it,
///  and before its first write into it,
///  lands,
///  in a tree of its own or one from the pool.
/// Why:
///   The tree the service answered with is the wrapper's own cache,
///  and a tree that goes at that instant is not something the person did or can fix.
#[test]
fn a_commit_that_loses_its_handed_tree_after_its_question_still_lands() {
    let (case, handed): (Case, PathBuf) = a_repository_with_a_drawn_tree("handed-tree-taken-away");
    let mut command: Command = a_commit_paused_at(&case, "shadow-handed", "two");
    let markers: PathBuf = case.markers.clone();
    let waiting: std::thread::JoinHandle<Observed> = std::thread::spawn(move || {
        return observe(&mut command, b"");
    });
    let reached: PathBuf = markers.join("shadow-handed-1.reached");
    let began: Instant = Instant::now();
    while !reached.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the wrapper reached the instant between its question of the handed tree and its first write into it"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    // The tree goes, as another program of the repository's removal would take it.
    std::fs::remove_dir_all(handed.as_path()).expect("the handed tree goes");
    std::fs::write(markers.join("shadow-handed-1.release"), b"")
        .expect("release the paused command");
    let seen: Observed = waiting.join().expect("the paused command");
    let words: String = stderr_of(&seen);
    assert_eq!(
        seen.code,
        Some(0),
        "a commit whose handed tree went must still land: {words}"
    );
    assert!(
        !words.contains("packed-refs"),
        "nothing about the wrapper's own cache reaches the person: {words}"
    );
    let subjects: String = git_text(&case.fixture, case.repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.lines().collect::<Vec<&str>>(),
        vec!["two", "one", "base", "initial"],
        "the commit that lost its tree is on the branch, above the one the draw followed"
    );
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose handed tree loses `HEAD` before Git was asked to build in it lands in another tree,
///  and its record says so.
/// Why:
///  A removal killed after unlinking `HEAD` leaves the root directory and the rest of the tree,
///  so a question that asks only whether the root is a directory answers yes about a tree Git cannot use.
///  The build asks whether the tree still holds what it was given,
///  and a tree that has lost an entry is one the commit
///  builds in another tree rather than fails in (`service_native.rs`,
///  `build_with_git`;
///  `shadow_create_for_one_commit.rs`,
///  `the_shadow_holds_what_a_build_needs`).
#[test]
fn a_commit_whose_handed_tree_lost_head_before_git_still_lands() {
    let (case, handed): (Case, PathBuf) =
        a_repository_with_a_drawn_tree("handed-tree-lost-head-before-git");
    std::fs::write(case.markers.join("shadow-built-2.release"), b"")
        .expect("the release of a second build");
    let mut command: Command = a_commit_paused_at(&case, "shadow-built", "two");
    let markers: PathBuf = case.markers.clone();
    let waiting: std::thread::JoinHandle<Observed> = std::thread::spawn(move || {
        return observe(&mut command, b"");
    });
    let reached: PathBuf = markers.join("shadow-built-1.reached");
    let began: Instant = Instant::now();
    while !reached.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the wrapper reached the instant its shadow is built and Git is about to run in it"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        the_commit_built_in(handed.as_path()),
        "the commit wrote its ref store into the tree it was handed, so this control is exercising a handed tree"
    );
    // A removal killed after unlinking HEAD and before its last rmdir leaves exactly this.
    std::fs::remove_file(handed.join("HEAD")).expect("HEAD goes");
    assert!(
        handed.is_dir(),
        "the root of the tree is still a directory, which is all a root-only question sees"
    );
    std::fs::write(markers.join("shadow-built-1.release"), b"").expect("release the held commit");
    let seen: Observed = waiting.join().expect("the commit");
    let words: String = stderr_of(&seen);
    assert_eq!(
        seen.code,
        Some(0),
        "a commit whose handed tree lost HEAD before Git must still land: {words}"
    );
    let subjects: String = git_text(&case.fixture, case.repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.lines().collect::<Vec<&str>>(),
        vec!["two", "one", "base", "initial"],
        "the commit is on the branch"
    );
    let record: serde_json::Value = last_record(case.repo.as_path());
    let parts: &serde_json::Map<String, serde_json::Value> =
        record["buildParts"].as_object().unwrap_or_else(|| {
            panic!("the record has no build parts: {record}");
        });
    assert!(
        parts.contains_key("shadow went"),
        "the record says the shadow went and the commit built again: {record}"
    );
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose handed tree goes while Git builds in it lands,
///  in a tree of its own or one from the pool,
///  and its record says what it did.
/// Why:
///  The tree is the wrapper's own cache and a drive can fill or a person can remove one,
///  so nothing of that may end a commit with a nonzero status (`SPEC.md`,
///  "Merges and commits never fail").
#[test]
fn a_commit_whose_handed_tree_goes_while_git_builds_in_it_still_lands() {
    let (case, handed): (Case, PathBuf) =
        a_repository_with_a_drawn_tree("handed-tree-taken-during-the-build");
    // The marker of the second build is released before it is reached, so only the first build is held.
    std::fs::write(case.markers.join("shadow-built-2.release"), b"")
        .expect("the release of a second build");
    let mut command: Command = a_commit_paused_at(&case, "shadow-built", "two");
    let markers: PathBuf = case.markers.clone();
    let waiting: std::thread::JoinHandle<Observed> = std::thread::spawn(move || {
        return observe(&mut command, b"");
    });
    let reached: PathBuf = markers.join("shadow-built-1.reached");
    let began: Instant = Instant::now();
    while !reached.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the wrapper reached the instant its shadow is built and Git is about to run in it"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        the_commit_built_in(handed.as_path()),
        "the commit wrote its ref store into the tree it was handed, so this control is exercising a handed tree"
    );
    // The tree goes, as a person's removal or a full drive takes one: no sweep and no claim is involved.
    std::fs::remove_dir_all(handed.as_path()).expect("the handed tree goes");
    std::fs::write(markers.join("shadow-built-1.release"), b"").expect("release the held commit");
    let seen: Observed = waiting.join().expect("the commit");
    let words: String = stderr_of(&seen);
    assert_eq!(
        seen.code,
        Some(0),
        "a commit whose shadow went under its build must still land: {words}"
    );
    assert!(
        !words.contains("not a git repository"),
        "nothing of the wrapper's own cache reaches the person: {words}"
    );
    let subjects: String = git_text(&case.fixture, case.repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.lines().collect::<Vec<&str>>(),
        vec!["two", "one", "base", "initial"],
        "the commit is on the branch"
    );
    let record: serde_json::Value = last_record(case.repo.as_path());
    let parts: &serde_json::Map<String, serde_json::Value> =
        record["buildParts"].as_object().unwrap_or_else(|| {
            panic!("the record has no build parts: {record}");
        });
    assert!(
        parts.contains_key("shadow went"),
        "the record says the shadow went and the commit built again: {record}"
    );
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose handed tree goes after Git has built its commit and before that commit is read back out of the tree
///  lands,
///  in a tree of its own or one from the pool,
///  and its record says what it did.
/// Why:
///  Git wrote the commit and the ref that names it into the tree,
///  so a tree that goes there takes the only name of the commit Git made:
///  the object is in the real repository and nothing points at it,
///  and a read-back of the gone tree can only answer with its failure (`service_native.rs`,
///  `build_with_git`).
#[test]
fn a_commit_whose_handed_tree_goes_after_git_built_it_still_lands() {
    let (case, handed): (Case, PathBuf) =
        a_repository_with_a_drawn_tree("handed-tree-taken-after-git-built-it");
    // The marker of the second attempt is released before it is reached, so only the first attempt is held.
    std::fs::write(case.markers.join("shadow-readable-2.release"), b"")
        .expect("the release of a second attempt");
    let mut command: Command = a_commit_paused_at(&case, "shadow-readable", "two");
    let markers: PathBuf = case.markers.clone();
    let waiting: std::thread::JoinHandle<Observed> = std::thread::spawn(move || {
        return observe(&mut command, b"");
    });
    let reached: PathBuf = markers.join("shadow-readable-1.reached");
    let began: Instant = Instant::now();
    while !reached.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the wrapper reached the instant Git had built its commit in the handed tree and the commit was not yet read back"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        the_commit_built_in(handed.as_path()),
        "the commit wrote its ref store into the tree it was handed, so this control is exercising a handed tree"
    );
    // The tree goes, as a person's removal or a full drive takes one: no sweep and no claim is involved.
    std::fs::remove_dir_all(handed.as_path()).expect("the handed tree goes");
    std::fs::write(markers.join("shadow-readable-1.release"), b"")
        .expect("release the held commit");
    let seen: Observed = waiting.join().expect("the commit");
    let words: String = stderr_of(&seen);
    assert_eq!(
        seen.code,
        Some(0),
        "a commit whose shadow went before its read-back must still land: {words}"
    );
    let subjects: String = git_text(&case.fixture, case.repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.lines().collect::<Vec<&str>>(),
        vec!["two", "one", "base", "initial"],
        "the commit is on the branch"
    );
    let record: serde_json::Value = last_record(case.repo.as_path());
    let parts: &serde_json::Map<String, serde_json::Value> =
        record["buildParts"].as_object().unwrap_or_else(|| {
            panic!("the record has no build parts: {record}");
        });
    assert!(
        parts.contains_key("shadow went"),
        "the record says the shadow went and the commit built again: {record}"
    );
    remove_settled(&case.fixture);
}

/// What:
///  The one scratch tree a paused commit made,
///  or a panic naming what is there instead.
/// Why:
///  A commit's scratch tree carries the name of the attempt that made it,
///  so a control finds it by its prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchTree = (repo) => readdirSync(join(repo, '.git/monochromatic-git-policy-cli-scratch')).filter(n => n.startsWith('monochromatic-git-policy-cli-service-'))
/// ```
fn the_scratch_tree_of_the_commit(repo: &Path) -> PathBuf {
    let folder: PathBuf = repo
        .join(".git")
        .join("monochromatic-git-policy-cli-scratch");
    let entries: Vec<PathBuf> = std::fs::read_dir(folder.as_path())
        .expect("the repository scratch folder")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .filter(|path| {
            return path.is_dir()
                && path.file_name().is_some_and(|name| {
                    return name
                        .to_string_lossy()
                        .starts_with("monochromatic-git-policy-cli-service-");
                });
        })
        .collect();
    assert_eq!(
        entries.len(),
        1,
        "one commit attempt has one scratch tree: {entries:?}"
    );
    return entries.into_iter().next().expect("the tree");
}

/// What:
///  A reftable shadow that loses its tables is not a whole store,
///  and the commit is built again.
/// Why:
///  The shadow's refs live in Git's own reftable tables,
///  so a tree that lost them cannot be read or written back,
///  and a commit built in another tree lands the commit that was asked for
///  (`shadow_create_for_one_commit.rs`,
///  `the_shadow_holds_what_a_build_needs`).
#[test]
fn a_reftable_shadow_that_loses_its_tables_is_built_again() {
    let mut case: Case = case("reftable-loses-its-tables");
    let reftable: PathBuf = case.fixture.root.join("reftable");
    std::fs::create_dir(reftable.as_path()).expect("the repository directory");
    git(
        &case.fixture,
        reftable.as_path(),
        &[
            "init",
            "--quiet",
            "--ref-format=reftable",
            "--initial-branch=main",
        ],
    );
    git(
        &case.fixture,
        reftable.as_path(),
        &["config", "commit.verbose", "false"],
    );
    git(
        &case.fixture,
        reftable.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    std::fs::write(reftable.join("a.txt"), b"one\n").expect("a");
    git(&case.fixture, reftable.as_path(), &["add", "--", "a.txt"]);
    let base: String = git_text(&case.fixture, reftable.as_path(), &["rev-parse", "HEAD"]);
    case.service
        .serve(&case.fixture, reftable.join(".git").as_path());
    case.repo = reftable;
    // The build that answers the loss reaches the pause again, and this control holds only the first attempt.
    std::fs::write(case.markers.join("shadow-built-2.release"), b"")
        .expect("a second attempt may go on");
    let mut command: Command = a_commit_paused_at(&case, "shadow-built", "two");
    let markers: PathBuf = case.markers.clone();
    let waiting: std::thread::JoinHandle<Observed> = std::thread::spawn(move || {
        return observe(&mut command, b"");
    });
    let reached: PathBuf = markers.join("shadow-built-1.reached");
    let began: Instant = Instant::now();
    while !reached.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the wrapper reached the instant its reftable shadow is built"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let tables: PathBuf = the_scratch_tree_of_the_commit(case.repo.as_path())
        .join("shadow")
        .join("reftable");
    assert!(
        tables.is_dir(),
        "the shadow holds Git's tables before the loss"
    );
    std::fs::remove_dir_all(tables.as_path()).expect("the tables go");
    std::fs::write(markers.join("shadow-built-1.release"), b"").expect("release the held commit");
    let seen: Observed = waiting.join().expect("the commit");
    let words: String = stderr_of(&seen);
    assert_eq!(
        seen.code,
        Some(0),
        "the commit must land in another tree: {words}"
    );
    assert_ne!(
        git_text(&case.fixture, case.repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch moved"
    );
    remove_settled(&case.fixture);
}
