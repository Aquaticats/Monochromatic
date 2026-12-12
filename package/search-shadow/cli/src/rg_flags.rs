//! What:
//! The part of ripgrep's command line the shadow has to read:
//! which long flags and which short letters exist,
//! which of them take a value,
//! which widen a walk,
//! which only print something,
//! which read their file from standard input when that file is `-`,
//! and whether a command line carries the one flag that stops the configuration read.
//! Why:
//! Both refusals rest on how many words of the argument list are search paths,
//! and the value of a flag is not a search path.
//! A word the shadow cannot place is a guess about that count,
//! and both refusals decline to decide on a guess (`walk_reader.rs`,
//! "A flag the shadow does not know").
//!
//! The long flag names themselves are `rg_flags_the_long_flags.rs`,
//! which this file declares and re-exports;
//! the questions below ask about a name and never spell one out.
//! The short letters are few enough to stand here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-flags.ts
//! export function isKnownLongFlag(name: string): boolean { ... }
//! export function longFlagTakesValue(name: string): boolean { ... }
//! export function widensWalk(name: string): boolean { ... }
//! ```

/// What:
/// `use self::rg_flags_the_long_flags::VALUE_LONG_FLAGS;` binds the name
/// `VALUE_LONG_FLAGS` in this file to the list of long flags that take a value,
/// which the sibling file `rg_flags_the_long_flags.rs` declares,
/// so the question below reads it here without this file holding one flag name of its own.
/// Why:
/// The names are the sibling's role and the questions are this file's,
/// and a binding is the one line each name needs to keep its own path here
/// while the list it stands for lives next door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VALUE_LONG_FLAGS } from './rg-flags-the-long-flags.ts';
/// ```
use self::rg_flags_the_long_flags::VALUE_LONG_FLAGS;

/// Binds the list of every long flag ripgrep has,
/// from the sibling file that holds it.
use self::rg_flags_the_long_flags::KNOWN_LONG_FLAGS;

/// Binds the list of long flags that widen a walk,
/// from the sibling file that holds it.
use self::rg_flags_the_long_flags::WIDE_LONG_FLAGS;

/// Re-exports the hidden half of the widened walk,
/// so a caller keeps writing `rg_flags::HIDDEN_LONG_FLAGS`.
pub use self::rg_flags_the_long_flags::HIDDEN_LONG_FLAGS;

/// Re-exports the ignore half of the widened walk,
/// so a caller keeps writing `rg_flags::IGNORE_LONG_FLAGS`.
pub use self::rg_flags_the_long_flags::IGNORE_LONG_FLAGS;

/// Binds the list of long flags that turn a widening flag off again,
/// from the sibling file that holds it.
use self::rg_flags_the_long_flags::CLEARING_LONG_FLAGS;

/// Binds the list of long flags that only print,
/// from the sibling file that holds it.
use self::rg_flags_the_long_flags::INFORMATIONAL_LONG_FLAGS;

/// Binds the list of long flags whose file ripgrep reads from standard input,
/// from the sibling file that holds it.
use self::rg_flags_the_long_flags::STDIN_VALUE_LONG_FLAGS;

/// Binds the list of long flags whose file lists the search paths,
/// from the sibling file that holds it.
use self::rg_flags_the_long_flags::PATH_LIST_LONG_FLAGS;

/// What:
/// `const VALUE_SHORT_LETTERS: &str` holds the one-letter flags that take a value,
/// such as `-g '*.ts'`,
/// `-A3`,
/// `-e pattern`).
/// Why:
/// In a cluster such as `-uA3` the first value letter ends the flags and takes the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VALUE_SHORT_LETTERS = 'ABCEGMTdefgjmrt';
/// ```
const VALUE_SHORT_LETTERS: &str = "ABCEGMTdefgjmrt";

/// What:
/// `const KNOWN_SHORT_LETTERS: &str = "..."` is every one-letter flag ripgrep 16.0.0 accepts,
/// whether it takes a value or not.
/// Why:
/// A letter outside this list is one the shadow cannot reason about,
/// so both refusals decline to decide instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KNOWN_SHORT_LETTERS = '.0ABCEFGHILMNPSTUVabcdefghijlmnopqrstuvwxz';
/// ```
const KNOWN_SHORT_LETTERS: &str = ".0ABCEFGHILMNPSTUVabcdefghijlmnopqrstuvwxz";

/// What:
/// `const WIDE_SHORT_LETTERS: &str = "u."` holds the one-letter flags that widen a walk:
/// `-u` (unrestricted,
/// repeatable) and `-.` (hidden).
/// Why:
/// They widen exactly as `--unrestricted` and `--hidden` do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDE_SHORT_LETTERS = 'u.';
/// ```
const WIDE_SHORT_LETTERS: &str = "u.";

/// What:
/// `const STDIN_VALUE_SHORT_LETTERS: &str = "f"` holds the one-letter flags whose file ripgrep
/// reads from standard input when the value is exactly `-`.
/// Why:
/// `-f -` reads the patterns from the pipe,
/// so the pipe refusal must not fire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STDIN_VALUE_SHORT_LETTERS = 'f';
/// ```
const STDIN_VALUE_SHORT_LETTERS: &str = "f";

/// What:
/// `pub const NO_CONFIG_FLAG: &str = "--no-config";` is the one long flag that makes ripgrep read no configuration
/// file (spelled `--no-config` in ripgrep's manual).
/// Why:
/// A word list that carries this flag as a flag stops the read the shadow makes of that file,
/// and one that carries it as a value does not,
/// so the name is declared once beside the walk that tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NO_CONFIG_FLAG = '--no-config';
/// ```
pub const NO_CONFIG_FLAG: &str = "--no-config";

/// What:
/// `pub fn long_flag_name(token: &str) -> &str` cuts a borrowed word at its first `=` and answers the borrowed piece
/// before it.
/// Why:
/// `--glob=*.ts` and `--glob` are the same flag,
/// and both the walk of this file and the walk reader ask that question,
/// so it is answered here once instead of twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagName(token: string): string { return token.split('=')[0]; }
/// ```
pub fn long_flag_name(token: &str) -> &str {
    // `if let Some((before, _)) = token.split_once('=')` runs the block only when the word holds an `=`.
    if let Some((before, _)) = token.split_once('=') {
        return before;
    }
    return token;
}

/// What:
/// `pub fn is_known_long_flag(name: &str) -> bool` declares a public function that answers whether
/// ripgrep's manual names this long flag at all.
/// Why:
/// A `false` tells the caller that the argument list holds a word it cannot place,
/// which is a different answer from "this flag takes no value".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isKnownLongFlag(name: string): boolean { return KNOWN_LONG_FLAGS.includes(name); }
/// ```
pub fn is_known_long_flag(name: &str) -> bool {
    return KNOWN_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub fn long_flag_takes_value(name: &str) -> bool` answers whether a long flag name takes a value,
/// given with its two dashes and without any `=value`.
/// Why:
/// The caller has to skip that value before counting search paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagTakesValue(name: string): boolean { return VALUE_LONG_FLAGS.includes(name); }
/// ```
pub fn long_flag_takes_value(name: &str) -> bool {
    return VALUE_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub fn long_flag_widens_walk(name: &str) -> bool` answers whether this long flag includes
/// hidden or ignored files in the walk.
/// Why:
/// The wide-walk refusal fires only when one of these is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagWidensWalk(name: string): boolean { return WIDE_LONG_FLAGS.includes(name); }
/// ```
pub fn long_flag_widens_walk(name: &str) -> bool {
    return WIDE_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub fn long_flag_only_prints(name: &str) -> bool` answers whether this long flag only prints,
/// so the run walks nothing.
/// Why:
/// Neither refusal applies to a run that only prints,
/// and `rg --help PATTERN PATH` must not be refused for its leftover words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagOnlyPrints(name: string): boolean { return INFORMATIONAL_LONG_FLAGS.includes(name); }
/// ```
pub fn long_flag_only_prints(name: &str) -> bool {
    return INFORMATIONAL_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub fn long_flag_reads_stdin(name: &str) -> bool` answers whether this long flag reads its file
/// from standard input when the value is `-`.
/// Why:
/// The caller then knows the pipe is ripgrep's own input,
/// so the pipe refusal must not fire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagReadsStdin(name: string): boolean { return STDIN_VALUE_LONG_FLAGS.includes(name); }
/// ```
pub fn long_flag_reads_stdin(name: &str) -> bool {
    return STDIN_VALUE_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub fn long_flag_lists_paths(name: &str) -> bool` answers whether this long flag's file lists
/// the search paths to run over.
/// Why:
/// The caller then knows search paths are named without a word naming one,
/// which is what both refusals turn on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagListsPaths(name: string): boolean { return PATH_LIST_LONG_FLAGS.includes(name); }
/// ```
pub fn long_flag_lists_paths(name: &str) -> bool {
    return PATH_LIST_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub fn is_clearing_long_flag(name: &str) -> bool` answers whether this long flag turns a widening flag off.
/// Why:
/// The walk reader asks it after it asked whether the flag widens,
/// so the last of the two readings decides the same way ripgrep's does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isClearingLongFlag(name: string): boolean { return CLEARING_LONG_FLAGS.includes(name); }
/// ```
pub fn is_clearing_long_flag(name: &str) -> bool {
    return CLEARING_LONG_FLAGS.contains(&name);
}

/// What:
/// `pub enum IgnoreSource { ... }` names the six places ripgrep reads ignore rules from,
/// one per `--no-ignore-*` / `--ignore-*` pair in its manual:
/// `.ignore`/`.rgignore` files (`Dot`),
/// a repository's `.git/info/exclude` (`Exclude`),
/// the files named by `--ignore-file` (`Files`),
/// git's global ignore file (`Global`),
/// ignore files in parent directories (`Parent`),
/// and git's own ignore files (`Vcs`).
/// Why:
/// ripgrep keeps one switch per source,
/// so `--no-ignore-dot --ignore-vcs` still searches the files `.ignore` names,
/// and a single widened/not-widened fact would read that command wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreSource = 'dot' | 'exclude' | 'files' | 'global' | 'parent' | 'vcs';
/// ```
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum IgnoreSource {
    /// `.ignore` and `.rgignore` files.
    Dot,
    /// A repository's `.git/info/exclude`.
    Exclude,
    /// Files named by `--ignore-file`.
    Files,
    /// git's global ignore file.
    Global,
    /// Ignore files in the parent directories of the search.
    Parent,
    /// git's ignore files (`.gitignore`).
    Vcs,
}

/// What:
/// `pub enum IgnoreChange { ... }` says what one long flag does to those switches:
/// `One` turns one source on or off,
/// and `EverySourceButFiles` is `--no-ignore` / `--ignore`,
/// which turn all five of those at once but leave the `--ignore-file` source alone.
/// Why:
/// The manual states exactly that difference:
/// `--no-ignore` implies the other five `--no-ignore-*` flags but not
/// `--no-ignore-files`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreChange = { kind: 'one'; source: IgnoreSource; respected: boolean } | { kind: 'every-source-but-files'; respected: boolean };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum IgnoreChange {
    /// One source is turned on (`true`) or off (`false`).
    One(
        /// Which of ripgrep's ignore sources this change names.
        IgnoreSource,
        /// Whether that one source is respected after this change.
        bool,
    ),
    /// Five sources are turned on or off together;
    /// the `--ignore-file` source keeps its own switch.
    EverySourceButFiles(
        /// Whether those five sources are respected after this change.
        bool,
    ),
}

/// What:
/// `pub fn long_flag_hidden_change(name: &str) -> Option<bool>` answers `Some(true)` for `--hidden`,
/// `Some(false)` for `--no-hidden`,
/// and nothing for any other flag.
/// Why:
/// The walk reader records the hidden switch from this one answer,
/// so a later `--no-hidden` narrows what an earlier `--hidden` widened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagHiddenChange(name: string): boolean | undefined {
///   if (name === '--hidden') return true;
///   if (name === '--no-hidden') return false;
///   return undefined;
/// }
/// ```
pub fn long_flag_hidden_change(name: &str) -> Option<bool> {
    if name == "--hidden" {
        return Some(true);
    }
    if name == "--no-hidden" {
        return Some(false);
    }
    return None;
}

/// What:
/// `pub fn long_flag_ignore_change(name: &str) -> Option<IgnoreChange>` answers which ignore switch a long flag
/// turns and which way.
/// Why:
/// The walk reader applies the change at the flag's position,
/// so the last flag for one source decides,
/// as ripgrep reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function longFlagIgnoreChange(name: string): IgnoreChange | undefined {
///   switch (name) {
///     case '--no-ignore': return { kind: 'every-source-but-files', respected: false };
///     case '--ignore': return { kind: 'every-source-but-files', respected: true };
///     case '--no-ignore-vcs': return { kind: 'one', source: 'vcs', respected: false };
///     /* ...one pair per source... */
///   }
///   return undefined;
/// }
/// ```
pub fn long_flag_ignore_change(name: &str) -> Option<IgnoreChange> {
    // `match name` compares the whole text against each arm, from the top down.
    return match name {
        "--no-ignore" => Some(IgnoreChange::EverySourceButFiles(false)),
        "--ignore" => Some(IgnoreChange::EverySourceButFiles(true)),
        "--no-ignore-dot" => Some(IgnoreChange::One(IgnoreSource::Dot, false)),
        "--ignore-dot" => Some(IgnoreChange::One(IgnoreSource::Dot, true)),
        "--no-ignore-exclude" => Some(IgnoreChange::One(IgnoreSource::Exclude, false)),
        "--ignore-exclude" => Some(IgnoreChange::One(IgnoreSource::Exclude, true)),
        "--no-ignore-files" => Some(IgnoreChange::One(IgnoreSource::Files, false)),
        "--ignore-files" => Some(IgnoreChange::One(IgnoreSource::Files, true)),
        "--no-ignore-global" => Some(IgnoreChange::One(IgnoreSource::Global, false)),
        "--ignore-global" => Some(IgnoreChange::One(IgnoreSource::Global, true)),
        "--no-ignore-parent" => Some(IgnoreChange::One(IgnoreSource::Parent, false)),
        "--ignore-parent" => Some(IgnoreChange::One(IgnoreSource::Parent, true)),
        "--no-ignore-vcs" => Some(IgnoreChange::One(IgnoreSource::Vcs, false)),
        "--ignore-vcs" => Some(IgnoreChange::One(IgnoreSource::Vcs, true)),
        _ => None,
    };
}

/// What:
/// `pub fn is_unrestricted_long_flag(name: &str) -> bool` answers whether this long flag is `--unrestricted`
/// (the long spelling of `-u`).
/// Why:
/// The walk reader counts these,
/// because the first one is `--no-ignore` and the second one adds `--hidden`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isUnrestrictedLongFlag(name: string): boolean { return name === '--unrestricted'; }
/// ```
pub fn is_unrestricted_long_flag(name: &str) -> bool {
    return name == "--unrestricted";
}

/// What:
/// `pub fn is_known_short_letter(letter: char) -> bool` answers whether ripgrep has this letter.
/// `char` is one Unicode character (the siblings are `u8`,
/// one byte,
/// and `&str`,
/// a whole text).
/// Why:
/// It is `char` and not `u8` because the cluster is read from a `char` list,
/// so no cast is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isKnownShortLetter(letter: string): boolean { return KNOWN_SHORT_LETTERS.includes(letter); }
/// ```
pub fn is_known_short_letter(letter: char) -> bool {
    return KNOWN_SHORT_LETTERS.contains(letter);
}

/// What:
/// `pub fn short_letter_takes_value(letter: char) -> bool` answers whether the letter takes a value.
/// Why:
/// The caller then takes the rest of the cluster,
/// or the next word,
/// as that value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shortLetterTakesValue(letter: string): boolean { return VALUE_SHORT_LETTERS.includes(letter); }
/// ```
pub fn short_letter_takes_value(letter: char) -> bool {
    return VALUE_SHORT_LETTERS.contains(letter);
}

/// What:
/// `pub fn short_letter_widens_walk(letter: char) -> bool` answers whether this one-letter flag
/// includes hidden or ignored files in the walk.
/// Why:
/// The wide-walk refusal fires only when one of these is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shortLetterWidensWalk(letter: string): boolean { return WIDE_SHORT_LETTERS.includes(letter); }
/// ```
pub fn short_letter_widens_walk(letter: char) -> bool {
    return WIDE_SHORT_LETTERS.contains(letter);
}

/// What:
/// `pub fn short_letter_reads_stdin(letter: char) -> bool` answers whether this one-letter flag
/// reads its file from standard input when the value is `-`.
/// Why:
/// The caller then knows the pipe is ripgrep's own input,
/// so the pipe refusal must not fire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shortLetterReadsStdin(letter: string): boolean { return STDIN_VALUE_SHORT_LETTERS.includes(letter); }
/// ```
pub fn short_letter_reads_stdin(letter: char) -> bool {
    return STDIN_VALUE_SHORT_LETTERS.contains(letter);
}

/// What:
/// `pub fn command_line_stops_config(arguments: &[String]) -> bool` answers whether ripgrep parses a
/// `--no-config` flag somewhere on this command line,
/// which is what makes it read no configuration file at all.
/// `&[String]` is a borrowed view of the words,
/// and `bool` the answer.
/// Why:
/// ripgrep prepends that file's words to the command line,
/// so a `--hidden` line in it widens a walk exactly as a typed `--hidden` does,
/// and the shadow reads the same words to refuse the same walks.
/// The switch itself must stop that read both ways round:
/// a word ripgrep parses as the flag means no file is read,
/// while a word it parses as a value or as a positional is the pattern or a path and leaves the read standing.
/// Only ripgrep's own grammar tells those apart (measured with ripgrep 16.0.0,
/// with a configuration file holding `--hidden` and a repository holding a hidden file):
/// `rg -e --no-config` and `rg --regexp --no-config` searched the hidden file,
/// so the word after a value-taking flag is that flag's value;
/// `rg -- --no-config` searched it too,
/// so every word after `--` is positional;
/// `rg --glob --hidden --files` listed no file,
/// so a long flag's value is the next word even when it starts with a dash;
/// and `rg --no-config -e --no-config` named only the visible file,
/// which is the case this question exists for.
/// The flag lists above are the only list of what takes a value,
/// so this walk and the one in `walk_reader.rs` read one grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function commandLineStopsConfig(arguments: string[]): boolean {
/// for (let index = 0; index < arguments.length; index += 1) {
///     const token = arguments[index];
///     if (token === '--') return false;
///     if (token.startsWith('--')) {
///         const name = longFlagName(token);
///         if (name === NO_CONFIG_FLAG) return true;
///         if (!isKnownLongFlag(name)) continue;
///         if (longFlagTakesValue(name) && !token.includes('=')) index += 1;
///         continue;
///     }
///     if (token.startsWith('-') && token.length > 1) {
///         const letters = [...token].slice(1);
///         for (let position = 0; position < letters.length; position += 1) {
///             const letter = letters[position];
///             if (!isKnownShortLetter(letter)) break;
///             if (!shortLetterTakesValue(letter)) continue;
///             if (position + 1 === letters.length) index += 1;
///             break;
///         }
///     }
/// }
/// return false;
/// }
/// ```
pub fn command_line_stops_config(arguments: &[String]) -> bool {
    let mut index: usize = 0;
    // A manual position lets the loop step over the word a flag takes as its value.
    while index < arguments.len() {
        let token: &str = arguments[index].as_str();
        index += 1;
        // After `--` every word is a positional argument, so no flag ripgrep parses remains on this command line.
        if token == "--" {
            return false;
        }
        // A long flag reaches its name's first `=`; without one, a value it takes is the next word.
        if token.starts_with("--") {
            let name: &str = long_flag_name(token);
            if name == NO_CONFIG_FLAG {
                return true;
            }
            // A flag this file cannot place may take the next word as its value, so the walk reads the next word on
            // its own, exactly as `describe_walk` does; ripgrep refuses such a command line before it searches.
            if !is_known_long_flag(name) {
                continue;
            }
            if long_flag_takes_value(name) && !token.contains('=') {
                index += 1;
            }
            continue;
        }
        // A one-letter cluster ends at its first value letter: the rest of the word is that value, and a value letter
        // that ends the word takes the next one.
        if token.starts_with('-') && token.len() > 1 {
            let letters: Vec<char> = token.chars().skip(1).collect();
            let mut position: usize = 0;
            while position < letters.len() {
                let letter: char = letters[position];
                // A letter ripgrep does not have may take the rest of this word as its value.
                if !is_known_short_letter(letter) {
                    break;
                }
                if short_letter_takes_value(letter) {
                    if position + 1 == letters.len() {
                        index += 1;
                    }
                    break;
                }
                position += 1;
            }
        }
        // Every other word is ripgrep's pattern or one of its search paths.
    }
    return false;
}

/// What:
/// `#[path = "rg_flags_the_long_flags.rs"] mod rg_flags_the_long_flags;` declares a private submodule of this one
/// whose code is the sibling file the `#[path]` line names,
/// and the lists it holds are the long flag names every question below reads.
/// Why:
/// Rust looks for a submodule of `rg_flags.rs` in the `rg_flags/` folder,
/// and this file's companion is a sibling instead;
/// the names are a role of their own and are read on their own,
/// so the file is named for what it holds and the `#[path]` says where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as longFlags from './rg-flags-the-long-flags.ts';
/// ```
#[path = "rg_flags_the_long_flags.rs"]
mod rg_flags_the_long_flags;

/// The unit tests of these lists against the installed ripgrep's own manual.
#[cfg(test)]
#[path = "rg_flags_tests.rs"]
mod tests;
