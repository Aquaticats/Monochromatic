//! What:
//!  The words for a commit where nothing was listening for this worktree's commit service
//!  and no service manager answered to start one,
//!  in a session that names a runtime directory and a program a manager could start.
//! Why:
//!   The platform's own sentence ("this account has no user service manager") was printed here,
//!  and it is a claim this command has not established:
//!  a session can have its manager and still show nothing at this worktree's address,
//!  because the program the manager starts cannot load at all under the limit on open files it is given.
//!  A program that cannot open its own files never reaches its first line,
//!  so the manager reports a unit that failed and the wrapper sees an address nothing listens at,
//!  which is the same state a session with no manager leaves,
//!  measured 2026-11-30 with `RLIMIT_NOFILE=3` on the commit service of a fixture,
//!  where the person read "This account has no user service manager",
//!  and the service's own standard error blamed error 24,
//!  the kernel's "too many open files",
//!  for not opening `libgcc_s.so.1`,
//!  the file that holds the C library's own code.
//!  Nothing here says which of the two it is:
//!  the program is named so the person can run it themselves,
//!  both limits are named with the command that reads each,
//!  and the account's own way to a manager is still offered.
//!  They live beside the renderings rather than inside them,
//!  because the file that renders every failure is at the line bound the repository linter enforces
//!  (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing/serviceMessagesOfNoServiceAndNoManager.ts
//! export const noServiceAndNoManager = (program: string): string => `...`;
//! ```

use crate::service_messages_what_a_failure_gives_a_person::{
    DEFAULT_OPEN_FILES_COMMAND,
    LINGER_COMMAND,
    NOTHING_CHANGED,
};

/// The words a person reads whether a program that cannot load its own files never starts at all.
const A_PROGRAM_THAT_CANNOT_LOAD: &str =
    "A program that cannot open the files it needs to load never reaches its first line, so a service manager can start \
     it and see it fail while nothing of the service is ever there:";

/// What:
///  The words for a commit where nothing answered at the service's address
///  and no service manager answered either,
///  naming the program a manager would start and both limits a program can be refused by.
/// Why:
///  The two states this command cannot tell apart have different next steps,
///  and the program is the one thing the person can try themselves:
///  running it says whether it loads,
///  and a start that fails with "cannot open shared object file" names the limit on open files as the cause.
///  The commit was not made and nothing lands later by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noServiceAndNoManager('/usr/local/bin/git')
/// ```
pub(crate) fn no_service_and_no_manager(program: &str) -> String {
    return format!(
        "Nothing was listening for the commit service of this worktree and no user service manager answered to start \
         one, so this commit was not made. The program a service manager would start for it is `{program}`. \
         {A_PROGRAM_THAT_CANNOT_LOAD} run `{program} --version`, and if it fails the limit on open files is too low. \
         `ulimit -n` names the number this account gives a program, and `{DEFAULT_OPEN_FILES_COMMAND}` names the one \
         the service is given; raise the low one and run the commit again. If this account has no user service \
         manager at all, turn it on with `{LINGER_COMMAND}` (the system must run systemd), or commit from a system \
         that does. {NOTHING_CHANGED}"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_messages_of_no_service_and_no_manager_tests.rs"]
mod tests;
