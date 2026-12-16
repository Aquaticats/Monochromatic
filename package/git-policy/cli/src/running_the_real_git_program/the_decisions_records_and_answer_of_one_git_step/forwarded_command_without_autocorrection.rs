//! What:
//!  The one option the wrapper adds to the argument list of a word that names no command,
//!  so Git answers with its own error and suggestion instead of running the command it guessed.
//! Why:
//!  `help.autocorrect` makes Git run the command it guessed for such a word
//!  (`help_unknown_cmd` in `help.c`),
//!  so a mistyped `git rset --hard` could run a hard reset that no guard was asked about.
//!  It is kept out of `forwarded_command.rs` so each file stays inside the line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! withoutAutocorrection(['-C', 'elsewhere', 'rset', '--hard']);
//! //   => ['-C', 'elsewhere', '-c', 'help.autocorrect=0', 'rset', '--hard']
//! ```

/// The global-option parser,
///  to find where the caller's options end and the command word starts.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};
/// `OsString` is owned operating-system text of raw OS bytes,
///  where its sibling `String` must hold UTF-8.
use std::ffi::OsString;

/// What:
///  The setting that stops Git from running a command it guessed for a mistyped word:
///  the key `help.autocorrect` and the value `0`.
/// Why:
///  `0` makes Git run nothing and still print the command it guessed,
///  where a negative value would take that suggestion away from the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUTOCORRECTION_OFF = 'help.autocorrect=0';
/// ```
const AUTOCORRECTION_OFF: &str = "help.autocorrect=0";

/// What:
///  The argument list Git runs for one invocation,
///  with autocorrection switched off after the caller's own global options.
///  `&[OsString]` borrows the arguments as the caller wrote them.
/// Why:
///  A word the wrapper does not know and Git cannot find is judged by nothing,
///  and `help.autocorrect` then makes Git run the command it guessed
///  (`help_unknown_cmd` in `help.c`):
///  a mistyped `git rset --hard` ran a hard reset and the edit was gone with no refusal and no copy.
///  Overriding the setting for that one call leaves Git's own answer in place:
///  at `0` Git prints `git: 'rset' is not a git command` with the most similar command and runs nothing,
///  which is what a mistyped word asks for,
///  while every other unknown name still reaches Git and answers exactly as it always did.
///  The option follows the caller's globals because Git applies the last `-c` it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutAutocorrection(args: string[]): string[]; // [...globals, '-c', 'help.autocorrect=0', ...rest]
/// ```
pub(crate) fn without_autocorrection(arguments: &[OsString]) -> Vec<OsString> {
    let layout: GlobalLayout = global_layout(arguments);
    // A list with no command word has no word Git could correct, so it is handed back as it stands.
    if layout.outcome != GlobalOutcome::Command {
        return arguments.to_vec();
    }
    // What: the caller's own global options, borrowed by range and copied into their own list.
    // Why: the wrapper's option must follow every one of them, because the last `-c` wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corrected: string[] = arguments.slice(0, prefix_len);
    // ```
    let mut corrected: Vec<OsString> = arguments[..layout.prefix_len].to_vec();
    // The option stands as the two words Git's command line takes it as.
    corrected.push(OsString::from("-c"));
    corrected.push(OsString::from(AUTOCORRECTION_OFF));
    // The command word and everything after it follow unchanged, so Git runs the command it was given.
    corrected.extend(arguments[layout.prefix_len..].iter().cloned());
    return corrected;
}
