//! What:
//! Holds the leading flags of `find` and `bfs` against the installed `bfs`'s own `bfs -help`,
//! which is the text that lists them.
//! Why:
//! The lists were written by hand,
//! and a value option missing from them let `bfs -S dfs / -name x` walk the whole filesystem (issue 6780),
//! because its value was read as the start point.
//! `bfs -help` is the vocabulary's owner,
//! so the installed `bfs` is what each list is held against,
//! and a run with no `bfs` on PATH says so and checks only the lists against each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // policy-find.unit.test.ts
//! describe('the leading flags of bfs', () => { it('are the ones bfs -help names', () => { ... }); });
//! ```

/// What:
/// Imports the three lists the parser reads.
/// A child module reads its parent's private items,
/// so the test iterates the very lists the parser reads,
/// not a copy.
/// Why:
/// The check goes both ways,
/// and only the parent holds the lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEADING_SWITCHES, LEADING_SEPARATE_VALUE_FLAGS, LEADING_GLUED_VALUE_FLAGS } from './policy-find.ts';
/// ```
use super::{
    LEADING_EITHER_VALUE_FLAGS,
    LEADING_GLUED_VALUE_FLAGS,
    LEADING_SEPARATE_VALUE_FLAGS,
    LEADING_SWITCHES,
};

/// What:
/// Imports `Command` (start a program) and `Output` (its result).
/// Why:
/// The test runs the installed `bfs` for its own help text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// `fn help_or_skip() -> Option<String>` runs `bfs -help` and returns its text,
/// or prints why it skipped and returns nothing.
/// `Option<String>` is `string | undefined` with an owned `String` (the sibling `&str` borrows).
/// Why:
/// A machine without `bfs` can still check the lists against each other;
/// the test that needs the help text says out loud that it skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helpOrSkip(): string | undefined {
///   const result = spawnSync('bfs', ['-help'], { encoding: 'utf8' });
///   if (result.error) { console.log('skipping: no bfs'); return undefined; }
///   return result.stdout;
/// }
/// ```
fn help_or_skip() -> Option<String> {
    // `Command::new("bfs").arg("-help").output()` starts the program and collects its output, as a `Result`.
    let started: Result<Output, std::io::Error> = Command::new("bfs").arg("-help").output();
    let output: Output = match started {
        Ok(found) => found,
        Err(error) => {
            println!("skipping: no bfs on PATH to give its own `-help` text: {error}");
            return None;
        }
    };
    if !output.status.success() {
        println!(
            "skipping: `bfs -help` exited with {:?}",
            output.status.code()
        );
        return None;
    }
    // `.to_string()` makes an owned copy of the borrowed, lossily decoded text.
    return Some(String::from_utf8_lossy(&output.stdout).to_string());
}

/// What:
/// `struct HelpFlags { ... }` holds the three shapes the help text lists:
/// the switches that take no value,
/// the flags whose value stands in the next word,
/// and the flags whose value is glued to the word.
/// Why:
/// The test compares each shape with its list in the parser,
/// so a new flag in the help text fails the test in the shape it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HelpFlags = { switches: string[]; separate: string[]; glued: string[] };
/// ```
#[derive(Debug, Default)]
struct HelpFlags {
    /// The entries written as a bare flag (`-H`,
    /// `-L`,
    /// ...).
    switches: Vec<String>,
    /// The entries written as a flag and a placeholder (`-f PATH`,
    /// `-S bfs|dfs|...`).
    separate: Vec<String>,
    /// The entries written with the placeholder glued on (`-ON`,
    /// `-jN`).
    glued: Vec<String>,
}

/// What:
/// `fn flags_of_help(text: &str) -> HelpFlags` reads the `Flags:` block of `bfs -help` and sorts each entry.
/// Why:
/// The block is the one place the installed bfs says which leading flags exist and which take a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flagsOfHelp(text: string): HelpFlags {
///   const result: HelpFlags = { switches: [], separate: [], glued: [] };
///   let inFlags = false;
///   for (const line of text.split('\n')) {
///     const trimmed = line.trim();
///     if (trimmed === 'Flags:') { inFlags = true; continue; }
///     if (inFlags && trimmed === 'Operators:') break;
///     if (!inFlags || !trimmed.startsWith('-')) continue;
///     const words = trimmed.split(/\s+/);
///     if (words.length > 1) result.separate.push(words[0]);
///     else if (words[0].length > 2) result.glued.push(words[0].slice(0, 2));
///     else result.switches.push(words[0]);
///   }
///   return result;
/// }
/// ```
fn flags_of_help(text: &str) -> HelpFlags {
    // `HelpFlags::default()` builds the record with every list empty (the `Default` trait's constructor).
    let mut flags: HelpFlags = HelpFlags::default();
    let mut in_flags: bool = false;
    // `.lines()` splits the help text into lines.
    for line in text.lines() {
        // `.trim()` removes the two leading spaces the help text indents each entry with.
        let trimmed: &str = line.trim();
        if trimmed == "Flags:" {
            in_flags = true;
            continue;
        }
        if in_flags && trimmed == "Operators:" {
            break;
        }
        if !in_flags {
            continue;
        }
        // `.split_whitespace()` yields the words of the entry, dropping repeated spaces.
        let mut words = trimmed.split_whitespace();
        // `words.next()` is `Some(word)` for a non-empty line and `None` for a blank one.
        let word: &str = match words.next() {
            Some(found) => found,
            None => continue,
        };
        if !word.starts_with('-') {
            continue;
        }
        if words.next().is_some() {
            // A second word is a placeholder, so this flag takes its value from the next command-line word.
            flags.separate.push(word.to_string());
            continue;
        }
        if word.len() > 2 {
            // `-ON` and `-jN`: the placeholder's letter is glued to the two-character flag.
            flags.glued.push(word[..2].to_string());
            continue;
        }
        flags.switches.push(word.to_string());
    }
    return flags;
}

/// The parser's three leading lists are exactly the three shapes `bfs -help` names.
#[test]
fn the_leading_flags_are_the_ones_bfs_help_names() {
    let text: String = match help_or_skip() {
        Some(found) => found,
        None => return,
    };
    let flags: HelpFlags = flags_of_help(&text);

    // `bfs -help` must have listed something in every shape, or the parse above read the wrong text.
    assert!(!flags.switches.is_empty(), "no switches in the help text");
    assert!(
        !flags.separate.is_empty(),
        "no value flags in the help text"
    );
    assert!(!flags.glued.is_empty(), "no glued flags in the help text");

    // The either-way flag is written in the separate form in the help; the glued form rests on a measured run.
    for name in LEADING_EITHER_VALUE_FLAGS {
        let mut found: bool = false;
        for entry in &flags.separate {
            if entry == name {
                found = true;
            }
        }
        assert!(
            found,
            "{name} is written as a separate value in the help, but the parser lists it as either-way"
        );
    }
    // The order the lists are written in is the parser's business; the manual's set is what must agree.
    assert_eq!(
        sorted(texts(LEADING_SWITCHES)),
        sorted(flags.switches),
        "the parser's leading switches and `bfs -help` disagree"
    );
    assert_eq!(
        sorted(texts(LEADING_SEPARATE_VALUE_FLAGS)),
        sorted(flags.separate),
        "the parser's separate-value flags and `bfs -help` disagree"
    );
    assert_eq!(
        sorted(texts(LEADING_GLUED_VALUE_FLAGS)),
        sorted(flags.glued),
        "the parser's glued-value flags and `bfs -help` disagree"
    );
}

/// What:
/// `fn texts(items: &[&str]) -> Vec<String>` turns a borrowed list of literals into an owned list for the comparison.
/// Why:
/// The parser's lists are `&[&str]` and the help text's entries are `String`,
/// so both sides need one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]): string[] => [...items];
/// ```
fn texts(items: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::new();
    for item in items {
        // `.to_string()` copies each borrowed literal into an owned `String`.
        owned.push((*item).to_string());
    }
    return owned;
}

/// What:
/// `fn sorted(mut items: Vec<String>) -> Vec<String>` sorts a list of names so two lists compare as sets.
/// `mut items` takes ownership and lets the function reorder the caller's list.
/// Why:
/// `bfs -help` writes the flags in its own order,
/// and only the names matter to the parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sorted = (items: string[]): string[] => [...items].sort();
/// ```
fn sorted(mut items: Vec<String>) -> Vec<String> {
    // `.sort()` orders the strings lexicographically in place.
    items.sort();
    return items;
}
