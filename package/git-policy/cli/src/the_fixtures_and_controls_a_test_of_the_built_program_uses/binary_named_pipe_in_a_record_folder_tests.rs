//! What:
//!  A named pipe standing where this program keeps a record:
//!  the wrapped command answers,
//!  names the file,
//!  and goes on or stops as that record's own unreadability decides.
//! Why:
//!  Opening a pipe for reading waits for a writer that may never come,
//!  so one pipe in a folder the start of every command reads held every wrapped command
//!  in that repository with no output and no end (issue 6415's shape at two places it left,
//!  `SPEC.md` "Every file this wrapper reads from its own record folders is opened as a plain file").
//!  The fixture's home and its Git directory both belong to this control,
//!  so the pipe stands where the real program looks and nothing on this machine is touched.
//!  Each control runs the built executable under a bound of its own,
//!  short enough that the pipe's wait is a failure of the control rather than a hang.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! mkfifoSync(join(repo, '.git/monochromatic-git-policy-cli-merges/x.json'), 0o600);
//! expect(runWrapped({ cwd: repo, args: ['status'] }, { bound: '20' }).code).toBe(2);
//! ```

use super::support::{
    bounded_for,
    wrapper_first_path,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::repository;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// How long a command of these controls may run,
/// in seconds.
/// Why:
///  A healthy command here answers in milliseconds,
///  and a command that waits on a pipe never answers at all,
///  so twenty seconds tells the two apart on a host other sessions load,
///  and a control that reached it fails with what it waited for instead of holding the run.
const WAIT_SECONDS: &str = "20";

/// What:
///  The fixture's `git`-named link to the built executable,
///  killed at `WAIT_SECONDS`,
///  in `directory`.
/// Why:
///  One body builds the command both controls run,
///  so no control reaches a bound of its own that the other does not share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = boundedFor(fixture, join(fixture.root, 'bin/git'), wrapperFirstPath(fixture), '20'); command.cwd = directory; command.args = args;
/// ```
fn a_bounded_wrapped_command(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> std::process::Command {
    let mut command: std::process::Command = bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(fixture).as_os_str(),
        WAIT_SECONDS,
    );
    command.current_dir(directory).args(arguments);
    return command;
}

/// What:
///  The words a command printed on its standard error.
/// Why:
///  A control reads the line the person meets,
///  and standard error is where this program writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = Buffer.from(observed.stderr).toString('utf8');
/// ```
fn stderr_of(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// What:
///  A fixture repository with this program's own record folder made inside its Git directory,
///  and a named pipe standing at the name a merge record would take.
/// Why:
///  The folder is the one the start of every command lists,
///  and a name it lists that no writer ever opens is the shape that held every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repository(fixture, 'repo'); mkdirSync(join(repo, '.git/monochromatic-git-policy-cli-merges')); mkfifoSync(join(..., 'x.json'), 0o600); return repo;
/// ```
fn a_repository_with_a_pipe_where_a_merge_record_goes(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let folder: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        folder.join("x.json").as_path(),
        0o600,
    )
    .expect("a named pipe where a record goes");
    return repo;
}

/// A `status` in a repository whose merge record folder holds a named pipe stops at once,
/// naming the record it cannot read,
/// saying which file a person removes,
/// instead of holding the command (issue 6415's shape).
/// Once that file is gone the same command runs,
/// which is what the line promises.
#[test]
fn a_command_stops_at_once_with_a_named_pipe_in_the_merge_record_folder() {
    let fixture: Fixture = fixture("named-pipe-in-the-merge-records");
    let repo: PathBuf = a_repository_with_a_pipe_where_a_merge_record_goes(&fixture);
    let mut command: std::process::Command =
        a_bounded_wrapped_command(&fixture, repo.as_path(), &["status"]);
    let observed: Observed = observe(&mut command, b"");
    let stderr: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(2),
        "the command stopped saying which record it cannot read: {observed:?}"
    );
    assert!(
        stderr.contains("x.json") && stderr.contains("not a plain file"),
        "the line names the record and what stands at its name: {stderr}"
    );
    // What: the way out the line gives, and the file it is about.
    // Why:  a person met this stop in every command of the repository, and a line that named only the file left them
    //       with nothing to do about it (`AGENTS.md`, rule `DGT`).
    assert!(
        stderr.contains("Nothing was changed")
            && stderr.contains("remove it,")
            && stderr.contains("run the command again"),
        "the line says nothing was changed, which file to remove, and that the command then runs: {stderr}"
    );
    // What: the pipe taken away by the control, which is the file the line names.
    // Why:  the promise the line makes is only true if the file it names is the one standing in the way.
    std::fs::remove_file(repo.join(".git/monochromatic-git-policy-cli-merges/x.json"))
        .expect("the pipe the line names");
    let mut again: std::process::Command =
        a_bounded_wrapped_command(&fixture, repo.as_path(), &["status"]);
    let after: Observed = observe(&mut again, b"");
    assert_eq!(
        after.code,
        Some(0),
        "the command runs once the file the line names is gone: {after:?}"
    );
    remove(&fixture);
}

/// What:
///  The fixture's given folder and the folder the kernel resolves it to,
///  as the two texts a sentence of this program may spell them with.
/// Why:
///  The product quotes the path it could not read inside its line,
///  and that path is a path of this control's fixture,
///  so a check of the words the product chose has to read the line without them.
///  Both spellings are taken out because a temporary folder may be reached through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const without = withoutTheFixtureFolder(fixture, line);
/// ```
fn without_the_fixture_folder(
    fixture: &Fixture,
    line: &str,
) -> String {
    // The folder as the fixture names it, which is what a path built from `fixture.root` spells.
    let given: String = fixture.root.display().to_string();
    // The folder as the kernel names it, which is what a program that canonicalises the path spells.
    let resolved: String = std::fs::canonicalize(fixture.root.as_path())
        .map(|folder: PathBuf| return folder.display().to_string())
        .unwrap_or_else(|_error| return given.clone());
    return line
        .replace(resolved.as_str(), "<the fixture's own folder>")
        .replace(given.as_str(), "<the fixture's own folder>");
}

/// A `status` whose home holds a named pipe at the repository link identity answers at once,
/// saying it cannot use the identity,
/// instead of holding the command.
#[test]
fn a_command_answers_at_once_with_a_named_pipe_at_the_repository_link_identity() {
    let fixture: Fixture = fixture("named-pipe-at-the-link-identity");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let identity: PathBuf = fixture
        .root
        .join("home/.config/monochromatic-dev/repository-link.json");
    std::fs::create_dir_all(identity.parent().expect("parent")).expect("config folder");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        identity.as_path(),
        0o600,
    )
    .expect("a named pipe where the identity file goes");
    let mut command: std::process::Command =
        a_bounded_wrapped_command(&fixture, repo.as_path(), &["status"]);
    let observed: Observed = observe(&mut command, b"");
    let stderr: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(0),
        "the command went on without the identity: {observed:?}"
    );
    assert!(
        stderr.contains("the repository link identity cannot be used")
            && stderr.contains("not a plain file"),
        "the line says the identity cannot be used and what stands at its name: {stderr}"
    );
    // What: the sentence names the repository link and no drive of any one machine.
    // Why:  the identity could not be read here, so this command learned nothing about any drive, and a reader of this
    //       package need not have the drive the cut-over that wrote the file named.
    // What: the words of that line with this fixture's own folder taken out of them.
    // Why:  the product quotes the identity's path, and this fixture's folder carries this control's process number:
    //       a number whose digits happen to spell the drive a reader cannot know is the folder's and no drive's,
    //       so the check below reads only the words the product chose (a red of 2026-12-08, whose fixture folder held
    //       440860 and 186028, both of which spell 860).
    let words: String = without_the_fixture_folder(&fixture, stderr.as_str());
    assert!(
        stderr.contains("so the repository link is not checked for this command")
            && !words.contains("860"),
        "the line names the repository link and no drive a reader cannot know: {stderr}; \
         its words outside the fixture's own folder were: {words}"
    );
    remove(&fixture);
}
