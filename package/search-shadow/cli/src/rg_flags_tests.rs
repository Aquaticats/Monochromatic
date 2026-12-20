//! What:
//! Unit tests of the ripgrep flag lists against ripgrep's own manual:
//! the long flag names in `rg_flags_the_long_flags.rs` and the short letters in `rg_flags.rs`.
//! Why:
//! The lists were written by hand,
//! and a value flag missing from them once made a working piped search refuse
//! and let a hidden walk of a whole repository through (issues 6770 and 6771).
//! `rg --generate man` is the flag vocabulary's owner,
//! so the installed ripgrep's manual is what each list is held against,
//! and a run with no ripgrep on `PATH` fails with the line naming the install it needs,
//! because a check that cannot read the manual would pass without checking anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-flags.unit.test.ts
//! describe('rg flags', () => { it('names no long flag the manual does not', () => { ... }); });
//! ```

/// What:
/// Imports the lists themselves.
/// A child module reads its parent's private items,
/// so the test iterates the very lists the parser reads,
/// not a copy.
/// Why:
/// A check in both directions needs both sides,
/// and only the parent holds the lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KNOWN_LONG_FLAGS, VALUE_LONG_FLAGS } from './rg-flags.ts';
/// ```
use super::{
    INFORMATIONAL_LONG_FLAGS,
    KNOWN_LONG_FLAGS,
    KNOWN_SHORT_LETTERS,
    PATH_LIST_LONG_FLAGS,
    STDIN_VALUE_LONG_FLAGS,
    STDIN_VALUE_SHORT_LETTERS,
    VALUE_LONG_FLAGS,
    VALUE_SHORT_LETTERS,
    WIDE_LONG_FLAGS,
    WIDE_SHORT_LETTERS,
    is_known_long_flag,
    is_known_short_letter,
    long_flag_takes_value,
    short_letter_takes_value,
};

/// Imports the PATH lookup that finds the real ripgrep while skipping the shadow links.
use crate::real_binary::find_in_path;

/// Imports the module that reads an environment variable (PATH).
use std::env;

/// Imports `Path` (a borrowed read-only path) and `PathBuf` (the owned one,
/// the sibling).
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Command` (start a program) and `Output` (its result).
use std::process::{
    Command,
    Output,
};

/// What:
/// `const OTHER_TOOLS_FLAG: &str = "--print0"` is the one long flag the manual names that is not ripgrep's:
/// `find`'s `--print0`,
/// quoted in the paragraph about `-0`/`--null`.
/// Why:
/// The manual is the vocabulary's owner,
/// but that one paragraph talks about another program,
/// so the mention is left out by name instead of by a pattern nothing can tell apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_TOOLS_FLAG = '--print0';
/// ```
const OTHER_TOOLS_FLAG: &str = "--print0";

/// What:
/// `const PROSE_ONLY_VALUE_FLAGS: &[&str] = &["--maxdepth"]` holds the value flags ripgrep's manual
/// documents in a sentence instead of an option heading of its own
/// ("An alternative spelling for this flag is --maxdepth.").
/// Why:
/// The list of value flags still has to name them,
/// and the check in both directions needs to know which entries no heading shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROSE_ONLY_VALUE_FLAGS: readonly string[] = ['--maxdepth'];
/// ```
const PROSE_ONLY_VALUE_FLAGS: &[&str] = &["--maxdepth"];

/// What:
/// `fn unescape(manual: &str) -> String` turns the roff escapes of `rg --generate man` into text:
/// the bold and italic markers go,
/// and `\-` becomes `-`.
/// `String` is the owned text (the sibling `&str` is a borrowed view).
/// Why:
/// `--glob\-not` holds its dashes escaped,
/// so no flag name can be read until the escapes are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unescape = (manual: string): string => manual.replaceAll('\\fB', '').replaceAll('\\fP', '').replaceAll('\\-', '-');
/// ```
fn unescape(manual: &str) -> String {
    return manual
        .replace("\\fB", "")
        .replace("\\fI", "")
        .replace("\\fP", "")
        .replace("\\fR", "")
        .replace("\\-", "-")
        .replace("\\&", "");
}

/// What:
/// `fn is_name_byte(byte: u8) -> bool` answers whether one byte may stand inside a flag name.
/// `u8` is one byte (the siblings are `char`,
/// one character,
/// and `usize`,
/// an index).
/// Why:
/// It is `u8` and not `char` because the scan walks the manual's bytes,
/// so no decoding is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNameByte = (byte: number): boolean => /[a-z0-9-]/.test(String.fromCharCode(byte));
/// ```
fn is_name_byte(byte: u8) -> bool {
    // `b'-'` is the byte value of the character `-` (the same number as `'-'.charCodeAt(0)` in TS).
    return byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
}

/// What:
/// `fn long_flags_named_in(manual: &str) -> Vec<&str>` collects every `--name` the manual mentions,
/// once each,
/// with the two dashes,
/// borrowed from that text.
/// `Vec<&str>` is an owned list of borrowed texts (the sibling `Vec<String>` would own each name).
/// Why:
/// A long flag is known to the shadow when the manual names it anywhere:
/// the inverted flags such as `--ignore` and `--no-column` appear in a paragraph,
/// not as an option heading of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longFlagsNamedIn = (manual: string): string[] => [...new Set(manual.match(/(?<![\w-])--[a-z0-9][a-z0-9-]*/g) ?? [])];
/// ```
fn long_flags_named_in(manual: &str) -> Vec<&str> {
    let bytes: &[u8] = manual.as_bytes();
    let mut names: Vec<&str> = Vec::new();
    let mut index: usize = 0;
    while index + 2 < bytes.len() {
        // A name starts at two dashes whose first one does not continue a word, so the dash of `-e` starts none.
        let starts_a_name: bool = bytes[index] == b'-'
            && bytes[index + 1] == b'-'
            && (index == 0 || !is_name_byte(bytes[index - 1]));
        if !starts_a_name {
            index += 1;
            continue;
        }
        let mut end: usize = index + 2;
        while end < bytes.len() && is_name_byte(bytes[end]) {
            end += 1;
        }
        // The bare `--` separator of a command line names nothing.
        if end > index + 2 {
            // Only a name the list does not hold yet is added, so each appears once.
            let name: &str = &manual[index..end];
            if !names.contains(&name) {
                names.push(name);
            }
        }
        index = end;
    }
    return names;
}

/// What:
/// `fn documented_synopses(manual: &str) -> Vec<&str>` collects the option synopsis that follows each
/// `.TP` heading of the manual.
/// Why:
/// The synopsis is where the manual says whether a flag takes a value:
/// `--glob=GLOB` has one and `--hidden` has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function documentedSynopses(manual: string): string[] { /* the line after each .TP marker */ }
/// ```
fn documented_synopses(manual: &str) -> Vec<&str> {
    let lines: Vec<&str> = manual.lines().collect();
    let mut synopses: Vec<&str> = Vec::new();
    let mut index: usize = 0;
    while index < lines.len() {
        let marker: &str = lines[index].trim();
        if marker == ".TP" || marker.starts_with(".TP ") {
            let mut next: usize = index + 1;
            while next < lines.len() && lines[next].trim().is_empty() {
                next += 1;
            }
            if next < lines.len() {
                synopses.push(lines[next].trim());
            }
            index = next;
        }
        index += 1;
    }
    return synopses;
}

/// What:
/// `fn before_value(part: &str) -> &str` cuts one synopsis piece at its `=`,
/// keeping the flag name.
/// Why:
/// `--glob=GLOB` and `--glob` have to be compared with the list the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beforeValue = (part: string): string => part.split('=')[0];
/// ```
fn before_value(part: &str) -> &str {
    // `if let Some((name, _)) = ...` runs the block only when the piece holds an `=`.
    if let Some((name, _)) = part.split_once('=') {
        return name;
    }
    return part;
}

/// What:
/// `fn real_ripgrep() -> Option<PathBuf>` finds the first `rg` on PATH that is not a shadow.
/// Why:
/// The test suite runs with the repository's shadow links first on PATH,
/// and the identity check inside `find_in_path` skips them without starting them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realRipgrep = (): string | undefined => findInPath('rg', process.env.PATH ?? '', '');
/// ```
fn real_ripgrep() -> Option<PathBuf> {
    // `env::var("PATH").unwrap_or_default()` reads PATH, or the empty text when it is unset.
    let path_variable: String = env::var("PATH").unwrap_or_default();
    // `Path::new("")` is an empty path, which matches no candidate, so nothing is skipped by path.
    return find_in_path("rg", &path_variable, Path::new(""));
}

/// What:
/// `fn manual_or_fail() -> String` runs the real ripgrep for its own manual,
/// and fails the test with a sentence that names the repair when no ripgrep is installed
/// or it cannot write the manual.
/// Why:
/// The three checks below have no anchor without that text,
/// and a check whose anchor is missing must fail rather than pass,
/// or a machine without ripgrep reports a vocabulary nothing compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manualOrFail(): string { const rg = realRipgrep(); if (!rg) throw new Error('...install ripgrep...'); ... }
/// ```
fn manual_or_fail() -> String {
    // The sentence every failure carries: what the test needs, and the two ways to give it one.
    const NO_RIPGREP: &str = "this test holds the shadow's ripgrep flag lists against ripgrep's own manual, which only a real ripgrep on PATH writes with `rg --generate man`; none was found. Install ripgrep (the distribution package supplies `rg` on PATH, or `chromapm install` links one where it installs the tool itself), or run the suite where one is installed";
    let program: Option<PathBuf> = real_ripgrep();
    if program.is_none() {
        // What:     `panic!` stops the test and prints the sentence as the failure.
        // Why:      The suite has to say that this check did not run, in words a person can act on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(NO_RIPGREP);
        // ```
        panic!("{NO_RIPGREP}");
    }
    let started: Result<Output, std::io::Error> = Command::new(program.unwrap_or_default())
        .arg("--generate")
        .arg("man")
        .output();
    // `match` splits the two cases of a `Result` (Rust's `either`); `Err(error)` is the failure case.
    let output: Output = match started {
        Ok(output) => output,
        Err(error) => {
            panic!("{NO_RIPGREP}; ripgrep could not be started for `rg --generate man`: {error}")
        }
    };
    if !output.status.success() {
        panic!(
            "{NO_RIPGREP}; `rg --generate man` exited with {:?}",
            output.status.code()
        );
    }
    // `.to_string()` makes an owned copy of the borrowed text the lossy conversion hands back.
    return String::from_utf8_lossy(&output.stdout).to_string();
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps every narrower list inside the known one', () => { ... });
/// ```
#[test]
fn every_narrower_flag_list_lies_inside_the_known_one() {
    for name in VALUE_LONG_FLAGS {
        assert!(
            is_known_long_flag(name),
            "{name} takes a value but is not in the known long flags"
        );
    }
    for name in WIDE_LONG_FLAGS {
        assert!(
            is_known_long_flag(name),
            "{name} widens a walk but is not in the known long flags"
        );
    }
    for name in INFORMATIONAL_LONG_FLAGS {
        assert!(
            is_known_long_flag(name),
            "{name} only prints but is not in the known long flags"
        );
    }
    for name in STDIN_VALUE_LONG_FLAGS {
        assert!(
            long_flag_takes_value(name),
            "{name} reads a file from the pipe but does not take a value"
        );
    }
    for name in PATH_LIST_LONG_FLAGS {
        assert!(
            STDIN_VALUE_LONG_FLAGS.contains(name),
            "{name} lists paths in a file but its `-` value is not read as the pipe"
        );
    }
    for letter in VALUE_SHORT_LETTERS.chars() {
        assert!(
            is_known_short_letter(letter),
            "-{letter} takes a value but is not a known letter"
        );
    }
    for letter in WIDE_SHORT_LETTERS.chars() {
        assert!(
            is_known_short_letter(letter),
            "-{letter} widens a walk but is not a known letter"
        );
    }
    for letter in STDIN_VALUE_SHORT_LETTERS.chars() {
        assert!(
            short_letter_takes_value(letter),
            "-{letter} reads a file from the pipe but does not take a value"
        );
    }
}

/// Every long flag ripgrep's manual names must be known,
/// or a command line holding it would make both refusals step aside,
/// and every flag the list holds must be one the manual names.
/// The manual is read from the installed ripgrep,
/// and no ripgrep on `PATH` fails this test.
#[test]
fn ripgreps_manual_and_the_known_long_flags_name_the_same_flags() {
    let manual: String = unescape(&manual_or_fail());

    let named: Vec<&str> = long_flags_named_in(&manual);
    for &name in &named {
        if name == OTHER_TOOLS_FLAG {
            continue;
        }
        assert!(
            is_known_long_flag(name),
            "{name} is named in ripgrep's own manual but not in the known long flags"
        );
    }
    let mut unnamed: Vec<&str> = Vec::new();
    for &name in KNOWN_LONG_FLAGS {
        let mut written: bool = false;
        for &candidate in &named {
            if candidate == name {
                written = true;
            }
        }
        if !written {
            unnamed.push(name);
        }
    }
    assert!(
        unnamed.is_empty(),
        "the known long flags hold names ripgrep's manual never writes: {unnamed:?}"
    );
}

/// The manual says which long flags take a value and which take none,
/// and the list must agree both ways:
/// a missing value flag miscounts search paths,
/// and a value flag that takes none swallows the pattern.
/// The manual is read from the installed ripgrep,
/// and no ripgrep on `PATH` fails this test.
#[test]
fn ripgreps_manual_and_the_value_list_agree_on_which_long_flags_take_a_value() {
    let manual: String = unescape(&manual_or_fail());

    // The manual's own answer, read off its option synopses: the flags that write a value, and the rest.
    let mut documented_value_flags: Vec<&str> = Vec::new();
    let mut documented_switches: Vec<&str> = Vec::new();
    for synopsis in documented_synopses(&manual) {
        for part in synopsis.split(", ") {
            if !part.starts_with("--") {
                continue;
            }
            let name: &str = before_value(part);
            if part.contains('=') && !documented_value_flags.contains(&name) {
                documented_value_flags.push(name);
            } else if !part.contains('=') && !documented_switches.contains(&name) {
                documented_switches.push(name);
            }
        }
    }

    for &name in &documented_value_flags {
        assert!(
            long_flag_takes_value(name),
            "{name} takes a value in ripgrep's manual but not in the value list"
        );
    }
    for &name in &documented_switches {
        assert!(
            !long_flag_takes_value(name),
            "{name} takes no value in ripgrep's manual but is in the value list"
        );
    }
    let mut unshown: Vec<&str> = Vec::new();
    for &name in VALUE_LONG_FLAGS {
        let mut shown: bool = false;
        for &candidate in &documented_value_flags {
            if candidate == name {
                shown = true;
            }
        }
        if !shown {
            unshown.push(name);
        }
    }
    assert_eq!(
        unshown, PROSE_ONLY_VALUE_FLAGS,
        "the value list and ripgrep's manual disagree on which flags take a value"
    );
}

/// The same two directions for the one-letter flags.
/// The manual is read from the installed ripgrep,
/// and no ripgrep on `PATH` fails this test.
#[test]
fn ripgreps_manual_and_the_letter_lists_agree_on_every_one_letter_flag() {
    let manual: String = unescape(&manual_or_fail());

    let mut documented_value_letters: Vec<char> = Vec::new();
    let mut seen: usize = 0;
    for synopsis in documented_synopses(&manual) {
        for part in synopsis.split(", ") {
            if !part.starts_with('-') || part.starts_with("--") {
                continue;
            }
            // The letter is the second character of the piece; `chars().nth(1)` reads it as an `Option`.
            let shown: Option<char> = part.chars().nth(1);
            if shown.is_none() {
                continue;
            }
            let letter: char = shown.unwrap_or('-');
            seen += 1;
            assert!(
                is_known_short_letter(letter),
                "-{letter} is named in ripgrep's own manual but not in the known letters"
            );
            let writes_a_value: bool = part.contains(' ');
            assert_eq!(
                short_letter_takes_value(letter),
                writes_a_value,
                "-{letter} and ripgrep's manual disagree on whether it takes a value"
            );
            if writes_a_value {
                documented_value_letters.push(letter);
            }
        }
    }
    let mut unshown: Vec<char> = Vec::new();
    for letter in VALUE_SHORT_LETTERS.chars() {
        if !documented_value_letters.contains(&letter) {
            unshown.push(letter);
        }
    }
    assert!(
        unshown.is_empty(),
        "the value letters hold letters ripgrep's manual writes no value for: {unshown:?}"
    );
    assert!(
        seen >= KNOWN_SHORT_LETTERS.chars().count(),
        "the manual showed {seen} one-letter flags, fewer than the known letters hold"
    );
}

/// The three families cover every widening long flag,
/// each name is one ripgrep has,
/// and each clearing flag is the inverse of a widening one.
/// Why:
/// The walk reader asks the change functions rather than the union list,
/// so a flag added to a family without its change function would be silently ignored.
#[test]
fn the_widening_and_clearing_flags_cover_each_other() {
    use super::{
        CLEARING_LONG_FLAGS,
        HIDDEN_LONG_FLAGS,
        IGNORE_LONG_FLAGS,
        WIDE_LONG_FLAGS,
        is_clearing_long_flag,
        is_unrestricted_long_flag,
        long_flag_hidden_change,
        long_flag_ignore_change,
    };

    for name in HIDDEN_LONG_FLAGS {
        assert!(
            long_flag_hidden_change(name).is_some(),
            "{name} widens the hidden switch but has no change"
        );
    }
    for name in IGNORE_LONG_FLAGS {
        assert!(
            long_flag_ignore_change(name).is_some(),
            "{name} widens an ignore switch but has no change"
        );
    }
    for name in WIDE_LONG_FLAGS {
        if *name == "--unrestricted" {
            assert!(is_unrestricted_long_flag(name), "{name} is not counted");
            continue;
        }
        assert!(
            long_flag_hidden_change(name).is_some() || long_flag_ignore_change(name).is_some(),
            "{name} widens a walk but no change function knows it"
        );
    }
    for name in CLEARING_LONG_FLAGS {
        assert!(is_clearing_long_flag(name), "{name} is not in its own list");
        assert!(
            is_known_long_flag(name),
            "{name} clears a widening flag but is not a known long flag"
        );
        if *name == "--no-hidden" {
            assert_eq!(long_flag_hidden_change(name), Some(false), "{name}");
            continue;
        }
        assert!(
            long_flag_ignore_change(name).is_some(),
            "{name} clears an ignore switch but has no change"
        );
    }
}
