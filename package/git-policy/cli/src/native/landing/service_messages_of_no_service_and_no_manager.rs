//! What:
//!  The words for a commit where nothing was listening for this worktree's commit service
//!  and no service manager could be asked to start one,
//!  in a session that names a runtime directory and a program a manager could start.
//! Why:
//!   The route reaches this sentence only where no bus answered (`landing/service_route.rs`,
//!  `choose_route_or_reason`),
//!  so a manager that runs where this command looks is a manager this command asks,
//!  and the program it starts is reported to the person as a start that failed and not as this state.
//!  What this command has established here is that nothing listened and that it had no manager to ask,
//!  so the account's own way to a manager is the way forward this sentence names first.
//!  The platform's own sentence ("this account has no user service manager") was printed here once,
//!  and it is a claim this command has not established either.
//!  A manager this command could not reach can still have started the service and seen it fail:
//!  a program that cannot open its own files never reaches its first line,
//!  so the manager reports a unit that failed and the wrapper sees an address nothing listens at,
//!  measured 2026-11-30 with `RLIMIT_NOFILE=3` on the commit service of a fixture that started it itself,
//!  with no manager to ask,
//!  where the person read "This account has no user service manager",
//!  and the service's own standard error blamed error 24,
//!  the kernel's "too many open files",
//!  for not opening `libgcc_s.so.1`,
//!  the file that holds the C library's own code.
//!  So the program and both limits follow that way forward:
//!  the program is named so the person can run it themselves,
//!  both limits are named with the command that reads each,
//!  and nothing here says which of the two states it is.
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

/// What:
///  The words a person reads for a program that a manager starts and that cannot open the files it needs to load.
/// Why:
///   Such a program leaves nothing of the service behind and no line of its own on the service's log,
///  so these words say what it does instead of naming a cause the person cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProgramThatCannotLoad = 'A program that cannot open the files it needs to load never reaches its first line, ...';
/// ```
const A_PROGRAM_THAT_CANNOT_LOAD: &str = "A program that cannot open the files it needs to load never reaches its first \
     line, so a manager can start it and see it fail while nothing of the service is ever there.";

/// What:
///  The words for a commit where nothing answered at the service's address
///  and no service manager could be asked to start one,
///  leading with the account's own way to a manager,
///  and then naming the program a manager would start,
///  and both limits a program can be refused by.
/// Why:
///  A manager is what this state has no way to ask and what this command cannot start the service without,
///  so a person who has none is told how to get one first;
///  the program is then the one thing they can try themselves,
///  running it says whether it loads,
///  and a start that fails with "cannot open shared object file" names the limit on open files as the cause.
///  The commit was not made and nothing lands later by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noServiceAndNoManager('/usr/local/bin/git')
/// ```
pub(crate) fn no_service_and_no_manager(program: &str) -> String {
    // What: the program's path spelled so bash, zsh, ksh and fish read it back as one word,
    //       which is the path itself when every byte of it is one a shell leaves alone.
    // Why:  a person pastes the command below, so a path that holds a space, a quote or a `$` must not reach the program
    //       as several words or as a substitution (`crate::shell_quote`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedProgram = shellQuote({ value: Buffer.from(program, 'utf8') });
    // ```
    let quoted_program: String = crate::shell_quote::shell_quote(program.as_bytes());
    return format!(
        "Nothing was listening for the commit service of this worktree and no user service manager could be asked to \
         start one, so this commit was not made. The commit service is the only writer of a commit: if this account \
         has no user service manager this session can reach, turn one on with `{LINGER_COMMAND}` (the system must run \
         systemd), or commit from a system that has one, and run the commit again. Where this account does have a user \
         service manager that this command could not reach, the service may instead have been started and failed: the \
         program a manager starts for this worktree is `{quoted_program}`. {A_PROGRAM_THAT_CANNOT_LOAD} Run \
         `{quoted_program} --version`, and if it fails the limit on open files is too low: `ulimit -n` names the number this \
         account gives a program, and `{DEFAULT_OPEN_FILES_COMMAND}` names the one the service is given; raise the low \
         one and run the commit again. {NOTHING_CHANGED}"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_messages_of_no_service_and_no_manager_tests.rs"]
mod tests;
