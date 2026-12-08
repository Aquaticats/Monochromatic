//! A machine a control of the earlier release's units is made on,
//! and the parts of it it finishes with.
//!
//! What:
//!  A fixture with one repository whose single file is committed and then edited,
//!  a short runtime directory for its service's socket,
//!  the subject of the newest commit read back,
//!  and the removal of the two however the control ends.
//! Why:
//!  The control of the retirement of an earlier release's files commits through a service,
//!  and it reads the commit that service landed:
//!  so it needs a repository with something to commit,
//!  and a runtime directory short enough for a socket address.
//!  That state is this file's,
//!  and not a provisioning control's:
//!  the provisioning controls are gone with the unit writer,
//!  and a control that stays must not be built on their file.

use super::commit::{
    git_text,
    remove_settled,
};
use super::service_commit::runtime_for;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// How long a control of this file waits for anything it did not command itself to do,
/// in whole seconds.
/// `Duration` holds a length of time as seconds and nanoseconds;
/// its siblings are `Instant`,
/// a moment,
/// and `SystemTime`,
/// a moment of the wall clock.
/// Why:
///  a service a control starts answers on a thread of its own,
///  and a control that waited a fraction of a second would fail on a loaded machine.
/// Gotcha:
/// this is the control's own patience and never a promise of the code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATIENCE: number = 60_000; // milliseconds
/// ```
pub(super) const PATIENCE: Duration = Duration::from_secs(60);

/// A repository with one committed file,
/// edited,
/// and a short runtime directory.
///
/// What:
///  `prepared(name)` builds a fixture named `name`,
///  commits `a.txt` in it through real Git,
///  edits the file so there is something to commit,
///  and makes the short runtime directory
///  that runtime holds a socket in.
/// Why:
///  a commit through the wrapper needs a change to land,
///  and the socket path must fit one socket address,
///  which the fixture tree's own depth does not leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepared(name: string): [Fixture, string, string];
/// ```
pub(super) fn prepared(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    // The commit must not leave a maintenance child of Git's own running in the fixture after the control ends.
    git(
        &fixture,
        &repo,
        &["config", "maintenance.autoDetach", "false"],
    );
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    let runtime: PathBuf = runtime_for(name);
    std::fs::create_dir_all(&runtime).expect("runtime directory");
    return (fixture, repo, runtime);
}

/// The subject of the newest commit,
/// which is what says a commit was made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subject(fixture: Fixture, repo: string): string;
/// ```
pub(super) fn subject(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["log", "-1", "--format=%s"])
        .trim_end()
        .to_string();
}

/// Remove the short runtime directory and then the fixture,
/// once nothing of the work it started writes there any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(fixture: Fixture, runtime: string): void;
/// ```
pub(super) fn finish(
    fixture: &Fixture,
    runtime: &Path,
) {
    let _removed = std::fs::remove_dir_all(runtime);
    remove_settled(fixture);
}
