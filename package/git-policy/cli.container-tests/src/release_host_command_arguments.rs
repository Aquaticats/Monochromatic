//! What:
//!  Parses the release host control command's words into the test filters the
//!  shared host control gate forwards.
//! Why:
//!  The TypeScript command passes every argument except a literal `--` to the
//!  gate as a test filter,
//!  so a filter that starts with a hyphen is still a
//!  filter and every `--` is dropped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const filters = process.argv.slice(2).filter(argument => argument !== '--');
//! ```

/// What:
///  Imports clap's `Parser` derive to declare the positional filter list.
///  The sibling `clap::Command` builder would repeat the same grammar by hand;
///  the derive keeps the one typed record beside its attributes.
/// Why:
///  Repository rule `Parse the new flags with clap` covers this command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;

/// What:
///  `PROGRAM_NAME` is the name clap puts first in its argument vector.
///  `&'static str` holds the fixed name without allocation;
///  the sibling `String` would own a copy for one constant.
/// Why:
///  The parser needs a program name before the caller's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programName = 'run-release-host-controls';
/// ```
const PROGRAM_NAME: &str = "run-release-host-controls";

/// What:
///  `TEST_SEPARATOR` is the one word the TypeScript command drops from its
///  arguments.
///  `&'static str` lets comparisons borrow the word without allocating;
///  the sibling `char` would not match a two-hyphen word.
/// Why:
///  A caller may pass `--` before filters,
///  between them or at the edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const testSeparator = '--';
/// ```
const TEST_SEPARATOR: &str = "--";

/// What:
///  `ReleaseHostCommandArguments` is the clap grammar for the command:
///  zero or more positional filter words,
///  including words that start with a hyphen.
///  `Vec<String>` keeps every word in order;
///  the sibling single `String` would keep only one filter.
/// Why:
///  The wired runner takes a list of test filters and every argument is one
///  except the dropped separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filters = process.argv.slice(2).filter(argument => argument !== '--');
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "run-release-host-controls",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct ReleaseHostCommandArguments {
    /// Every command word before dropping the literal separator.
    #[arg(
        num_args = 0..,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        hide = true
    )]
    words: Vec<String>,
}

/// What:
///  `parse_test_filters` turns the command's raw words into the filter list the
///  shared gate runs with.
///  `&[String]` borrows the caller's lossy-decoded arguments because parsing
///  only clones them into clap's vector;
///  `Result` reports a clap refusal instead of panicking if its grammar rejects
///  an input.
/// Why:
///  Every captured command case calls this one conversion before the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseTestFilters(rawWords: readonly string[]): string[] {
///   return rawWords.filter(argument => argument !== '--');
/// }
/// ```
pub fn parse_test_filters(
    raw_words: &[String],
) -> Result<Vec<String>, clap::Error> {
    // `Vec::new` builds clap's argument vector with the program name first.
    let mut arguments: Vec<String> = Vec::new();
    // `push` puts the fixed program name before the caller's words.
    arguments.push(String::from(PROGRAM_NAME));
    // `extend` copies each borrowed word into clap's owned argument vector.
    arguments.extend(raw_words.iter().cloned());
    // `try_parse_from` parses the declared clap grammar and returns its error.
    let parsed: ReleaseHostCommandArguments =
        ReleaseHostCommandArguments::try_parse_from(arguments.as_slice())?;
    // `Vec::new` collects the filters in the order the command gave them.
    let mut filters: Vec<String> = Vec::new();
    for word in parsed.words {
        if word == TEST_SEPARATOR {
            continue;
        }
        // `push` keeps a non-separator word as one test filter.
        filters.push(word);
    }
    // `Ok` returns the filters the shared gate forwards to the runner.
    return Ok(filters);
}

/// What:
///  Declares the sibling unit cases for accepted and rejected command words.
/// Why:
///  The parser's clap grammar and separator rule are held directly without
///  starting a child program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-host-controls.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_host_command_arguments_tests.rs"]
mod release_host_command_arguments_tests;
