//! What:
//!  The option tables of `git fetch` and `git pull`,
//!  and which of the words typed after either would cut history.
//! Why:
//!  A fetch with a depth writes `shallow` into the Git directory every linked worktree shares,
//!  so the words have to be read the way Git reads them:
//!  attached and separate values,
//!  unambiguous beginnings of a long option and `--no-` forms.
//!  Git 2.56.1 has no setting that asks for a depth:
//!  `git_fetch_config` in `builtin/fetch.c` and `handle_config` in `remote.c` read none,
//!  so the typed words are the whole question.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // optionsThatCutHistory('fetch', ['--dep=1', 'origin']); // ['--depth']
//! ```

/// Import the walk that reads one command's options as Git does.
/// What:
///  A function of this package.
///  It takes the words,
///  a table of options and the parse switches,
///  and reports each option found with its position.
/// Why:
///  A second way of reading the words would disagree with Git somewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseOptions } from './reading-a-command-line-option-by-option';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
/// Import the shape of one row of an option table.
/// What:
///  A record of a short letter,
///  a long name,
///  how a value follows and an identifier.
/// Why:
///  The tables of this file are lists of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OptionSpec } from './command-options-types';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionSpec;
/// Import the three ways a value follows an option.
/// What:
///  A closed set of names:
///  no value,
///  a required one,
///  an attached one only.
/// Why:
///  Each row says which,
///  so `1` in `--depth 1` is not taken for a remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Arity } from './command-options-types';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::Arity;
/// Import what one walk answers.
/// What:
///  The options found in the order Git applies them,
///  and the other words.
/// Why:
///  The last use of an option decides,
///  so the order is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ParsedOptions } from './command-options-types';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::ParsedOptions;
/// Import the parse switches of an ordinary command.
/// What:
///  A constant:
///  unknown options are refused and options may stand after other words.
/// Why:
///  `git fetch` and `git pull` read their words this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_MODE } from './command-options-types';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::DEFAULT_MODE;
/// Import the identifier of a row nobody asks about.
/// What:
///  The number zero under a name.
/// Why:
///  Most rows only say whether a value follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNREAD } from './command-options-types';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::UNREAD;
/// Import the maker of one row.
/// What:
///  A function that builds an `OptionSpec` from its five fields.
/// Why:
///  One line per option keeps each table readable beside Git's C source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { row } from './command-options-types';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::row;
/// Import raw text of the operating system.
/// What:
///  `OsString` is owned text of raw bytes (its sibling `String` must be UTF-8).
/// Why:
///  The words are the person's own and are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: process.argv entries.
/// ```
use std::ffi::OsString;

/// What:
///  The identifier of `--depth`.
///  `u16` is an unsigned 16-bit integer (its siblings are `u8`,
///  `u32` and `usize`).
/// Why:
///  A parsed option is told apart by number,
///  whatever spelling named it;
///  `u16` is what a row holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPTH = 1;
/// ```
const DEPTH: u16 = 1;
/// The identifier of `--shallow-since`.
const SHALLOW_SINCE: u16 = 2;
/// The identifier of `--shallow-exclude`.
const SHALLOW_EXCLUDE: u16 = 3;
/// The identifier of `--deepen`.
const DEEPEN: u16 = 4;
/// The identifier of `--update-shallow`.
const UPDATE_SHALLOW: u16 = 5;
/// The identifier of `--unshallow`,
/// the way back.
const UNSHALLOW: u16 = 6;

/// What:
///  The options that can leave `shallow` behind,
///  each as its identifier and the name a refusal prints.
///  `&[(u16, &str)]` is a borrowed fixed list of pairs.
/// Why:
///  The question below walks this list once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CUTTING: ReadonlyArray<[number, string]> = [[DEPTH, '--depth'], /* ... */];
/// ```
const CUTTING: &[(u16, &str)] = &[
    (DEPTH, "--depth"),
    (SHALLOW_SINCE, "--shallow-since"),
    (SHALLOW_EXCLUDE, "--shallow-exclude"),
    (DEEPEN, "--deepen"),
    (UPDATE_SHALLOW, "--update-shallow"),
];

pub(crate) const FETCH_TABLE: &[OptionSpec] = &[
    row(UNREAD, Some(b'v'), Some("verbose"), Arity::None, true),
    row(UNREAD, Some(b'q'), Some("quiet"), Arity::None, true),
    row(UNREAD, None, Some("all"), Arity::None, true),
    row(UNREAD, None, Some("set-upstream"), Arity::None, true),
    row(UNREAD, Some(b'a'), Some("append"), Arity::None, true),
    row(UNREAD, None, Some("atomic"), Arity::None, true),
    row(UNREAD, None, Some("upload-pack"), Arity::Required, true),
    row(UNREAD, Some(b'f'), Some("force"), Arity::None, true),
    row(UNREAD, Some(b'm'), Some("multiple"), Arity::None, true),
    row(UNREAD, Some(b't'), Some("tags"), Arity::None, true),
    row(UNREAD, Some(b'n'), Some("no-tags"), Arity::None, true),
    row(UNREAD, Some(b'j'), Some("jobs"), Arity::Required, true),
    row(UNREAD, None, Some("prefetch"), Arity::None, true),
    row(UNREAD, Some(b'p'), Some("prune"), Arity::None, true),
    row(UNREAD, Some(b'P'), Some("prune-tags"), Arity::None, true),
    row(
        UNREAD,
        None,
        Some("recurse-submodules"),
        Arity::Optional,
        true,
    ),
    row(UNREAD, None, Some("dry-run"), Arity::None, true),
    row(UNREAD, None, Some("porcelain"), Arity::None, true),
    row(UNREAD, None, Some("write-fetch-head"), Arity::None, true),
    row(UNREAD, Some(b'k'), Some("keep"), Arity::None, true),
    row(
        UNREAD,
        Some(b'u'),
        Some("update-head-ok"),
        Arity::None,
        true,
    ),
    row(UNREAD, None, Some("progress"), Arity::None, true),
    row(DEPTH, None, Some("depth"), Arity::Required, true),
    row(
        SHALLOW_SINCE,
        None,
        Some("shallow-since"),
        Arity::Required,
        true,
    ),
    row(
        SHALLOW_EXCLUDE,
        None,
        Some("shallow-exclude"),
        Arity::Required,
        true,
    ),
    row(DEEPEN, None, Some("deepen"), Arity::Required, true),
    row(UNSHALLOW, None, Some("unshallow"), Arity::None, true),
    row(UNREAD, None, Some("refetch"), Arity::None, true),
    // Git hides these two from its help and still reads them, so an abbreviation or a refusal has to know them.
    row(
        UNREAD,
        None,
        Some("submodule-prefix"),
        Arity::Required,
        true,
    ),
    row(
        UNREAD,
        None,
        Some("recurse-submodules-default"),
        Arity::Required,
        true,
    ),
    row(
        UPDATE_SHALLOW,
        None,
        Some("update-shallow"),
        Arity::None,
        true,
    ),
    row(UNREAD, None, Some("refmap"), Arity::Required, true),
    row(
        UNREAD,
        Some(b'o'),
        Some("server-option"),
        Arity::Required,
        true,
    ),
    row(UNREAD, Some(b'4'), Some("ipv4"), Arity::None, true),
    row(UNREAD, Some(b'6'), Some("ipv6"), Arity::None, true),
    row(
        UNREAD,
        None,
        Some("negotiation-restrict"),
        Arity::Required,
        true,
    ),
    row(UNREAD, None, Some("negotiation-tip"), Arity::Required, true),
    row(
        UNREAD,
        None,
        Some("negotiation-include"),
        Arity::Required,
        true,
    ),
    row(UNREAD, None, Some("negotiate-only"), Arity::None, true),
    row(UNREAD, None, Some("filter"), Arity::Required, true),
    row(UNREAD, None, Some("auto-maintenance"), Arity::None, true),
    row(UNREAD, None, Some("auto-gc"), Arity::None, true),
    row(UNREAD, None, Some("show-forced-updates"), Arity::None, true),
    row(UNREAD, None, Some("write-commit-graph"), Arity::None, true),
    row(UNREAD, None, Some("stdin"), Arity::None, true),
];

pub(crate) const PULL_TABLE: &[OptionSpec] = &[
    row(UNREAD, Some(b'v'), Some("verbose"), Arity::None, true),
    row(UNREAD, Some(b'q'), Some("quiet"), Arity::None, true),
    row(UNREAD, None, Some("progress"), Arity::None, true),
    row(
        UNREAD,
        None,
        Some("recurse-submodules"),
        Arity::Optional,
        true,
    ),
    row(UNREAD, Some(b'r'), Some("rebase"), Arity::Optional, true),
    row(UNREAD, Some(b'n'), Some("no-diffstat"), Arity::None, true),
    row(UNREAD, None, Some("stat"), Arity::None, true),
    // Git hides `--summary`, a synonym of `--stat`, from its help and still reads it.
    row(UNREAD, None, Some("summary"), Arity::None, true),
    row(UNREAD, None, Some("compact-summary"), Arity::None, true),
    row(UNREAD, None, Some("log"), Arity::Optional, true),
    row(UNREAD, None, Some("signoff"), Arity::Optional, true),
    row(UNREAD, None, Some("squash"), Arity::None, true),
    row(UNREAD, None, Some("commit"), Arity::None, true),
    row(UNREAD, None, Some("edit"), Arity::None, true),
    row(UNREAD, None, Some("cleanup"), Arity::Required, true),
    row(UNREAD, None, Some("ff"), Arity::None, true),
    row(UNREAD, None, Some("ff-only"), Arity::None, true),
    row(UNREAD, None, Some("verify"), Arity::None, true),
    row(UNREAD, None, Some("verify-signatures"), Arity::None, true),
    row(UNREAD, None, Some("autostash"), Arity::None, true),
    row(UNREAD, Some(b's'), Some("strategy"), Arity::Required, true),
    row(
        UNREAD,
        Some(b'X'),
        Some("strategy-option"),
        Arity::Required,
        true,
    ),
    row(UNREAD, Some(b'S'), Some("gpg-sign"), Arity::Optional, true),
    row(
        UNREAD,
        None,
        Some("allow-unrelated-histories"),
        Arity::None,
        true,
    ),
    row(UNREAD, None, Some("all"), Arity::None, true),
    row(UNREAD, Some(b'a'), Some("append"), Arity::None, true),
    row(UNREAD, None, Some("upload-pack"), Arity::Required, true),
    row(UNREAD, Some(b'f'), Some("force"), Arity::None, true),
    row(UNREAD, Some(b't'), Some("tags"), Arity::None, true),
    row(UNREAD, Some(b'p'), Some("prune"), Arity::None, true),
    row(UNREAD, Some(b'j'), Some("jobs"), Arity::Optional, true),
    row(UNREAD, None, Some("dry-run"), Arity::None, true),
    row(UNREAD, Some(b'k'), Some("keep"), Arity::None, true),
    row(DEPTH, None, Some("depth"), Arity::Required, true),
    row(
        SHALLOW_SINCE,
        None,
        Some("shallow-since"),
        Arity::Required,
        true,
    ),
    row(
        SHALLOW_EXCLUDE,
        None,
        Some("shallow-exclude"),
        Arity::Required,
        true,
    ),
    row(DEEPEN, None, Some("deepen"), Arity::Required, true),
    row(UNSHALLOW, None, Some("unshallow"), Arity::None, true),
    row(
        UPDATE_SHALLOW,
        None,
        Some("update-shallow"),
        Arity::None,
        true,
    ),
    row(UNREAD, None, Some("refmap"), Arity::Required, true),
    row(
        UNREAD,
        Some(b'o'),
        Some("server-option"),
        Arity::Required,
        true,
    ),
    row(UNREAD, Some(b'4'), Some("ipv4"), Arity::None, true),
    row(UNREAD, Some(b'6'), Some("ipv6"), Arity::None, true),
    row(
        UNREAD,
        None,
        Some("negotiation-restrict"),
        Arity::Required,
        true,
    ),
    row(UNREAD, None, Some("negotiation-tip"), Arity::Required, true),
    row(
        UNREAD,
        None,
        Some("negotiation-include"),
        Arity::Required,
        true,
    ),
    row(UNREAD, None, Some("show-forced-updates"), Arity::None, true),
    row(UNREAD, None, Some("set-upstream"), Arity::None, true),
];

/// What:
///  The names of the typed options that would cut history,
///  or an empty list.
///  `&[u8]` borrows the command word's bytes;
///  `&[OsString]` borrows the words after it;
///  `Vec<&'static str>` is an owned,
///  growable list of texts baked into the program.
/// Why:
///  The refusal names what it found.
///  A list that is empty covers three answers that all let Git run:
///  another command,
///  words Git itself refuses before it does anything,
///  and `--unshallow`,
///  which brings history back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionsThatCutHistory(word: string, region: string[]): string[];
/// ```
pub(crate) fn options_that_cut_history(
    word: &[u8],
    region: &[OsString],
) -> Vec<&'static str> {
    // What: `if`/`else if` picks the table; `Vec::new()` is an empty owned list, returned for every other command.
    // Why:  Only these two commands take the options and write the shared Git directory with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (word !== 'fetch' && word !== 'pull') return [];
    // ```
    let table: &[OptionSpec] = if word == b"fetch" {
        FETCH_TABLE
    } else if word == b"pull" {
        PULL_TABLE
    } else {
        return Vec::new();
    };
    // What: `match` unpacks the `Result`: `Ok` holds the options found, `Err` says Git would refuse the words.
    //       `&[]` lends an empty list of wrapper flags, which were removed before this question.
    // Why:  Words Git refuses change nothing, so there is nothing to guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let parsed; try { parsed = parseOptions(region, table); } catch { return []; }
    // ```
    let parsed: ParsedOptions = match parse_options(region, table, DEFAULT_MODE, &[]) {
        Ok(found) => found,
        Err(_refused_by_git) => return Vec::new(),
    };
    // `mut` lets the loop push each name found.
    let mut cutting: Vec<&'static str> = Vec::new();
    // `for (id, name) in CUTTING` borrows each pair; `*id` below reads the number behind the borrow.
    for (id, name) in CUTTING {
        // What: `false` until a use of this option is seen; each later use overwrites it, and `--no-` turns it off.
        // Why:  Git applies the uses in order, so `--depth=1 --no-depth` asks for no depth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = parsed.occurrences.filter(o => o.id === id).at(-1); const asked = last !== undefined && !last.negated;
        // ```
        let mut asked: bool = false;
        // `&parsed.occurrences` lends the list to the loop instead of moving it.
        for occurrence in &parsed.occurrences {
            if occurrence.id == UNSHALLOW {
                // `Vec::new()`: the way back is never refused.
                return Vec::new();
            }
            if occurrence.id == *id {
                asked = !occurrence.negated;
            }
        }
        if asked {
            // `.push` appends; the text is borrowed for the whole program, so nothing is copied.
            cutting.push(name);
        }
    }
    // Hand the names to the caller.
    return cutting;
}

/// The reading's controls stay out of the release executable.
#[cfg(test)]
#[path = "command_fetch_tests.rs"]
mod tests;
