//! What:
//!  Whether a typed command asks Git for a help page instead of doing its work.
//! Why:
//!  A help request moves nothing,
//!  so the caller that settles a saved merge and the caller that reads a command both need this answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const asksForHelp = (word: Uint8Array, region: string[]) => word === 'help' || (word === 'merge' && runsNoMerge(region)) || parseErr(word, region) === 'help-requested';
//! ```

/// Import the owned argument type the typed command region holds.
use std::ffi::OsString;

/// What:
///  Whether a command asks for help and so moves nothing,
///  read through the option readers the package already has.
/// Why:
///  A help request prints a page and exits without touching a branch,
///  so it does not wait for a saved merge and says no waiting line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asksForHelp = (word, region) => word === 'help' || (word === 'merge' && runsNoMerge(region)) || parseErr(word, region) === 'help-requested';
/// ```
pub(crate) fn asks_for_help(
    word: &[u8],
    region: &[OsString],
) -> bool {
    return match word {
        b"help" => true,
        b"merge" => region.first().is_some_and(|first| {
            return matches!(first.as_encoded_bytes(), b"--help" | b"-h");
        }),
        b"commit" => crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_commit::parse_commit_region(region, &[])
            .err()
            .is_some_and(|error| return error.kind == crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionErrorKind::HelpRequested),
        b"push" => crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::parse_push_region(region, &[])
            .err()
            .is_some_and(|error| return error.kind == crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionErrorKind::HelpRequested),
        b"pull" => crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options(
            region,
            crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_fetch::PULL_TABLE,
            crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::DEFAULT_MODE,
            &[],
        )
        .err()
        .is_some_and(|error| return error.kind == crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionErrorKind::HelpRequested),
        _ => false,
    };
}
