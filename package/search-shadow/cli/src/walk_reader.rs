//! What:
//! The reader of one ripgrep invocation:
//! which words ripgrep parses at all (`words_ripgrep_reads`),
//! and what those words say about the walk
//! (`describe_walk`,
//! and the record `WalkDescription` it answers with):
//! which parts of the walk a flag left wide,
//! how many search paths the invocation names,
//! whether the short flag `-r` (ripgrep's `--replace`) appears,
//! whether `--files` lists files instead of searching,
//! whether `-` is named where ripgrep reads an input of its own,
//! and whether a word could not be placed at all.
//! Why:
//! Every ripgrep refusal reads this one description,
//! so no two of them can disagree about what one command line says.
//!
//! The words a configuration file adds are in front of the command line's (`words_ripgrep_reads`),
//! and a file that cannot be read adds none:
//! ripgrep itself warns about such a file and searches with the command line alone,
//! so every refusal still decides on the words a person typed.
//! Only a pipe,
//! a socket or a device holding the file's words leaves the reading short,
//! and the two decisions that a word of it could turn (`-r` and how many search paths are named)
//! then decline (`rg_refusal.rs`).
//!
//! A flag the shadow does not know (`rg_flags.rs`) is a word no refusal decides on.
//! Such a flag may take the next word as its value,
//! so the count of search paths is a guess,
//! and a guess would either refuse a search that runs or let a full walk through.
//! Every refusal therefore declines and the real ripgrep decides:
//! a refused search costs the search,
//! while a passed search costs one walk at the lowest disk priority.
//! The flag lists are complete for ripgrep 16.0.0,
//! the long flag names in `rg_flags_the_long_flags.rs` and the short letters in `rg_flags.rs`,
//! and a test holds them against the installed ripgrep's own manual.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // walk-reader.ts
//! export type WalkDescription = { widened: boolean; widenedParts: WalkPart[]; informational: boolean; pathCount: number; shortReplace: boolean; filesMode: boolean; stdinMarkerNamed: boolean; unknownFlagSeen: boolean; pathsFromAFlag: boolean };
//! export function wordsRipgrepReads(args: string[], configuration: RipgrepConfig): string[] | undefined;
//! export function describeWalk(words: string[]): WalkDescription;
//! ```

/// What:
/// Imports the parts of the walk and the two readers of the switch array this file writes:
/// the slot of one ignore source,
/// and the derivation from the switches to the wide parts.
/// Why:
/// `WalkDescription` answers with those parts,
/// and the switches this file keeps are only meaningful through that layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WalkPart, ignoreSlot, widenedPartsOf } from './walk-part.ts';
/// ```
use crate::walk_part::{
    WalkPart,
    ignore_slot,
    widened_parts_of,
};

/// What:
/// Imports the record of ripgrep's configuration file,
/// whose case says whether the file was read.
/// Why:
/// The words ripgrep parses are that file's own words in front of the command line's,
/// and a file the shadow could not read is an answer of its own rather than a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RipgrepConfig } from './rg-config.ts';
/// ```
use crate::rg_config::RipgrepConfig;

/// What:
/// The next `use` imports the questions the flag lists answer:
/// whether a long flag or a short letter is one ripgrep's manual names at all,
/// whether it takes a value,
/// whether it widens a walk,
/// whether it only prints,
/// and whether it reads its file from standard input when the value is `-`.
/// Why:
/// The long flag names live in `rg_flags_the_long_flags.rs`,
/// the short letters and the questions in `rg_flags.rs`,
/// and this file only asks about the words it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKnownLongFlag, longFlagTakesValue, longFlagWidensWalk, longFlagOnlyPrints, longFlagReadsStdin } from './rg-flags.ts';
/// ```
use crate::rg_flags::{
    IgnoreChange,
    IgnoreSource,
    is_known_long_flag,
    is_known_short_letter,
    is_unrestricted_long_flag,
    long_flag_hidden_change,
    long_flag_ignore_change,
    long_flag_lists_paths,
    long_flag_only_prints,
    long_flag_reads_stdin,
    long_flag_takes_value,
    short_letter_reads_stdin,
    short_letter_takes_value,
    short_letter_widens_walk,
};

/// What:
/// `pub struct WalkDescription { ... }` declares a record type with nine public fields (like a TS `type`).
/// `usize` is the unsigned integer wide enough to count items on this machine
/// (the siblings are `u32` / `u64` / `i32`).
/// `#[derive(Debug, PartialEq)]` is an attribute that asks the compiler to generate printing and `==`
/// comparison for the type.
/// Why:
/// The tests compare whole descriptions with `==`.
/// It is `usize` and not `u32` because a count of arguments is what `Vec::len()` returns,
/// so no casts are needed.
/// Gotcha:
/// The derive attribute is generated code,
/// and it is the one place this file uses a macro-like feature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkDescription = { widened: boolean; widenedParts: WalkPart[]; informational: boolean; pathCount: number; shortReplace: boolean; filesMode: boolean; stdinMarkerNamed: boolean; unknownFlagSeen: boolean; pathsFromAFlag: boolean };
/// ```
#[derive(Debug, PartialEq)]
pub struct WalkDescription {
    /// Whether a flag asked for hidden or ignored files,
    /// as the last of the flags that widen and clear that
    /// leave it:
    /// `rg --hidden --no-hidden needle` reads no hidden file,
    /// so this answer is false there.
    /// It is true exactly when `widened_parts` holds a part.
    pub widened: bool,
    /// Which parts of the walk are wide,
    /// in the order `widened_parts_of` writes them.
    /// `Vec<WalkPart>` owns the list,
    /// the sibling of a borrowed `&[WalkPart]` view.
    /// Why the list and not only `widened`:
    /// a later flag narrows one part and must leave the others alone,
    /// so a test can compare part by part with the files the real ripgrep printed.
    pub widened_parts: Vec<WalkPart>,
    /// Whether the invocation only prints information (help / version / lists).
    pub informational: bool,
    /// How many search paths the invocation names.
    pub path_count: usize,
    /// Whether the short flag `-r` (ripgrep's `--replace`) appears as a flag,
    /// alone or inside a cluster.
    pub short_replace: bool,
    /// Whether `--files` is given,
    /// which lists files instead of searching,
    /// so no input is read and no pattern is taken.
    pub files_mode: bool,
    /// Whether ripgrep's standard-input marker `-` is named where ripgrep reads an own input:
    /// as a search path (`rg PATTERN -`),
    /// or as the value of a flag that reads its file from the pipe (`--file=-` reads the patterns,
    /// `--in -` reads the search paths).
    /// The pipe refusal does not apply there,
    /// because the pipe is read.
    pub stdin_marker_named: bool,
    /// Whether the argument list holds a word this file cannot place:
    /// a long flag outside ripgrep's own manual,
    /// or a short letter ripgrep does not have.
    /// Neither refusal may then decide,
    /// because the value of such a flag may be the next word,
    /// so no count of search paths can be trusted.
    pub unknown_flag_seen: bool,
    /// Whether a file named with `--in` or `--in0` lists the search paths to run over.
    /// Those paths are search paths although no word of the command line names one,
    /// so a pipe beside them is dropped and a wide run beside them is bounded.
    pub paths_from_a_flag: bool,
}

/// What:
/// `fn long_flag_name(token: &str) -> &str` declares a private function that takes a borrowed text slice and
/// returns a borrowed slice of it (the same text cut at the first `=`).
/// Why:
/// `--glob=*.ts` and `--glob` must both be recognized as `--glob`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longFlagName(token: string): string { return token.split('=')[0]; }
/// ```
fn long_flag_name(token: &str) -> &str {
    // What:     `if let Some((before, _)) = token.split_once('=')` runs the block only when the text contains `=`.
    // `split_once` returns an `Option` of a pair; `Some((before, _))` unwraps it, naming the left piece
    // `before` and discarding the right one with `_`.
    // Why:      Keep only the flag name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = token.indexOf('=');
    // if (index !== -1) return token.slice(0, index);
    // ```
    if let Some((before, _)) = token.split_once('=') {
        return before;
    }
    return token;
}

/// What:
/// `fn is_stdin_marker(path: &str) -> bool` declares a private function that recognizes ripgrep's explicit
/// "read standard input" path.
/// Why:
/// It is passed by name to the iterator over the positional arguments,
/// so the marker is defined once beside the code that looks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isStdinMarker = (path: string): boolean => path === '-';
/// ```
fn is_stdin_marker(path: &str) -> bool {
    return path == "-";
}

/// What:
/// `fn inline_value(token: &str) -> Option<&str>` declares a private function that returns the borrowed text
/// after a word's first `=`,
/// or nothing when the word holds no `=`.
/// `Option<&str>` is Rust's "a text or nothing" (the TS `string | undefined`).
/// Why:
/// `--file=-` states its value inside the word while `--file -` states it in the next one,
/// and both spellings have to be read for the same question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inlineValue(token: string): string | undefined {
/// const index = token.indexOf('=');
/// return index === -1 ? undefined : token.slice(index + 1);
/// }
/// ```
fn inline_value(token: &str) -> Option<&str> {
    // `if let Some((_, value)) = ...` runs the block only when the word holds an `=`, naming the text after it.
    if let Some((_, value)) = token.split_once('=') {
        return Some(value);
    }
    return None;
}

/// What:
/// `fn cluster_value_is_stdin_marker(letters: &[char], position: usize) -> bool` declares a private function that
/// answers whether a one-letter flag's value,
/// spelled inside the same word,
/// is exactly `-`,
/// written either as `-f-` or as `-f=-`.
/// `&[char]` is a borrowed read-only list of characters and `usize` the unsigned index type.
/// Why:
/// `-f-` reads the patterns from the pipe,
/// exactly as `-f -` does,
/// and so does `-f=-`,
/// because ripgrep treats a `=` after a one-letter flag as the start of its value
/// (`rg -f=- a.txt` searched `a.txt` for the pipe's patterns).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clusterValueIsStdinMarker(letters: string[], position: number): boolean {
/// if (letters.length === position + 2) return letters[position + 1] === '-';
/// return letters.length === position + 3 && letters[position + 1] === '=' && letters[position + 2] === '-';
/// }
/// ```
fn cluster_value_is_stdin_marker(
    letters: &[char],
    position: usize,
) -> bool {
    // The plain form: the letter is followed by the marker and the word ends there.
    if letters.len() == position + 2 {
        return letters[position + 1] == '-';
    }
    // The `=` form: ripgrep strips one `=` after a one-letter flag, so the value is the marker again.
    if letters.len() == position + 3 {
        return letters[position + 1] == '=' && letters[position + 2] == '-';
    }
    return false;
}

/// What:
/// `fn apply_ignore_change(respects_ignore: &mut [bool; 6], change: IgnoreChange)` writes one flag's effect on the
/// ignore switches.
/// `&mut [bool; 6]` is a borrowed,
/// writable view of the six-element array of switches (the sibling `[bool; 6]` owns it).
/// Why:
/// `--no-ignore` and `--ignore` turn five sources at once while keeping `--ignore-file`'s own switch,
/// and this is the one place that difference is applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyIgnoreChange(respectsIgnore: boolean[], change: IgnoreChange): void {
/// if (change.kind === 'one') { respectsIgnore[ignoreSlot(change.source)] = change.respected; return; }
/// for (const source of ['dot', 'exclude', 'global', 'parent', 'vcs']) respectsIgnore[ignoreSlot(source)] = change.respected;
/// }
/// ```
fn apply_ignore_change(
    respects_ignore: &mut [bool; 6],
    change: IgnoreChange,
) {
    // `change` is one of the two shapes `IgnoreChange` declares; `match` names both.
    match change {
        IgnoreChange::One(source, respected) => {
            respects_ignore[ignore_slot(source)] = respected;
        }
        IgnoreChange::EverySourceButFiles(respected) => {
            // What:     `[IgnoreSource::Dot, ...]` is a fixed list of the five sources `--no-ignore` covers.
            // Why:      `--no-ignore-files` is not one of them, because `--ignore-file` names its files explicitly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const source of ['dot', 'exclude', 'global', 'parent', 'vcs']) respectsIgnore[ignoreSlot(source)] = respected;
            // ```
            for source in [
                IgnoreSource::Dot,
                IgnoreSource::Exclude,
                IgnoreSource::Global,
                IgnoreSource::Parent,
                IgnoreSource::Vcs,
            ] {
                respects_ignore[ignore_slot(source)] = respected;
            }
        }
    }
}

/// What:
/// `fn apply_unrestricted_step(hidden: &mut bool, respects_ignore: &mut [bool; 6], count: &mut usize)` records the next
/// `-u` / `--unrestricted` use.
/// `&mut bool` and `&mut usize` are borrowed,
/// writable views of one switch and one count.
/// Why:
/// ripgrep's manual makes the first use `--no-ignore` and says later uses have further effects:
/// the second one also searches hidden files (measured:
/// `rg -u --ignore -u needle` printed hidden and ignored files,
/// while `rg -u --ignore needle` printed neither).
/// A third use adds `--binary`,
/// which does not widen the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyUnrestrictedStep(hidden: boolean[], respectsIgnore: boolean[], count: number[]): void {
/// count[0] += 1;
/// if (count[0] === 1) for (const source of ['dot', 'exclude', 'global', 'parent', 'vcs']) respectsIgnore[ignoreSlot(source)] = false;
/// if (count[0] === 2) hidden[0] = true;
/// }
/// ```
fn apply_unrestricted_step(
    hidden: &mut bool,
    respects_ignore: &mut [bool; 6],
    count: &mut usize,
) {
    // `*count += 1` writes through the borrowed number, because the caller keeps the count.
    *count += 1;
    if *count == 1 {
        for source in [
            IgnoreSource::Dot,
            IgnoreSource::Exclude,
            IgnoreSource::Global,
            IgnoreSource::Parent,
            IgnoreSource::Vcs,
        ] {
            respects_ignore[ignore_slot(source)] = false;
        }
    }
    if *count == 2 {
        // `*hidden = true` writes through the borrowed switch.
        *hidden = true;
    }
}

/// What:
/// `pub fn describe_walk(arguments: &[String]) -> WalkDescription` declares a public function.
/// `&[String]` is a borrowed read-only view of a list of owned texts
/// (the siblings are `Vec<String>`,
/// which owns the list,
/// and `&[&str]`,
/// which views borrowed texts).
/// Why:
/// It reads rg's argument grammar just enough to know whether a flag widens the walk,
/// how many search paths are named,
/// and whether one of them is the explicit standard-input marker `-`.
/// It takes `&[String]` and not `Vec<String>` because it only reads and the caller keeps the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function describeWalk(args: readonly string[]): WalkDescription { ... }
/// ```
pub fn describe_walk(arguments: &[String]) -> WalkDescription {
    // What:     `let mut hidden = false;` creates a variable that CAN be reassigned (`mut`); plain `let` is like
    // `const`. The same applies to the variables that follow.
    // Why:      The loop below records one switch per part of the walk, so the last flag for a part wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hidden = false;
    // const respectsIgnore = [true, true, true, true, true, true];
    // let unrestrictedCount = 0;
    // ```
    let mut hidden: bool = false;
    // One switch per `IgnoreSource`: dot, exclude, files, global, parent, vcs, in that order; true means respected.
    let mut respects_ignore: [bool; 6] = [true; 6];
    let mut unrestricted_count: usize = 0;
    let mut informational: bool = false;
    let mut pattern_from_flag: bool = false;
    let mut files_mode: bool = false;
    let mut ignore_file_named: bool = false;
    let mut short_replace: bool = false;
    let mut unknown_flag_seen: bool = false;
    let mut stdin_marker_named: bool = false;
    let mut paths_from_a_flag: bool = false;
    let mut positionals: Vec<String> = Vec::new();
    let mut after_double_dash: bool = false;
    let mut index: usize = 0;

    // What:     `while index < arguments.len()` loops while the position is inside the list.
    // Why:      A manual index lets the loop skip the value that follows a flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < args.length) {
    // ```
    while index < arguments.len() {
        // What:     `let token: &String = &arguments[index];` borrows (`&`) the element at `index` without copying it.
        // Why:      Look at the argument without taking it from the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const token = args[index];
        // ```
        let token: &String = &arguments[index];
        index += 1;

        // After `--` everything is a positional argument.
        if after_double_dash {
            positionals.push(token.clone());
            continue;
        }
        if token == "--" {
            after_double_dash = true;
            continue;
        }

        if token.starts_with("--") {
            // `long_flag_name(token)` borrows `token` as text and returns the flag name without any `=value`.
            let name: &str = long_flag_name(token);
            let has_inline_value: bool = token.contains('=');

            // What:     `long_flag_hidden_change(name)` and `long_flag_ignore_change(name)` say which switch this flag turns
            // and which way; `is_unrestricted_long_flag(name)` counts `--unrestricted`.
            // Why:      Record each switch at the flag's position, so a later flag for the same part narrows it again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const hiddenChange = longFlagHiddenChange(name);
            // if (hiddenChange !== undefined) hidden = hiddenChange;
            // const ignoreChange = longFlagIgnoreChange(name);
            // if (ignoreChange) applyIgnoreChange(ignoreChange);
            // if (isUnrestrictedLongFlag(name)) applyUnrestrictedStep();
            // ```
            let hidden_change: Option<bool> = long_flag_hidden_change(name);
            if let Some(changes_to) = hidden_change {
                hidden = changes_to;
            }
            let ignore_change: Option<IgnoreChange> = long_flag_ignore_change(name);
            if let Some(change) = ignore_change {
                apply_ignore_change(&mut respects_ignore, change);
            }
            if is_unrestricted_long_flag(name) {
                apply_unrestricted_step(&mut hidden, &mut respects_ignore, &mut unrestricted_count);
            }
            if long_flag_only_prints(name) {
                informational = true;
            }
            if name == "--regexp" || name == "--file" {
                pattern_from_flag = true;
            }
            if name == "--files" {
                files_mode = true;
            }
            // What:     `name == "--ignore-file"` records that this command line gives the `files` source a rule file
            // to govern.
            // Why:      With none, `--no-ignore-files` narrows nothing, because ripgrep adds only the files such a flag
            // names (`hiargs.rs`: `if !no_ignore_files { for path in ignore_file { builder.add_ignore(path) } }`),
            // so the reader must not call that source wide and must not refuse `rg --no-ignore-files needle`.
            if name == "--ignore-file" {
                ignore_file_named = true;
            }
            // A flag the shadow cannot place may take the next word as its value, so no count of search paths
            // can be trusted and both refusals decline to decide (`rg_refusal`). The next word is read on its own.
            if !is_known_long_flag(name) {
                unknown_flag_seen = true;
                continue;
            }
            // `--file=-`, `--in -` and `--in0=-` name a file that is ripgrep's standard input.
            if long_flag_reads_stdin(name) {
                // `inline_value(token)` is the text after the `=` of `--file=-`; the `map` call reads the next
                // argument as text for the `--file -` spelling.
                let value: Option<&str> = if has_inline_value {
                    inline_value(token)
                } else {
                    arguments.get(index).map(String::as_str)
                };
                if value == Some("-") {
                    stdin_marker_named = true;
                } else if value.is_some() && long_flag_lists_paths(name) {
                    // That file lists the paths to search, so search paths are named without a word naming one.
                    paths_from_a_flag = true;
                }
            }
            // A flag that takes a value without `=` consumes the next argument too.
            if long_flag_takes_value(name) && !has_inline_value {
                index += 1;
            }
            continue;
        }

        if token.starts_with('-') && token.len() > 1 {
            // What:     `token.chars().skip(1).collect()` walks the characters, skips the leading `-`, and gathers
            // the rest into a `Vec<char>` (an owned growable list of characters). The `: Vec<char>`
            // annotation names the result type; `collect()` needs it to know what to build.
            // Why:      A short cluster like `-uA3` is a run of one-letter flags.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const letters: string[] = [...token].slice(1);
            // ```
            let letters: Vec<char> = token.chars().skip(1).collect();
            let mut position: usize = 0;
            while position < letters.len() {
                let letter: char = letters[position];
                if short_letter_widens_walk(letter) {
                    // The dot letter searches hidden files; `u` widens the ignore switches and reaches hidden on the
                    // second use, so the letters are read in the order they stand.
                    if letter == '.' {
                        hidden = true;
                    }
                    if letter == 'u' {
                        apply_unrestricted_step(
                            &mut hidden,
                            &mut respects_ignore,
                            &mut unrestricted_count,
                        );
                    }
                }
                if letter == 'h' || letter == 'V' {
                    informational = true;
                }
                if letter == 'e' || letter == 'f' {
                    pattern_from_flag = true;
                }
                // `-r` takes the rest of its cluster as its value, so `-rl` replaces matches with `l`.
                if letter == 'r' {
                    short_replace = true;
                }
                // A letter ripgrep does not have may take the rest of this word as its value, so the rest is not
                // read as flags and no count of search paths can be trusted (`rg_refusal`).
                if !is_known_short_letter(letter) {
                    unknown_flag_seen = true;
                    break;
                }
                if short_letter_takes_value(letter) {
                    // The value is the rest of this token, or the next argument when this letter ends the token.
                    if position + 1 == letters.len() {
                        // `-f -` reads the patterns from the pipe, so the pipe is ripgrep's own input there.
                        if short_letter_reads_stdin(letter)
                            && arguments.get(index).map(String::as_str) == Some("-")
                        {
                            stdin_marker_named = true;
                        }
                        index += 1;
                    } else if short_letter_reads_stdin(letter)
                        && cluster_value_is_stdin_marker(&letters, position)
                    {
                        // `-f-` spells the same value inside the word itself.
                        stdin_marker_named = true;
                    }
                    break;
                }
                position += 1;
            }
            continue;
        }

        positionals.push(token.clone());
    }

    // With `--files`, or a pattern given by `-e` or `-f`, every positional is a path; otherwise the first is the pattern.
    let first_path_index: usize = if files_mode || pattern_from_flag {
        0
    } else {
        1
    };
    let path_count: usize = positionals.len().saturating_sub(first_path_index);
    // `-` anywhere a path may stand is ripgrep's "read standard input" too, so the pipe is not lost there.
    if positionals
        .iter()
        .skip(first_path_index)
        .map(String::as_str)
        .any(is_stdin_marker)
    {
        stdin_marker_named = true;
    }

    // What:     `WalkDescription { widened, informational, path_count, ... }` builds the record from the variables of the
    // same names (shorthand for `widened: widened`).
    // Why:      Hand the result to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { widened, widenedParts, informational, pathCount: pathCount, ... };
    // ```
    // What:     `widened_parts_of(hidden, &respects_ignore, ignore_file_named)` turns the switches into the list of wide
    // parts, and `&respects_ignore` lends the array read-only, because the function must not change a switch.
    // Why:      One answer feeds both fields below, so `widened` can never disagree with the list a test reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const widenedParts = widenedPartsOf(hidden, respectsIgnore, ignoreFileNamed);
    // return { widened: widenedParts.length > 0, widenedParts, informational, pathCount, ... };
    // ```
    let widened_parts: Vec<WalkPart> =
        widened_parts_of(hidden, &respects_ignore, ignore_file_named);
    return WalkDescription {
        // `widened` is true exactly when some part of the walk is wide.
        widened: !widened_parts.is_empty(),
        widened_parts,
        informational,
        path_count,
        short_replace,
        files_mode,
        stdin_marker_named,
        unknown_flag_seen,
        paths_from_a_flag,
    };
}

/// What:
/// `pub fn words_ripgrep_reads(arguments: &[String], configuration: &RipgrepConfig) -> Vec<String>` answers the
/// word list ripgrep parses for this run:
/// the configuration file's words in front of the command line's when the file was read,
/// and the command line's alone when it was not.
/// `Vec<String>` owns the list,
/// the sibling of a borrowed `&[String]` view.
/// Why:
/// One place builds the list the refusal describes the walk over,
/// and the test that holds the reader against the real tool's own runs asks for the same list,
/// so neither can drift from the other.
/// A file that cannot be read adds no word because ripgrep reads none from it
/// (measured with ripgrep 16.0.0:
/// a missing file,
/// a file this user may not read,
/// a directory,
/// and a file whose bytes are not text each leave ripgrep searching with the command line alone,
/// or stop it before it searches),
/// and a decision made on those words is exactly the run ripgrep makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsRipgrepReads(args: string[], configuration: RipgrepConfig): string[] {
/// if (configuration.kind === 'not-read') return [...args];
/// if (configuration.kind === 'words') return [...configuration.words, ...args];
/// return [...args];
/// }
/// ```
pub fn words_ripgrep_reads(
    arguments: &[String],
    configuration: &RipgrepConfig,
) -> Vec<String> {
    // `match` splits the record's four cases; `NotRead` means ripgrep parses the command line alone.
    return match configuration {
        RipgrepConfig::NotRead => arguments.to_vec(),
        // A path the shadow could not read adds no word: ripgrep warns about it and searches with the command line
        // alone, so the words below are the words ripgrep parses and every refusal decides on them.
        RipgrepConfig::Unreadable {
            ..
        } => arguments.to_vec(),
        // A pipe, a socket or a device holds words the shadow did not read, and the refusal decides what to do about
        // that through `RipgrepConfig::words_are_known`; the walk itself is still described over the command line.
        RipgrepConfig::WordsCannotBeKnown {
            ..
        } => arguments.to_vec(),
        // The file's words stand in front of the command line, in the order ripgrep prepends them.
        RipgrepConfig::Words {
            words,
            ..
        } => {
            let mut decision_words: Vec<String> = Vec::with_capacity(words.len() + arguments.len());
            decision_words.extend_from_slice(words);
            decision_words.extend_from_slice(arguments);
            decision_words
        }
    };
}
