//! What:
//!  What a failure hands a person to act on:
//!  the commands it tells them to run,
//!  the sentence it ends with when nothing in the repository changed,
//!  the terms that must never reach them,
//!  and the way a repository path is written in its text.
//! Why:
//!  Every rendering of a failure is built from these,
//!  so the command a person copies is written once,
//!  one wording of "nothing changed" is shared by all of them,
//!  and a test holds every term of the deny list against every rendering
//!  (`service_messages_tests.rs`).
//!  They live beside the rendering rather than inside it,
//!  because that file is at the line bound the repository linter enforces (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing/serviceMessagesWhatAFailureGivesAPerson.ts
//! export const LOG_COMMAND = "journalctl --identifier=monochromatic-git-policy-cli-service";
//! export const nothingChanged = "Nothing in the repository changed.";
//! export const denylist: string[] = ["protocol", "journal", "request id"];
//! export const pathText = (path: string): string => path;
//! ```

/// Borrowed path of the repository path a failure names in its text.
use std::path::Path;

/// What:
///  The command that reads the commit service's own lines in the journal (Linux with systemd).
/// Why:
///  A service a commit starts is no unit of any service manager:
///  the wrapper starts it as its own child,
///  or in a transient scope of the command's own,
///  so `journalctl --user --unit` finds no unit to read.
///  Every line the service writes carries the identifier stamped on it by
///  `journald_native_the_fields_of_one_entry.rs`'s `IDENTIFIER`,
///  and a wrapper command's own lines carry `journald_native.rs`'s `CLIENT_IDENTIFIER` instead,
///  so this reads the lines of every worktree's service and none of a command's.
///  A control holds the two together (`service_messages_tests.rs`).
pub const LOG_COMMAND: &str = "journalctl --identifier=monochromatic-git-policy-cli-service";

/// The command that turns on user services for an account that is not logged in (Linux with systemd).
pub const LINGER_COMMAND: &str = "loginctl enable-linger";

/// The command that stops this worktree's commit service (round A4's own word),
/// so the next command starts a fresh one of the release that runs it.
/// Why:
///  A service that is running and answers nothing has stopped inside itself,
///  and a machine with no service manager has no `systemctl` to restart it with;
///  this wrapper stops and starts its own service.
pub const STOP_THE_SERVICE_COMMAND: &str = "git monochromatic-git-policy-cli service stop";

/// The command that reads the number of open files the user's service manager gives a program it starts
/// (Linux with systemd).
/// Why:
///   A program that cannot open the files it needs to load never starts,
/// which reads as a service that failed with nothing of its own on its log.
/// No unit file of this release sets a limit of its own,
/// so this is the number that decides whether its program can load,
/// and it is the manager's to answer.
pub const DEFAULT_OPEN_FILES_COMMAND: &str = "systemctl --user show --property=DefaultLimitNOFILE";

/// The commands that show whether the commit was made.
pub const CHECK_COMMANDS: &[&str] = &["git log -1", "git status"];

/// What:
///  The command that shows what the commit service of a worktree is doing,
///  and names the address it answers at.
/// Why:
///  The address of one worktree is the one a stop of it may name,
///  and the wrapper's own command is the one that reads the state of that service without asking for anything:
///  a stop of every service of the account is what a commit must never ask for,
///  because it stops the commits of every other worktree.
pub const STATUS_COMMAND: &str = "git monochromatic-git-policy-cli service status";

/// What a failure says about the staged work when nothing in the repository changed,
/// in the words these failures use.
///  Why:
///   A commit that stopped before it asked anything of the service changed nothing,
/// and the person is owed that sentence in the words of the failure they read.
pub const NOTHING_CHANGED_AND_THE_STAGED_WORK: &str =
    "Your staged changes and your working files are as they were.";

/// The sentence every failure ends with when nothing was changed.
pub const NOTHING_CHANGED: &str = "Nothing in the repository changed.";

/// The texts that must never reach a user:
/// implementation terms the system should have resolved itself.
///  Matched case-insensitively against whole words after the quoted commands are removed.
pub const DENYLIST: &[&str] = &[
    "protocol",
    "journal",
    "request id",
    "daemon",
    "socket",
    "errno",
    "epipe",
    "econnrefused",
    "eagain",
    "flock",
    "lock file",
    "peer",
    "frame",
    "handshake",
    "batch",
    "oid",
    "fast-import",
    "unix domain",
    "abstract",
    "pid",
    "uid",
    "os error",
];

/// The repository path a failure names,
/// as text.
pub fn path_text(path: &Path) -> String {
    return path.display().to_string();
}

/// What:
///  The sentence that says what stands of a commit Git built before the service refused the request:
///  the commit is in the repository,
///  no branch names it,
///  and the two commands that read it and give it a branch.
/// Why:
///  Two refusals of a commit the service did not finish print it,
///  and a commit object that exists is a thing their words must not deny (issue 6290);
///  one wording keeps the name the person matches against the line above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The commit ${name} was built and is in this repository, and no branch names it: \`git show -- ${name}\` reads it, and \`git update-ref -- refs/heads/<the name you want> ${name}\` gives it a branch.`
/// ```
pub fn the_built_commit_stands(name: &str) -> String {
    return format!(
        "The commit {name} was built and is in this repository, and no branch names it: `git show -- {name}` reads it, \
         and `git update-ref -- refs/heads/<the name you want> {name}` gives it a branch."
    );
}
