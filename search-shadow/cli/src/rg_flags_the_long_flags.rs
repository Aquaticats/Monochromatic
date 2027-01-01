//! What:
//! The names ripgrep 16.0.0's long flags carry,
//! one list for each question `rg_flags.rs` asks about a long flag:
//! which names exist,
//! which take a value,
//! which widen a walk,
//! which turn one of those off again,
//! which only print,
//! which read their file from standard input,
//! and which list search paths.
//! Why:
//! The names are a role of their own:
//! they are the words ripgrep's manual writes,
//! copied here by hand,
//! and every question beside them in `rg_flags.rs` does nothing but look one up.
//! A name is mended against `rg --generate man` here,
//! away from the parser that asks about it,
//! and each of the two files keeps under the repository's 300-code-line bound
//! (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`).
//! Nothing here reads `rg_flags.rs`:
//! the questions there read these lists,
//! and never the other way round.
//! Each list is `pub` because only a `pub` item can be read from another file,
//! and this module itself is private to `rg_flags.rs`:
//! the re-exports there decide which of these names the crate shows,
//! so nothing here is public on its own.
//! The names are ripgrep 16.0.0's own,
//! read off `rg --generate man`;
//! `rg_flags_tests.rs` checks them against the manual of whichever ripgrep is installed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-flags-the-long-flags.ts
//! export const KNOWN_LONG_FLAGS: readonly string[] = ['--after-context', '--auto-hybrid-regex', /* ... */];
//! export const VALUE_LONG_FLAGS: readonly string[] = ['--after-context', '--before-context', /* ... */];
//! ```

/// What:
/// `pub const VALUE_LONG_FLAGS: &[&str] = &[...]` lists ripgrep's long flags that take a value,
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
pub const VALUE_LONG_FLAGS: &[&str] = &[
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
/// `pub const KNOWN_LONG_FLAGS: &[&str] = &[...]` holds every long flag ripgrep 16.0.0 names,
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
pub const KNOWN_LONG_FLAGS: &[&str] = &[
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
/// `pub const WIDE_LONG_FLAGS: &[&str] = &[...]` holds the long flags that widen a walk to hidden or ignored files.
/// It is the union of the two families below,
/// and the tests prove that.
/// Why:
/// Such a flag with no search path is the walk the wide-walk refusal exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDE_LONG_FLAGS: readonly string[] = ['--hidden', '--no-ignore', /* ... */];
/// ```
pub const WIDE_LONG_FLAGS: &[&str] = &[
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
/// `-u` given twice widens the same switch,
/// and the parser counts it there.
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
/// This is the other half of a wide walk,
/// and it is the half `-u` widens first.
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
/// `pub const CLEARING_LONG_FLAGS: &[&str]` holds the long flags that turn one of the widening flags off again,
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
pub const CLEARING_LONG_FLAGS: &[&str] = &[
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
/// `pub const INFORMATIONAL_LONG_FLAGS: &[&str] = &[...]` holds the long flags that only print something,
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
pub const INFORMATIONAL_LONG_FLAGS: &[&str] = &[
    "--help",
    "--version",
    "--type-list",
    "--pcre2-version",
    "--generate",
];

/// What:
/// `pub const STDIN_VALUE_LONG_FLAGS: &[&str] = &[...]` holds the long flags whose file ripgrep reads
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
pub const STDIN_VALUE_LONG_FLAGS: &[&str] = &["--file", "--in", "--in0"];

/// What:
/// `pub const PATH_LIST_LONG_FLAGS: &[&str] = &[...]` holds the long flags whose file lists the paths.
/// Why:
/// Those paths are search paths even though no word of the command line names one,
/// so a piped run beside them loses the pipe and a wide run beside them is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_LIST_LONG_FLAGS: readonly string[] = ['--in', '--in0'];
/// ```
pub const PATH_LIST_LONG_FLAGS: &[&str] = &["--in", "--in0"];
