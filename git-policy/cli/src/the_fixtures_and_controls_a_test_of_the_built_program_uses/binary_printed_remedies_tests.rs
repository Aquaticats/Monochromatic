//! What:
//!  Every command the wrapper prints as a remedy runs as printed:
//! through the built executable,
//! in a disposable repository put into the state that prints it,
//! and with the words a shell reads back.
//! Why:
//!  A message that names a command the wrapper's own policy then refuses leaves the person with no way forward,
//! and that happened:
//! the interrupted add's `git -C <path> reset --hard`,
//! `git stash branch`,
//! and `git clean -fd` were all printed as ways forward and all refused.
//! The controls read the command out of the printed text rather than restating it,
//! so a message that changes keeps being checked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const printed = backtickedCommands(stderr).find((one) => one.includes(' reset '));
//! // expect(runAsPrinted(printed).stderr).not.toContain('"policyId"');
//! ```

use super::support::{
    dead_copy_owner,
    wrapped,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe_raw,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::WORKTREE_ENFORCEMENT_ESCAPE_HATCH;
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The text between backticks in a message,
/// in the order the message prints it.
fn backticked_commands(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut rest: &str = text;
    while let Some(opening) = rest.find('`') {
        let after: &str = &rest[opening + 1..];
        let Some(closing) = after.find('`') else {
            break;
        };
        found.push(String::from(&after[..closing]));
        rest = &after[closing + 1..];
    }
    return found;
}

/// What:
///  The words of one printed command,
///  read as a POSIX shell reads them.
/// Why:
///  The wrapper quotes a path that needs it with single quotes and leaves a plain one bare,
/// so a reader that only splits on spaces would run a different command than the person pastes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellWords(command: string): string[]; // 'a b' => ['a b']
/// ```
fn shell_words(command: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut current: String = String::new();
    let mut quoted: bool = false;
    let mut started: bool = false;
    for character in command.chars() {
        match character {
            '\'' => {
                quoted = !quoted;
                started = true;
            }
            ' ' | '\t' if !quoted => {
                if started {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            other => {
                current.push(other);
                started = true;
            }
        }
    }
    if started {
        words.push(current);
    }
    return words;
}

/// What:
///  Run one printed command,
///  as printed,
///  through the wrapper from `directory`.
/// Why:
///  The printed line starts with the `git` a person types,
///  and a shell resolves that word to the wrapper on the fixture's `PATH`,
///  so the program word is the wrapper itself and the rest are its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAsPrinted(fixture: Fixture, directory: string, printed: string): Observed;
/// ```
fn run_as_printed(
    fixture: &Fixture,
    directory: &Path,
    printed: &str,
) -> Observed {
    let words: Vec<String> = shell_words(printed);
    let arguments: &[String] = match words.first().map(String::as_str) {
        Some("git") => &words[1..],
        _ => words.as_slice(),
    };
    return observe_raw(wrapped(fixture).current_dir(directory).args(arguments), b"");
}

/// Whether the wrapper's own policy refused the run.
fn refused_by_policy(observed: &Observed) -> bool {
    return stderr_of(observed).contains("\"policyId\"");
}

/// A repository with `tracked.txt` committed and the branch `topic`.
fn repository_with_a_tracked_file(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(fixture, repo.as_path(), &["branch", "topic"]);
    return repo;
}

/// What:
///  A repository,
///  a worktree registered there whose checkout never ran
///  (the shape a kill between Git's registration and its checkout leaves),
///  and a second linked worktree to run commands from.
/// Why:
///   Only a command in a linked worktree or a bare repository runs the recovery that reports the worktree,
///  which is where the person reads the line;
///  the main worktree bypasses it by design.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, destination, watcher } = worktreeWhoseCheckoutNeverRan(fixture);
/// ```
fn worktree_whose_checkout_never_ran(fixture: &Fixture) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = repository_with_a_tracked_file(fixture, "repo");
    let destination: PathBuf = fixture.root.join("half-added");
    let shown: &str = destination.to_str().expect("the fixture path is text");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            shown,
            "topic",
        ],
    );
    let watcher: PathBuf = fixture.root.join("watcher");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            watcher.to_str().expect("text"),
        ],
    );
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    // The record the wrapper's own add writes before real Git runs; its owner is a process that is gone, which is what
    // an add killed between the registration and the checkout leaves.
    let _claim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &dead_copy_owner())
            .expect("the destination record of an add");
    return (repo, destination, watcher);
}

/// The command that finishes an interrupted add's checkout runs as printed,
/// and leaves the worktree whole.
#[test]
fn the_interrupted_adds_finish_command_runs_as_printed() {
    let fixture: Fixture = fixture("printed-interrupted-add");
    let (repo, destination, watcher): (PathBuf, PathBuf, PathBuf) =
        worktree_whose_checkout_never_ran(&fixture);
    // Every later command in a linked worktree reports the worktree the interrupted add left.
    let noticed: Observed = run_wrapped(
        &fixture,
        watcher.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    let text: String = stderr_of(&noticed);
    assert!(
        text.contains("an interrupted `git worktree add` left"),
        "{text}"
    );
    let printed: Vec<String> = backticked_commands(text.as_str());
    let finish: &String = printed
        .iter()
        .find(|one| return one.contains(" reset "))
        .unwrap_or_else(|| {
            panic!("the report names the command that finishes the checkout: {text}")
        });
    let ran: Observed = run_as_printed(&fixture, repo.as_path(), finish.as_str());
    assert!(
        !refused_by_policy(&ran),
        "the command the report prints was refused: {finish}\n{}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{finish}: {}", stderr_of(&ran));
    // What the command promises: the checkout is there, so nothing differs from `HEAD` any more.
    assert_eq!(porcelain(&fixture, destination.as_path()), "");
    remove(&fixture);
}

/// The `git stash drop` report's branch command runs as printed where the report says it does,
/// and the report says where that is.
#[test]
fn the_stash_drops_branch_command_runs_as_printed() {
    let fixture: Fixture = fixture("printed-stash-branch");
    let repo: PathBuf = repository_with_a_tracked_file(&fixture, "repo");
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("text"),
            "topic",
        ],
    );
    std::fs::write(linked.join("tracked.txt"), b"two\n").expect("edit");
    git(
        &fixture,
        linked.as_path(),
        &["stash", "push", "--message=parked"],
    );
    // The report of a stash drop in the main worktree, where every stash form is refused.
    let dropped: Observed = run_wrapped(&fixture, repo.as_path(), &["stash", "drop"]);
    let text: String = stderr_of(&dropped);
    assert!(text.contains("git stash branch <branch>"), "{text}");
    assert!(
        !text.contains("git stash branch <branch> (allowed)"),
        "the report must not call a refused command allowed: {text}"
    );
    // The report's own words say a clean linked worktree runs it, so the command runs there.
    let ran: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["stash", "branch", "from-stash"],
    );
    assert!(
        !refused_by_policy(&ran),
        "git stash branch was refused in a clean linked worktree: {}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
    remove(&fixture);
}

/// The `git clean -x` report's way to delete only untracked files runs as printed,
/// and keeps the ignored files.
#[test]
fn the_clean_ignored_reports_delete_runs_as_printed() {
    let fixture: Fixture = fixture("printed-clean-ignored");
    let repo: PathBuf = repository_with_a_tracked_file(&fixture, "repo");
    std::fs::write(repo.join(".gitignore"), b"ignored.txt\n").expect("ignore");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignore"],
    );
    std::fs::write(repo.join("ignored.txt"), b"kept\n").expect("ignored file");
    std::fs::write(repo.join("untracked.txt"), b"new\n").expect("untracked file");
    let refused: Observed = run_wrapped(&fixture, repo.as_path(), &["clean", "-f", "-x"]);
    let text: String = stderr_of(&refused);
    assert!(text.contains("git clean"), "{text}");
    assert!(
        !text.contains("(allowed while no untracked file is precious)"),
        "the report must not call a refused clean allowed: {text}"
    );
    let printed: Vec<String> = backticked_commands(text.as_str());
    let delete: &String = printed
        .iter()
        .find(|one| {
            return one.contains(" clean ") && one.contains(WORKTREE_ENFORCEMENT_ESCAPE_HATCH);
        })
        .unwrap_or_else(|| {
            panic!("the report names a clean that deletes untracked files only: {text}")
        });
    let ran: Observed = run_as_printed(&fixture, repo.as_path(), delete.as_str());
    assert!(
        !refused_by_policy(&ran),
        "the command the report prints was refused: {delete}\n{}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{delete}: {}", stderr_of(&ran));
    // The untracked file went and the ignored one stayed, which is what the report promises.
    assert!(
        !repo.join("untracked.txt").exists(),
        "the untracked file was deleted"
    );
    assert!(
        repo.join("ignored.txt").exists(),
        "the ignored file was kept"
    );
    remove(&fixture);
}

/// What:
///  The first line of a direct Git run in a fixture,
///  which names a commit or a path and never holds a newline.
/// Why:
///   A pull's recovery names the commit it compares against,
///  and the fixture has to ask Git for it the way a person would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = gitLine(fixture, dir, ['rev-parse', 'HEAD']);
/// ```
fn git_line(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output = git(fixture, directory, arguments);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// What:
///  A repository whose `main` holds one commit,
/// its clone,
/// and a remote commit that adds `new.txt` at `name` (making the folders above it),
/// with `name` in the clone untracked.
/// Why:
///   That is the state the review reproduced:
///  the pull's fetch moves the checked-out branch,
///  and the move cannot overwrite the untracked file.
///  A name below a folder is the state where the folder itself stands in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { clone, remote, from } = aCloneWhoseRemoteAddsAnUntrackedPath(fixture, 'new.txt', PRECIOUS);
/// ```
fn a_clone_whose_remote_adds_an_untracked_path(
    fixture: &Fixture,
    name: &str,
    precious: &str,
) -> (PathBuf, PathBuf, String) {
    let remote: PathBuf = repository(fixture, OsStr::new("remote"));
    std::fs::write(remote.join("base.txt"), b"base\n").expect("a file on the remote");
    git(fixture, remote.as_path(), &["add", "--", "base.txt"]);
    git(
        fixture,
        remote.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let clone: PathBuf = fixture.root.join("main");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "clone",
            "--quiet",
            remote.to_str().expect("a text path"),
            clone.to_str().expect("a text path"),
        ],
    );
    // The fetch writes the checked-out branch itself, which is what makes the pull move the worktree here.
    git(
        fixture,
        clone.as_path(),
        &[
            "config",
            "remote.origin.fetch",
            "+refs/heads/main:refs/heads/main",
        ],
    );
    git(
        fixture,
        clone.as_path(),
        &["config", "pull.rebase", "false"],
    );
    let from: String = git_line(fixture, clone.as_path(), &["rev-parse", "HEAD"]);
    let written: PathBuf = remote.join(name);
    std::fs::create_dir_all(written.parent().expect("the folders above the added path"))
        .expect("the folders the remote's commit writes below");
    std::fs::write(&written, b"remote content\n").expect("the file the remote adds");
    git(fixture, remote.as_path(), &["add", "--", name]);
    git(
        fixture,
        remote.as_path(),
        &["commit", "--quiet", "--message=adds-the-file"],
    );
    let untracked: PathBuf = clone.join(name);
    std::fs::create_dir_all(
        untracked
            .parent()
            .expect("the folders above the added path"),
    )
    .expect("the folders the untracked file stands below");
    std::fs::write(&untracked, precious.as_bytes())
        .expect("the untracked file only this worktree holds");
    return (clone, remote, from);
}

/// What:
///  The one printed word that is a copy of the untracked file the pull kept.
/// Why:
///   The control reads where the words say the copy is instead of restating a path,
///  so a message that changes keeps being checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = backticked(text).find((one) => one.endsWith(` ${name}`) && one.includes('pull-kept') && one.includes('/'));
/// ```
fn a_copy_the_words_name(
    text: &str,
    name: &str,
) -> Option<String> {
    for printed in backticked_commands(text) {
        if printed.contains("pull-kept")
            && (printed.ends_with(format!("/{name}").as_str()) || printed == name)
        {
            return Some(printed);
        }
    }
    return None;
}

/// The pull's recovery,
/// run as printed,
/// leaves the untracked file it would have overwritten in the copy the words name.
#[test]
fn the_pulls_recovery_runs_as_printed_and_keeps_the_untracked_file() {
    const PRECIOUS: &str = "the only copy of this line\n";
    let fixture: Fixture = fixture("printed-pull-untracked");
    let (clone, remote, from): (PathBuf, PathBuf, String) =
        a_clone_whose_remote_adds_an_untracked_path(&fixture, "new.txt", PRECIOUS);

    let pulled: Observed = run_wrapped(
        &fixture,
        clone.as_path(),
        &["pull", "--no-rebase", "origin"],
    );
    let text: String = stderr_of(&pulled);
    assert_eq!(
        pulled.code,
        Some(128),
        "the pull stops where Git's own does: {text}"
    );
    assert!(
        text.contains("fatal: Cannot fast-forward your working tree."),
        "{text}"
    );
    assert!(
        text.contains(from.as_str()),
        "Git's own words name the commit the diff compares against: {text}"
    );
    let copy: String = a_copy_the_words_name(text.as_str(), "new.txt")
        .unwrap_or_else(|| panic!("the words name the copy the wrapper made: {text}"));
    assert_eq!(
        std::fs::read(Path::new(copy.as_str())).expect("the copy is there"),
        PRECIOUS.as_bytes(),
        "the copy holds the untracked bytes"
    );
    assert_eq!(
        std::fs::read(clone.join("new.txt")).expect("the untracked file is still there"),
        PRECIOUS.as_bytes(),
        "the pull changed nothing"
    );

    let printed: Vec<String> = backticked_commands(text.as_str());
    let finish: &String = printed
        .iter()
        .find(|one| {
            return one.contains(" reset ") && one.contains(WORKTREE_ENFORCEMENT_ESCAPE_HATCH);
        })
        .unwrap_or_else(|| panic!("the words name the reset the guard refused: {text}"));
    let ran: Observed = run_as_printed(&fixture, clone.as_path(), finish.as_str());
    assert!(
        !refused_by_policy(&ran),
        "the command the words print was refused: {finish}\n{}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{finish}: {}", stderr_of(&ran));
    // What the words promise: the reset takes the remote's file and the copy still holds the person's bytes.
    assert_eq!(
        std::fs::read(clone.join("new.txt")).expect("the remote's file is checked out"),
        b"remote content\n"
    );
    assert_eq!(
        std::fs::read(Path::new(copy.as_str())).expect("the copy survives the reset"),
        PRECIOUS.as_bytes(),
        "the printed reset left the copy alone"
    );
    assert!(remote.join("new.txt").exists());
    remove(&fixture);
}

/// What:
///  Run the pull's recovery through the wrapper,
///  as the words print it,
///  from the worktree that holds what the move could not overwrite.
/// Why:
///  The proof that nothing was lost is the printed command running and the copy still holding the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = runAsPrinted(fixture, clone, backticked(text).find((one) => one.includes(' reset ') && one.includes(WORKTREE_ENFORCEMENT_ESCAPE_HATCH)));
/// ```
fn the_pulls_recovery(
    fixture: &Fixture,
    clone: &Path,
    text: &str,
) -> Observed {
    let printed: Vec<String> = backticked_commands(text);
    let finish: &String = printed
        .iter()
        .find(|one| {
            return one.contains(" reset ") && one.contains(WORKTREE_ENFORCEMENT_ESCAPE_HATCH);
        })
        .unwrap_or_else(|| panic!("the words name the reset the guard refused: {text}"));
    let ran: Observed = run_as_printed(fixture, clone, finish.as_str());
    assert!(
        !refused_by_policy(&ran),
        "the command the words print was refused: {finish}\n{}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{finish}: {}", stderr_of(&ran));
    return ran;
}

/// A pull typed with `-C <the clone>` from the clone's parent keeps the untracked file the move would overwrite:
///  the listing runs in the directory the person typed it in,
///  so Git reads that relative change once.
#[test]
fn the_pulls_recovery_keeps_the_file_behind_a_relative_directory_change() {
    const PRECIOUS: &str = "the only copy behind a relative -C\n";
    let fixture: Fixture = fixture("printed-pull-relative-c");
    let (clone, remote, from): (PathBuf, PathBuf, String) =
        a_clone_whose_remote_adds_an_untracked_path(&fixture, "new.txt", PRECIOUS);

    let pulled: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &["-C", "main", "pull", "--no-rebase", "origin"],
    );
    let text: String = stderr_of(&pulled);
    assert_eq!(
        pulled.code,
        Some(128),
        "the pull stops where Git's own does: {text}"
    );
    assert!(
        text.contains("fatal: Cannot fast-forward your working tree."),
        "{text}"
    );
    assert!(
        text.contains(from.as_str()),
        "Git's own words name the commit the diff compares against: {text}"
    );
    assert!(
        !text.contains("could not be listed"),
        "the listing runs whatever directory the caller's options name: {text}"
    );
    let copy: String = a_copy_the_words_name(text.as_str(), "new.txt")
        .unwrap_or_else(|| panic!("the words name the copy the wrapper made: {text}"));
    assert_eq!(
        std::fs::read(Path::new(copy.as_str())).expect("the copy is there"),
        PRECIOUS.as_bytes()
    );
    assert_eq!(
        std::fs::read(clone.join("new.txt")).expect("the untracked file is still there"),
        PRECIOUS.as_bytes()
    );

    let _ran: Observed = the_pulls_recovery(&fixture, clone.as_path(), text.as_str());
    assert_eq!(
        std::fs::read(clone.join("new.txt")).expect("the remote's file is checked out"),
        b"remote content\n"
    );
    assert_eq!(
        std::fs::read(Path::new(copy.as_str())).expect("the copy survives the reset"),
        PRECIOUS.as_bytes(),
        "the printed reset left the copy alone"
    );
    assert!(remote.join("new.txt").exists());
    remove(&fixture);
}

/// A file Git does not track standing where an added path needs a folder is what the pull's reset removes,
/// so it is copied and the words name its copy rather than the path below it.
#[test]
fn the_pulls_recovery_keeps_a_file_standing_where_an_added_path_needs_a_folder() {
    const PRECIOUS: &str = "the only copy of the parent-path blocker\n";
    let fixture: Fixture = fixture("printed-pull-parent-file");
    let (clone, _remote, _from): (PathBuf, PathBuf, String) =
        a_clone_whose_remote_adds_an_untracked_path(&fixture, "dir/new.txt", PRECIOUS);
    // The move needs a folder at `dir`, and a plain file stands there.
    std::fs::remove_dir_all(clone.join("dir")).expect("the folder the untracked file stood below");
    std::fs::write(clone.join("dir"), PRECIOUS.as_bytes()).expect("the file standing on the way");

    let pulled: Observed = run_wrapped(
        &fixture,
        clone.as_path(),
        &["pull", "--no-rebase", "origin"],
    );
    let text: String = stderr_of(&pulled);
    assert_eq!(
        pulled.code,
        Some(128),
        "the pull stops where Git's own does: {text}"
    );
    assert!(
        text.contains("fatal: Cannot fast-forward your working tree."),
        "{text}"
    );
    assert_eq!(
        std::fs::read(clone.join("dir")).expect("the file is still there"),
        PRECIOUS.as_bytes()
    );
    let copy: String = a_copy_the_words_name(text.as_str(), "dir")
        .unwrap_or_else(|| panic!("the words name the copy of the file that stands there: {text}"));
    assert_eq!(
        std::fs::read(Path::new(copy.as_str())).expect("the copy is there"),
        PRECIOUS.as_bytes()
    );

    let _ran: Observed = the_pulls_recovery(&fixture, clone.as_path(), text.as_str());
    assert!(
        clone.join("dir").join("new.txt").exists(),
        "the reset wrote the remote's file below `dir`"
    );
    assert_eq!(
        std::fs::read(Path::new(copy.as_str())).expect("the copy survives the reset"),
        PRECIOUS.as_bytes(),
        "the printed reset left the copy alone"
    );
    remove(&fixture);
}

/// A symbolic link standing where an added path needs a folder is kept as a link with its own target,
/// which is the only record of that target when it leads nowhere.
#[test]
fn the_pulls_recovery_keeps_a_link_standing_where_an_added_path_needs_a_folder() {
    let fixture: Fixture = fixture("printed-pull-parent-link");
    let target: &str = "the-only-record-of-the-link-target";
    let (clone, _remote, _from): (PathBuf, PathBuf, String) =
        a_clone_whose_remote_adds_an_untracked_path(
            &fixture,
            "dir/new.txt",
            "an unused first copy\n",
        );
    std::fs::remove_dir_all(clone.join("dir")).expect("the folder the untracked file stood below");
    std::os::unix::fs::symlink(target, clone.join("dir")).expect("the link standing on the way");

    let pulled: Observed = run_wrapped(
        &fixture,
        clone.as_path(),
        &["pull", "--no-rebase", "origin"],
    );
    let text: String = stderr_of(&pulled);
    assert_eq!(
        pulled.code,
        Some(128),
        "the pull stops where Git's own does: {text}"
    );
    assert!(
        text.contains("fatal: Cannot fast-forward your working tree."),
        "{text}"
    );
    assert_eq!(
        std::fs::read_link(clone.join("dir")).expect("the link is still there"),
        PathBuf::from(target)
    );
    let copy: String = a_copy_the_words_name(text.as_str(), "dir")
        .unwrap_or_else(|| panic!("the words name the copy of the link that stands there: {text}"));
    assert_eq!(
        std::fs::read_link(Path::new(copy.as_str())).expect("the copy is a link"),
        PathBuf::from(target),
        "the copy keeps the link's own target text"
    );

    let _ran: Observed = the_pulls_recovery(&fixture, clone.as_path(), text.as_str());
    assert!(
        clone.join("dir").join("new.txt").exists(),
        "the reset wrote the remote's file below `dir`"
    );
    assert_eq!(
        std::fs::read_link(Path::new(copy.as_str())).expect("the copy survives the reset"),
        PathBuf::from(target),
        "the printed reset left the copy alone"
    );
    remove(&fixture);
}

/// A superproject whose commit holds a submodule,
///  and a linked worktree registered without a checkout,
///  which is the shape an interrupted `git worktree add` leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, destination, watcher } = aSuperprojectWhoseCheckoutNeverRan(fixture);
/// ```
fn a_superproject_whose_checkout_never_ran(fixture: &Fixture) -> (PathBuf, PathBuf, PathBuf) {
    let submodule: PathBuf = repository(fixture, OsStr::new("sub"));
    std::fs::write(submodule.join("tracked.txt"), b"submodule content\n")
        .expect("a file of the submodule");
    git(fixture, submodule.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        submodule.as_path(),
        &["commit", "--quiet", "--message=sub"],
    );
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    git(
        fixture,
        repo.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            submodule.to_str().expect("a text path"),
            "modules/sub",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=with-submodule"],
    );
    git(fixture, repo.as_path(), &["branch", "topic"]);
    let destination: PathBuf = fixture.root.join("half-added");
    let shown: &str = destination.to_str().expect("the fixture path is text");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            shown,
            "topic",
        ],
    );
    let watcher: PathBuf = fixture.root.join("watcher");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            watcher.to_str().expect("text"),
        ],
    );
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let _claim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &dead_copy_owner())
            .expect("the destination record of an add");
    // A setting of the person's that makes Git's own reset recurse into every submodule it meets.
    git(
        fixture,
        repo.as_path(),
        &["config", "submodule.recurse", "true"],
    );
    return (repo, destination, watcher);
}

/// What:
///  Every force spelling of `git branch` that would move an existing branch to a stranded commit is refused,
///  a plain creation of that existing name is refused by Git,
///  and the existing branch keeps its old tip.
/// Why:
///  `-f` moves a branch whose old tip may be no ancestor of the new commit and would lose its only name;
///  the branch-worktree allowance must cover only plain creation of a new name at a stranded commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oldTip = gitLine(fixture, repo, ['rev-parse', 'HEAD']);
/// for (const spelling of [['-f'], ['--force'], ['--forc'], ['--no-force'], ['-fv'], ['-f', '--no-force']]) {
///   const refused = runWrapped(fixture, repo, [...spelling, 'feature', stranded]);
///   expect(refused.code).toBe(1);
///   expect(stderrOf(refused)).toContain('"policyId":"branch-worktree-only"');
///   expect(gitLine(fixture, repo, ['rev-parse', 'refs/heads/feature'])).toBe(oldTip);
/// }
/// ```
#[test]
fn the_forced_branch_command_is_refused_and_the_old_tip_keeps_its_name() {
    let fixture: Fixture = fixture("forced-branch-keeps-old-tip");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--detach", "main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=old tip"],
    );
    let old_tip: String = git_line(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    git(&fixture, repo.as_path(), &["branch", "feature"]);
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=main moves"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--detach", "main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=stranded"],
    );
    let stranded: String = git_line(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(old_tip, stranded, "the fixture holds two different commits");
    let feature_ref: &str = "refs/heads/feature";
    for spelling in [
        vec!["-f"],
        vec!["--force"],
        vec!["--forc"],
        vec!["--no-force"],
        vec!["--no-forc"],
        vec!["-fv"],
        vec!["-vf"],
        vec!["-qf"],
        vec!["-fq"],
        vec!["-fi"],
        vec!["-if"],
        vec!["-ff"],
        vec!["-f", "--no-force"],
        vec!["--force", "--no-force"],
        vec!["--no-force", "-f"],
    ] {
        let mut arguments: Vec<&str> = vec!["branch"];
        arguments.extend(spelling.iter().copied());
        arguments.push("feature");
        arguments.push(stranded.as_str());
        let refused: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        let text: String = stderr_of(&refused);
        assert_eq!(refused.code, Some(1), "{spelling:?}: {text}");
        assert!(
            text.contains("\"policyId\":\"branch-worktree-only\""),
            "{spelling:?}: {text}"
        );
        assert_eq!(
            git_line(&fixture, repo.as_path(), &["rev-parse", feature_ref]),
            old_tip,
            "{spelling:?} moved feature"
        );
    }
    let plain_existing: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["branch", "feature", stranded.as_str()],
    );
    let plain_text: String = stderr_of(&plain_existing);
    assert_eq!(plain_existing.code, Some(128), "{plain_text}");
    assert!(
        plain_text.contains("already exists"),
        "Git refuses an existing name: {plain_text}"
    );
    assert_eq!(
        git_line(&fixture, repo.as_path(), &["rev-parse", feature_ref]),
        old_tip,
        "plain creation left feature where it was"
    );
    git(&fixture, repo.as_path(), &["gc", "--prune=now"]);
    assert_eq!(
        git_line(
            &fixture,
            repo.as_path(),
            &["cat-file", "-t", old_tip.as_str()]
        ),
        "commit",
        "the old tip is still a commit"
    );
    remove(&fixture);
}

/// The interrupted add's finish command runs as printed with `submodule.recurse` set,
/// which is what the ladder's own checkout already does.
#[test]
fn the_interrupted_adds_finish_command_runs_with_submodule_recursion_enabled() {
    let fixture: Fixture = fixture("printed-interrupted-add-submodules");
    let (repo, destination, watcher): (PathBuf, PathBuf, PathBuf) =
        a_superproject_whose_checkout_never_ran(&fixture);
    let noticed: Observed = run_wrapped(
        &fixture,
        watcher.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    let text: String = stderr_of(&noticed);
    assert!(
        text.contains("an interrupted `git worktree add` left"),
        "{text}"
    );
    let printed: Vec<String> = backticked_commands(text.as_str());
    let finish: &String = printed
        .iter()
        .find(|one| return one.contains(" reset "))
        .unwrap_or_else(|| {
            panic!("the report names the command that finishes the checkout: {text}")
        });
    let ran: Observed = run_as_printed(&fixture, repo.as_path(), finish.as_str());
    assert!(
        !refused_by_policy(&ran),
        "the command the report prints was refused: {finish}\n{}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{finish}: {}", stderr_of(&ran));
    assert_eq!(
        porcelain(&fixture, destination.as_path()),
        "",
        "the checkout the command finishes leaves nothing behind"
    );
    remove(&fixture);
}

/// What:
///  A refused removal of a worktree whose detached `HEAD` holds the only name of a commit prints a
///  `git branch` command,
///  and that command runs as printed,
///  after the person chooses the name it leaves to them,
///  then the removal succeeds and a collection keeps the commit.
/// Why:
///  The sentence used to name a branch creation the wrapper's own branch-worktree rule refused,
///  so a person following the refusal could not keep the commit at all;
///  this control reads the command out of a real refusal rather than restating it,
///  so a later wording change keeps being checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = runWrapped(fixture, repo, ['worktree', 'remove', '../topic']);
/// const printed = backtickedCommands(refused.stderr).find((one) => one.includes(' branch '));
/// runAsPrinted(fixture, worktree, printed.replace('<a name you choose>', 'rescue-the-commit'));
/// expect(runWrapped(fixture, repo, ['worktree', 'remove', '../topic']).code).toBe(0);
/// ```
#[test]
fn the_worktree_removals_branch_command_runs_as_printed_then_the_removal_goes() {
    let fixture: Fixture = fixture("printed-worktree-removal-branch");
    let repo: PathBuf = repository_with_a_tracked_file(&fixture, "repo");
    let worktree: PathBuf = fixture.root.join("topic");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    std::fs::write(worktree.join("tracked.txt"), b"its own commit\n")
        .expect("an edit to a tracked file");
    git(&fixture, worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &fixture,
        worktree.as_path(),
        &["commit", "--quiet", "--message=its own commit"],
    );
    let commit: String = git_line(&fixture, worktree.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "the removal is refused: {text}");
    assert!(
        text.contains(&commit[..12]),
        "the refusal names the commit: {text}"
    );
    let printed: Vec<String> = backticked_commands(text.as_str());
    let branch_command: &String = printed
        .iter()
        .find(|one| return one.contains(" branch "))
        .unwrap_or_else(|| panic!("the refusal names a branch command: {text}"));
    assert!(
        branch_command.contains("<a name you choose>"),
        "the command leaves the name to the person: {branch_command}"
    );
    const CHOSEN: &str = "rescue-the-commit";
    let chosen_command: String = branch_command.replace("<a name you choose>", CHOSEN);
    let kept: Observed = run_as_printed(&fixture, worktree.as_path(), chosen_command.as_str());
    assert!(
        !refused_by_policy(&kept),
        "the command the refusal names was refused: {chosen_command}\n{}",
        stderr_of(&kept)
    );
    assert_eq!(kept.code, Some(0), "{chosen_command}: {}", stderr_of(&kept));
    let branch_ref: String = format!("refs/heads/{CHOSEN}");
    assert_eq!(
        git_line(
            &fixture,
            repo.as_path(),
            &["rev-parse", branch_ref.as_str()]
        ),
        commit,
        "the branch names the commit the refusal named"
    );
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    assert!(
        !refused_by_policy(&removed),
        "the removal after the printed command was refused: {}",
        stderr_of(&removed)
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_of(&removed));
    assert!(!worktree.exists(), "the worktree is gone after the removal");
    git(&fixture, repo.as_path(), &["gc", "--prune=now"]);
    assert_eq!(
        git_line(
            &fixture,
            repo.as_path(),
            &["cat-file", "-t", commit.as_str()]
        ),
        "commit",
        "the commit is reachable after the removal and a collection"
    );
    remove(&fixture);
}
