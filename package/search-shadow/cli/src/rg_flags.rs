//! What:
//! The part of ripgrep's command line the shadow has to read:
//! which long flags and which short letters exist,
//! which of them take a value,
//! which widen a walk,
//! which only print something,
//! and which read their file from standard input when that file is `-`.
//! Why:
//! Both refusals rest on how many words of the argument list are search paths,
//! and the value of a flag is not a search path.
//! A word the shadow cannot place is a guess about that count,
//! and both refusals decline to decide on a guess (`walk_reader.rs`,
//! "A flag the shadow does not know").
//! The names are ripgrep 16.0.0's own,
//! read off `rg --generate man`;
//! `rg_flags_tests.rs` checks them against the manual of whichever ripgrep is installed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-flags.ts
//! export function isKnownLongFlag(name: string): boolean { ... }
//! export function longFlagTakesValue(name: string): boolean { ... }
//! export function widensWalk(name: string): boolean { ... }
//! ```

/// What:
/// `const VALUE_LONG_FLAGS: &[&str] = &[...]` lists ripgrep's long flags that take a value,
/// each written with its two leading dashes.
/// `&[&str]` is a borrowed read-only list of string slices (the siblings are `Vec<&str>`,
/// which owns the list,
/// and `[&str; 40]`,
/// which fixes the length in the type).
/// Why:
/// The parser skips the word after one of these,
/// so a glob or a number is never counted as a search path.
/// It is `&[&str]` and not `Vec<&str>` because the list never changes while the program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VALUE_LONG_FLAGS: readonly string[] = ['--after-context', '--before-context', /* ... */];
/// ```
const VALUE_LONG_FLAGS: &[&str] = &[
    "--after-context",
    "--before-context",
    "--color",
    "--colors",
    "--context",
    "--context-separator",
    "--dfa-size-limit",
    "--encoding",
    "--engine",
    "--field-context-separator",
    "--field-match-separator",
    "--file",
    "--generate",
    "--glob",
    "--glob-not",
    "--hostname-bin",
    "--hyperlink-format",
    "--iglob",
    "--ignore-file",
    "--in",
    "--in0",
    "--max-bytes",
    "--max-columns",
    "--max-count",
    "--max-depth",
    "--max-filesize",
    "--maxdepth",
    "--path-separator",
    "--pre",
    "--pre-glob",
    "--regex-size-limit",
    "--regexp",
    "--replace",
    "--sort",
    "--sortr",
    "--threads",
    "--type",
    "--type-add",
    "--type-clear",
    "--type-not",
];

/// What:
/// `const KNOWN_LONG_FLAGS: &[&str] = &[...]` holds every long flag ripgrep 16.0.0 names,
/// whether it takes a value or not.
/// It repeats the names of the value list,
/// the widening list and the informational list,
/// and the tests prove the three are part of it.
/// Why:
/// A long flag outside this list is one the shadow cannot reason about,
/// so both refusals decline to decide instead of guessing what its words mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KNOWN_LONG_FLAGS: readonly string[] = ['--after-context', '--auto-hybrid-regex', /* ... */];
/// ```
const KNOWN_LONG_FLAGS: &[&str] = &[
    "--after-context",
    "--auto-hybrid-regex",
    "--before-context",
    "--binary",
    "--block-buffered",
    "--byte-offset",
    "--case-sensitive",
    "--color",
    "--colors",
    "--column",
    "--context",
    "--context-separator",
    "--count",
    "--count-matches",
    "--crlf",
    "--debug",
    "--dfa-size-limit",
    "--encoding",
    "--engine",
    "--field-context-separator",
    "--field-match-separator",
    "--file",
    "--files",
    "--files-with-matches",
    "--files-without-match",
    "--fixed-strings",
    "--follow",
    "--generate",
    "--glob",
    "--glob-case-insensitive",
    "--glob-not",
    "--heading",
    "--help",
    "--hidden",
    "--hostname-bin",
    "--hyperlink-format",
    "--iglob",
    "--ignore",
    "--ignore-case",
    "--ignore-dot",
    "--ignore-exclude",
    "--ignore-file",
    "--ignore-file-case-insensitive",
    "--ignore-files",
    "--ignore-global",
    "--ignore-messages",
    "--ignore-parent",
    "--ignore-vcs",
    "--include-zero",
    "--in",
    "--in0",
    "--invert-match",
    "--json",
    "--line-buffered",
    "--line-number",
    "--line-regexp",
    "--max-bytes",
    "--max-columns",
    "--max-columns-preview",
    "--max-count",
    "--max-depth",
    "--max-filesize",
    "--maxdepth",
    "--messages",
    "--mmap",
    "--multiline",
    "--multiline-dotall",
    "--no-auto-hybrid-regex",
    "--no-binary",
    "--no-block-buffered",
    "--no-byte-offset",
    "--no-column",
    "--no-config",
    "--no-context-separator",
    "--no-crlf",
    "--no-encoding",
    "--no-filename",
    "--no-fixed-strings",
    "--no-follow",
    "--no-glob-case-insensitive",
    "--no-heading",
    "--no-hidden",
    "--no-ignore",
    "--no-ignore-dot",
    "--no-ignore-exclude",
    "--no-ignore-file-case-insensitive",
    "--no-ignore-files",
    "--no-ignore-global",
    "--no-ignore-messages",
    "--no-ignore-parent",
    "--no-ignore-vcs",
    "--no-include-zero",
    "--no-invert-match",
    "--no-json",
    "--no-line-buffered",
    "--no-line-number",
    "--no-max-columns-preview",
    "--no-messages",
    "--no-mmap",
    "--no-multiline",
    "--no-multiline-dotall",
    "--no-one-file-system",
    "--no-pcre2",
    "--no-pcre2-unicode",
    "--no-pre",
    "--no-require-git",
    "--no-search-zip",
    "--no-sort-files",
    "--no-stats",
    "--no-text",
    "--no-trim",
    "--no-unicode",
    "--null",
    "--null-data",
    "--one-file-system",
    "--only-matching",
    "--passthru",
    "--passthrough",
    "--path-separator",
    "--pcre2",
    "--pcre2-unicode",
    "--pcre2-version",
    "--pre",
    "--pre-glob",
    "--pretty",
    "--quiet",
    "--regex-size-limit",
    "--regexp",
    "--replace",
    "--require-git",
    "--search-zip",
    "--smart-case",
    "--sort",
    "--sort-files",
    "--sortr",
    "--stats",
    "--stop-on-nonmatch",
    "--text",
    "--threads",
    "--trace",
    "--trim",
    "--type",
    "--type-add",
    "--type-clear",
    "--type-list",
    "--type-not",
    "--unicode",
    "--unrestricted",
    "--version",
    "--vimgrep",
    "--with-filename",
    "--word-regexp",
];

/// What:
/// `const WIDE_LONG_FLAGS: &[&str] = &[...]` holds the long flags that widen a walk to hidden or ignored files.
/// It is the union of the two families below,
/// and the tests prove that.
/// Why:
/// Such a flag with no search path is the walk the wide-walk refusal exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDE_LONG_FLAGS: readonly string[] = ['--hidden', '--no-ignore', /* ... */];
/// ```
const WIDE_LONG_FLAGS: &[&str] = &[
    "--hidden",
    "--no-ignore",
    "--no-ignore-vcs",
    "--no-ignore-parent",
    "--no-ignore-global",
    "--no-ignore-dot",
    "--no-ignore-exclude",
    "--no-ignore-files",
    "--unrestricted",
];

/// What:
/// `pub const HIDDEN_LONG_FLAGS: &[&str]` holds the long flag that makes ripgrep search the files and folders whose
/// names begin with a dot.
/// `-u` given twice widens the same switch, and the parser counts it there.
/// Why:
/// A walk is wide when the hidden switch is on or one ignore source is off,
/// and a test holds this list against the manual beside the ignore one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const HIDDEN_LONG_FLAGS: readonly string[] = ['--hidden'];
/// ```
pub const HIDDEN_LONG_FLAGS: &[&str] = &["--hidden"];

/// What:
/// `pub const IGNORE_LONG_FLAGS: &[&str]` holds the long flags that stop ripgrep respecting ignore files.
/// Why:
/// This is the other half of a wide walk, and it is the half `-u` widens first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const IGNORE_LONG_FLAGS: readonly string[] = ['--no-ignore', '--no-ignore-vcs', /* ... */];
/// ```
pub const IGNORE_LONG_FLAGS: &[&str] = &[
    "--no-ignore",
    "--no-ignore-vcs",
    "--no-ignore-parent",
    "--no-ignore-global",
    "--no-ignore-dot",
    "--no-ignore-exclude",
    "--no-ignore-files",
];

/// What:
/// `const CLEARING_LONG_FLAGS: &[&str]` holds the long flags that turn one of the widening flags off again,
/// each one the flag ripgrep's manual names under "This flag can be disabled with ...".
/// Why:
/// ripgrep reads the flags in order and the last one of a family wins,
/// so `rg --hidden --no-hidden needle` reads no hidden file and must not be refused;
/// a configuration file that widens a walk and a command line that narrows it again is the same case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLEARING_LONG_FLAGS: readonly string[] = ['--no-hidden', '--ignore', /* ... */];
/// ```
const CLEARING_LONG_FLAGS: &[&str] = &[
    "--no-hidden",
    "--ignore",
    "--ignore-dot",
    "--ignore-exclude",
    "--ignore-files",
    "--ignore-global",
    "--ignore-parent",
    "--ignore-vcs",
];

/// What:
/// `const INFORMATIONAL_LONG_FLAGS: &[&str] = &[...]` holds the long flags that only print something,
/// such as help,
/// a version,
/// a list,
/// a generated document),
/// so the run walks nothing and reads nothing.
/// Why:
/// Neither refusal applies to a run that only prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INFORMATIONAL_LONG_FLAGS: readonly string[] = ['--help', '--version', /* ... */];
/// ```
const INFORMATIONAL_LONG_FLAGS: &[&str] = &[
    "--help",
    "--version",
    "--type-list",
    "--pcre2-version",
    "--generate",
];

/// What:
/// `const STDIN_VALUE_LONG_FLAGS: &[&str] = &[...]` holds the long flags whose file ripgrep reads
/// from standard input when the value is exactly `-`.
/// Why:
/// The pipe is one of ripgrep's own inputs there,
/// so the pipe refusal must not fire.
/// `--file` reads the patterns and `--in` / `--in0` read the list of search paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STDIN_VALUE_LONG_FLAGS: readonly string[] = ['--file', '--in', '--in0'];
/// ```
const STDIN_VALUE_LONG_FLAGS: &[&str] = &["--file", "--in", "--in0"];

/// What:
/// `const PATH_LIST_LONG_FLAGS: &[&str] = &[...]` holds the long flags whose file lists the paths.
/// Why:
/// Those paths are search paths even though no word of the command line names one,
/// so a piped run beside them loses the pipe and a wide run beside them is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_LIST_LONG_FLAGS: readonly string[] = ['--in', '--in0'];
/// ```
const PATH_LIST_LONG_FLAGS: &[&str] = &["--in", "--in0"];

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
/// The manual states exactly that difference: `--no-ignore` implies the other five `--no-ignore-*` flags but not
/// `--no-ignore-files`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreChange = { kind: 'one'; source: IgnoreSource; respected: boolean } | { kind: 'every-source-but-files'; respected: boolean };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum IgnoreChange {
    /// One source is turned on (`true`) or off (`false`).
    One(IgnoreSource, bool),
    /// Five sources are turned on or off together; the `--ignore-file` source keeps its own switch.
    EverySourceButFiles(bool),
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
/// so the last flag for one source decides, as ripgrep reads them.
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
/// The walk reader counts these, because the first one is `--no-ignore` and the second one adds `--hidden`.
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

/// The unit tests of these lists against the installed ripgrep's own manual.
#[cfg(test)]
#[path = "rg_flags_tests.rs"]
mod tests;
