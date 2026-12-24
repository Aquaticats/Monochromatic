//! The built program refuses what it would prepare aside where the ref store stands at a path of its own,
//! and changes nothing there (issue 7270).

use super::commit::{
    remove_settled,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_running_a_command_and_reading_the_answer::git;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// How long one wrapped command of these controls may take:
/// far beyond what a healthy one needs,
/// so only a hang reaches it.
const PATIENCE: Duration = Duration::from_secs(180);

/// The two variables that name the ref store of one command.
const VARIABLES: &[&str] = &["GIT_REF_STORAGE_FORMAT", "GIT_REFERENCE_BACKEND"];

/// What one fixture Git printed,
/// without the surrounding white space.
fn text(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> String {
    let output: Output = git(fixture, repo, arguments);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// One wrapped command with `environment` given to it,
/// run to its end against `service`.
fn wrapped(
    fixture: &Fixture,
    service: &FixtureService,
    repo: &Path,
    environment: &[(&str, &str)],
    arguments: &[&str],
) -> (Option<i32>, String) {
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env("XDG_RUNTIME_DIR", &service.runtime);
    for (name, value) in environment {
        command.env(name, value);
    }
    let output: Output =
        output_of_within_bound(&mut command, PATIENCE).expect("the wrapped command runs");
    return (
        output.status.code(),
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    );
}

/// A repository on `main` with a branch `side` that has its own commit,
/// an edit of `a.txt` standing unstaged,
/// and the service of its main worktree.
fn repository(
    fixture: &Fixture,
    name: &str,
) -> (PathBuf, FixtureService) {
    let repo: PathBuf = fixture.root.join(name);
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    for (branch, file_name) in [("main", "a.txt"), ("side", "b.txt"), ("main", "c.txt")] {
        if branch == "side" {
            git(
                fixture,
                repo.as_path(),
                &["switch", "--quiet", "--create", "side"],
            );
        }
        std::fs::write(repo.join(file_name), "one\n").expect("a file");
        git(fixture, repo.as_path(), &["add", "--", file_name]);
        let message: String = format!("--message={file_name}");
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", message.as_str()],
        );
        if branch == "side" {
            git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
        }
    }
    std::fs::write(repo.join("a.txt"), "two\n").expect("an edit");
    let service: FixtureService = start_fixture_service(fixture);
    service.serve(fixture, repo.join(".git").as_path());
    return (repo, service);
}

/// The value that names the repository's own folder as a path:
/// Git reads and writes where it always does,
/// so only the refusal can change what a command ends with.
fn own_folder_as_a_path(repo: &Path) -> String {
    return format!("files://{}", repo.join(".git").display());
}

/// What a refused command must leave as it was.
fn state(
    fixture: &Fixture,
    repo: &Path,
) -> [String; 3] {
    return [
        text(fixture, repo, &["for-each-ref"]),
        text(fixture, repo, &["reflog", "show", "main"]),
        text(fixture, repo, &["status", "--porcelain"]),
    ];
}

/// A commit is refused under either variable and under the configuration,
/// naming the setting and leaving every reference,
/// the reflog and the index as they were.
#[test]
fn a_commit_is_refused_where_the_ref_store_is_moved_to_a_path() {
    let fixture: Fixture = fixture("moved-ref-store-commit");
    let (repo, service) = repository(&fixture, "repo");
    let value: String = own_folder_as_a_path(repo.as_path());
    let before: [String; 3] = state(&fixture, repo.as_path());
    for &name in VARIABLES {
        let (status, said) = wrapped(
            &fixture,
            &service,
            repo.as_path(),
            &[(name, value.as_str())],
            &["commit", "--message=refused", "--", "a.txt"],
        );
        assert_eq!(status, Some(2), "{name}: {said}");
        for part in [
            name,
            value.as_str(),
            "was not run and changed nothing",
            "unset",
            "commit with the real Git",
        ] {
            assert!(said.contains(part), "{name}: {part}: {said}");
        }
        assert_eq!(state(&fixture, repo.as_path()), before, "{name}");
    }
    // The configuration's own spelling of the same store.
    git(
        &fixture,
        repo.as_path(),
        &["config", "core.repositoryformatversion", "1"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "extensions.refStorage", value.as_str()],
    );
    let (status, said) = wrapped(
        &fixture,
        &service,
        repo.as_path(),
        &[],
        &["commit", "--message=refused", "--", "a.txt"],
    );
    assert_eq!(status, Some(2), "{said}");
    assert!(said.contains("extensions.refStorage is"), "{said}");
    assert_eq!(state(&fixture, repo.as_path()), before);
    // A format without a path leaves the store where it is, and the commit lands.
    git(
        &fixture,
        repo.as_path(),
        &["config", "extensions.refStorage", "files"],
    );
    let (landed, said_then) = wrapped(
        &fixture,
        &service,
        repo.as_path(),
        &[("GIT_REFERENCE_BACKEND", "files")],
        &["commit", "--message=landed", "--", "a.txt"],
    );
    assert_eq!(landed, Some(0), "{said_then}");
    assert_eq!(
        text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]),
        "landed"
    );
    remove_settled(&fixture);
}

/// A merge the wrapper would make is refused,
/// and a fast-forward,
/// which is Git's own,
/// still runs.
#[test]
fn a_merge_the_wrapper_makes_is_refused_where_the_ref_store_is_moved_to_a_path() {
    let fixture: Fixture = fixture("moved-ref-store-merge");
    let (repo, service) = repository(&fixture, "repo");
    let value: String = own_folder_as_a_path(repo.as_path());
    git(&fixture, repo.as_path(), &["branch", "ahead"]);
    let before: [String; 3] = state(&fixture, repo.as_path());
    let (status, said) = wrapped(
        &fixture,
        &service,
        repo.as_path(),
        &[("GIT_REFERENCE_BACKEND", value.as_str())],
        &["merge", "--no-edit", "side"],
    );
    assert_eq!(status, Some(2), "{said}");
    for part in [
        "GIT_REFERENCE_BACKEND",
        "was not run and changed nothing",
        "merge with the real Git",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert_eq!(state(&fixture, repo.as_path()), before);
    assert!(!repo.join(".git/MERGE_HEAD").exists(), "no merge was begun");
    git(&fixture, repo.as_path(), &["stash", "push", "--quiet"]);
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "behind", "main~1"],
    );
    let (forwarded, said_then) = wrapped(
        &fixture,
        &service,
        repo.as_path(),
        &[("GIT_REFERENCE_BACKEND", value.as_str())],
        &["merge", "ahead"],
    );
    assert_eq!(forwarded, Some(0), "{said_then}");
    remove_settled(&fixture);
}

/// A pull that merges is refused before its fetch writes a reference.
#[test]
fn a_merging_pull_is_refused_before_its_fetch_where_the_ref_store_is_moved_to_a_path() {
    let fixture: Fixture = fixture("moved-ref-store-pull");
    let (repo, service) = repository(&fixture, "repo");
    git(&fixture, repo.as_path(), &["stash", "push", "--quiet"]);
    let origin: PathBuf = fixture.root.join("origin.git");
    let origin_text: &str = origin.to_str().expect("a fixture path is text");
    git(
        &fixture,
        repo.as_path(),
        &["clone", "--quiet", "--bare", ".", origin_text],
    );
    git(
        &fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin_text],
    );
    // `origin` holds `side`, which the pull would fetch into a remote-tracking branch that does not exist yet.
    let before: [String; 3] = state(&fixture, repo.as_path());
    let value: String = own_folder_as_a_path(repo.as_path());
    let (status, said) = wrapped(
        &fixture,
        &service,
        repo.as_path(),
        &[("GIT_REF_STORAGE_FORMAT", value.as_str())],
        &["pull", "--no-rebase", "--no-edit", "origin", "side"],
    );
    assert_eq!(status, Some(2), "{said}");
    for part in [
        "GIT_REF_STORAGE_FORMAT",
        "was not run and changed nothing",
        "pull with the real Git",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert_eq!(state(&fixture, repo.as_path()), before);
    assert!(
        !repo.join(".git/FETCH_HEAD").exists(),
        "nothing was fetched"
    );
    remove_settled(&fixture);
}

/// The reproduction of issue 7270:
/// the references stand in another folder,
/// named to the command and to the service,
/// and a commit leaves the branch of that folder where it was.
/// Why `GIT_REFERENCE_BACKEND`:
///  Git reads it from 2.54 on,
///  so this control moves the store for real on every release the suite runs,
///  where the newer name needs 2.98.
#[test]
fn a_commit_leaves_the_branch_of_a_store_moved_elsewhere() {
    let fixture: Fixture = fixture("moved-ref-store-elsewhere");
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "two\n").expect("an edit");
    let before: String = text(&fixture, repo.as_path(), &["rev-parse", "main"]);
    // The store is moved: `HEAD`, the references and the reflogs go to a folder of their own,
    //  and the usual places keep what makes the folder a repository.
    let git_dir: PathBuf = repo.join(".git");
    let store: PathBuf = git_dir.join("moved-refs");
    std::fs::create_dir(store.as_path()).expect("store");
    for part in ["refs", "HEAD", "logs"] {
        std::fs::rename(git_dir.join(part), store.join(part)).expect("move");
    }
    std::fs::create_dir(git_dir.join("refs")).expect("the empty usual folder");
    std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/.invalid\n").expect("the stub head");
    let value: String = format!("files://{}", store.display());
    fixture
        .service_environment
        .lock()
        .expect("the service environment")
        .push((
            OsString::from("GIT_REFERENCE_BACKEND"),
            OsString::from(value.as_str()),
        ));
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, git_dir.as_path());
    let (status, said) = wrapped(
        &fixture,
        &service,
        repo.as_path(),
        &[("GIT_REFERENCE_BACKEND", value.as_str())],
        &["commit", "--message=refused", "--", "a.txt"],
    );
    // The branch is read from the moved store's own file, which needs no Git holding the variable.
    let after: String = std::fs::read_to_string(store.join("refs/heads/main"))
        .expect("the branch in the store")
        .trim()
        .to_owned();
    assert_eq!(
        after, before,
        "the branch moved, and the command said: {said}"
    );
    assert_eq!(status, Some(2), "{said}");
    remove_settled(&fixture);
}
