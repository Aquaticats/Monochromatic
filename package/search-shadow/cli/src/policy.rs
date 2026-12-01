//! What:
//! The rules that refuse three ripgrep invocations.
//! First is the short flag `-r` anywhere (including in clusters like `-rl`):
//! in ripgrep it means `--replace`,
//! not grep's "recursive".
//! Second is a pipe on standard input beside a named search path:
//! ripgrep reads the paths and never the pipe,
//! so the caller's lines are lost.
//! A `-` named where ripgrep reads one of its own inputs is not that case:
//! as a search path (`rg PATTERN -`),
//! or as the value of `-f` / `--file` / `--in` / `--in0`,
//! ripgrep reads the pipe itself.
//! Third is a repository-wide unrestricted walk:
//! a flag that includes hidden or ignored files (`--hidden` / `--no-ignore*` / `-u` / `-.`)
//! with no search path,
//! run from a repository root.
//! A later flag that turns the widening off again (`--no-hidden`, `--ignore`, `--ignore-vcs` and so on) is read the
//! way ripgrep reads it: the last flag for a part of the walk decides.
//! `--files` lists files and reads no standard input, so readable input beside it bounds nothing.
//! Why:
//! `rg -rl pattern` does not list files:
//! it replaces every match with the text `l` in the output,
//! silently.
//! And a wide walk reads hundreds of thousands of files
//! (`.git` / `.cache` / `.claude/worktrees` / `node_modules` / `target`)
//! and stalls the NVMe for every session on the machine.
//! Naming a path makes the walk bounded.
//!
//! A flag the shadow does not know (`rg_flags.rs`) is a word neither refusal decides on.
//! Such a flag may take the next word as its value,
//! so the count of search paths is a guess,
//! and a guess would either refuse a search that runs or let a full walk through.
//! Both refusals therefore decline and the real ripgrep decides:
//! a refused search costs the search,
//! while a passed search costs one walk at the lowest disk priority.
//! The lists are complete for ripgrep 16.0.0,
//! and a test holds them against the installed ripgrep's own manual.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // policy.ts
//! export function refusalFor(input: Invocation): string | undefined { ... }
//! ```

/// Imports `PathBuf`,
/// the owned path type,
/// for the working directory and home of an invocation.
use std::path::PathBuf;

/// Imports the escape-hatch variable name for the refusal message.
use crate::constants::ALLOW_WIDE_VARIABLE;

/// Imports the refusal rule for `find` and `bfs`.
use crate::policy_find::find_refusal;

/// What:
/// The next `use` imports the record of ripgrep's configuration file and the module that reads it:
/// the words such a file prepends to a command line,
/// or the answer that the file could not be read.
/// Why:
/// Those words are read before the command line's, so both refusals count them as ripgrep does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RipgrepConfig } from './rg-config.ts';
/// import * as ripgrepConfig from './rg-config.ts';
/// ```
use crate::rg_config;
use crate::rg_config::RipgrepConfig;

/// Imports the refusal rule for the `grep` family.
use crate::policy_grep::grep_refusal;

/// Imports the kind of standard input a tool would read.
use crate::stdin_kind::StdinKind;

/// What:
/// The next `use` imports the questions the flag lists answer:
/// whether a long flag or a short letter is one ripgrep's manual names at all,
/// whether it takes a value,
/// whether it widens a walk,
/// whether it only prints,
/// and whether it reads its file from standard input when the value is `-`.
/// Why:
/// The lists themselves live in `rg_flags.rs`,
/// one file for ripgrep's own vocabulary,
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
    /// Whether a flag asked for hidden or ignored files, as the last of the flags that widen and clear that
    /// leave it:
    /// `rg --hidden --no-hidden needle` reads no hidden file, so this answer is false there.
    /// It is true exactly when `widened_parts` holds a part.
    pub widened: bool,
    /// Which parts of the walk are wide, in the order `widened_parts_of` writes them.
    /// `Vec<WalkPart>` owns the list, the sibling of a borrowed `&[WalkPart]` view.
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
///   const index = token.indexOf('=');
///   return index === -1 ? undefined : token.slice(index + 1);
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
/// and so does `-f=-`, because ripgrep treats a `=` after a one-letter flag as the start of its value
/// (`rg -f=- a.txt` searched `a.txt` for the pipe's patterns).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clusterValueIsStdinMarker(letters: string[], position: number): boolean {
///   if (letters.length === position + 2) return letters[position + 1] === '-';
///   return letters.length === position + 3 && letters[position + 1] === '=' && letters[position + 2] === '-';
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
/// `fn ignore_slot(source: IgnoreSource) -> usize` answers which switch of the walk reader's six holds this ignore
/// source.
/// `usize` is the unsigned integer wide enough to index an array on this machine (the siblings are `u32` / `u64` /
/// `i32`).
/// Why:
/// The switches are one array so the last flag for a source can be written at the flag's position;
/// this function is the one place the order of that array is written down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreSlot = (source: IgnoreSource): number => ({ dot: 0, exclude: 1, files: 2, global: 3, parent: 4, vcs: 5 })[source];
/// ```
fn ignore_slot(source: IgnoreSource) -> usize {
    // `match source` splits the six cases of the enum, which is exhaustive: every case is named.
    return match source {
        IgnoreSource::Dot => 0,
        IgnoreSource::Exclude => 1,
        IgnoreSource::Files => 2,
        IgnoreSource::Global => 3,
        IgnoreSource::Parent => 4,
        IgnoreSource::Vcs => 5,
    };
}

/// What:
/// `fn apply_ignore_change(respects_ignore: &mut [bool; 6], change: IgnoreChange)` writes one flag's effect on the
/// ignore switches.
/// `&mut [bool; 6]` is a borrowed, writable view of the six-element array of switches (the sibling `[bool; 6]` owns it).
/// Why:
/// `--no-ignore` and `--ignore` turn five sources at once while keeping `--ignore-file`'s own switch,
/// and this is the one place that difference is applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyIgnoreChange(respectsIgnore: boolean[], change: IgnoreChange): void {
///   if (change.kind === 'one') { respectsIgnore[ignoreSlot(change.source)] = change.respected; return; }
///   for (const source of ['dot', 'exclude', 'global', 'parent', 'vcs']) respectsIgnore[ignoreSlot(source)] = change.respected;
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
/// `&mut bool` and `&mut usize` are borrowed, writable views of one switch and one count.
/// Why:
/// ripgrep's manual makes the first use `--no-ignore` and says later uses have further effects:
/// the second one also searches hidden files (measured: `rg -u --ignore -u needle` printed hidden and ignored files,
/// while `rg -u --ignore needle` printed neither).
/// A third use adds `--binary`, which does not widen the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyUnrestrictedStep(hidden: boolean[], respectsIgnore: boolean[], count: number[]): void {
///   count[0] += 1;
///   if (count[0] === 1) for (const source of ['dot', 'exclude', 'global', 'parent', 'vcs']) respectsIgnore[ignoreSlot(source)] = false;
///   if (count[0] === 2) hidden[0] = true;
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
/// `pub enum WalkPart { ... }` names one part of the walk a flag can widen:
/// hidden files and directories,
/// or one of the six places ripgrep reads ignore rules from.
/// Why:
/// ripgrep keeps one switch per part, and so does this reader,
/// so a later flag for one part must not narrow or widen another.
/// Naming the parts lets the reader say which of them a command line leaves wide,
/// and a test holds that answer against what the real ripgrep walked for every pair of its own flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkPart = { kind: 'hidden-files' } | { kind: 'ignore-source'; source: IgnoreSource };
/// ```
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum WalkPart {
    /// Hidden files and directories, which ripgrep skips unless `--hidden` or a second `-u` asks for them.
    HiddenFiles,
    /// One of the six places ripgrep reads ignore rules from (`IgnoreSource`), which it respects unless a flag
    /// turns that source off.
    IgnoreSource(IgnoreSource),
}

/// What:
/// `fn widened_parts_of(hidden: bool, respects_ignore: &[bool; 6], ignore_file_named: bool) -> Vec<WalkPart>` answers
/// which parts of the walk a command line leaves wide.
/// `Vec<WalkPart>` is an owned growable list of parts (its sibling `&[WalkPart]` is a borrowed view).
/// Why:
/// One place turns the switches into the answer both `widened` and the tests read,
/// and the four rules below are the ones ripgrep's own traversal applies to the switches it was given.
/// Gotcha:
/// Four answers are not the switch of one source alone,
/// because ripgrep's traversal reads a second switch, or a second word, for them
/// (ripgrep 16.0.0, `crates/core/flags/hiargs.rs`,
/// `HiArgs::walk_builder`):
/// `.parents(!no_ignore_parent)`,
/// `.ignore(!no_ignore_dot)`,
/// `.git_global(!no_ignore_vcs && !no_ignore_global)`,
/// `.git_ignore(!no_ignore_vcs)`,
/// `.git_exclude(!no_ignore_vcs && !no_ignore_exclude)`,
/// and, above that,
/// `if !self.no_ignore_files { for path in self.ignore_file { builder.add_ignore(path) } }`.
/// So `--no-ignore-vcs` stops ripgrep reading git's own ignore file,
/// and with it the repository's `.git/info/exclude` and git's global ignore file,
/// even though neither `--no-ignore-exclude` nor `--no-ignore-global` was given;
/// a parent directory's `.ignore` rules are read only when both parent rules and `.ignore` files are respected;
/// and `--no-ignore-files` narrows nothing at all when no `--ignore-file` names a file for it to govern,
/// which is why the reader must refuse `rg --no-ignore-files needle` nowhere.
/// The measurements kept in `tests/widening_flag_pairs/table.json` hold all four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function widenedPartsOf(hidden: boolean, respectsIgnore: boolean[], ignoreFileNamed: boolean): WalkPart[] {
///   const parts: WalkPart[] = [];
///   if (hidden) parts.push({ kind: 'hidden-files' });
///   const vcs = respectsIgnore[ignoreSlot('vcs')];
///   if (!respectsIgnore[ignoreSlot('dot')]) parts.push({ kind: 'ignore-source', source: 'dot' });
///   if (!vcs) parts.push({ kind: 'ignore-source', source: 'vcs' });
///   if (!respectsIgnore[ignoreSlot('exclude')] || !vcs) parts.push({ kind: 'ignore-source', source: 'exclude' });
///   if (!respectsIgnore[ignoreSlot('global')] || !vcs) parts.push({ kind: 'ignore-source', source: 'global' });
///   if (!respectsIgnore[ignoreSlot('files')] && ignoreFileNamed) parts.push({ kind: 'ignore-source', source: 'files' });
///   if (!respectsIgnore[ignoreSlot('parent')] || !respectsIgnore[ignoreSlot('dot')]) parts.push({ kind: 'ignore-source', source: 'parent' });
///   return parts;
/// }
/// ```
fn widened_parts_of(
    hidden: bool,
    respects_ignore: &[bool; 6],
    ignore_file_named: bool,
) -> Vec<WalkPart> {
    // `Vec::new()` makes an empty growable list, the sibling of a fixed array and of a borrowed slice.
    let mut parts: Vec<WalkPart> = Vec::new();
    if hidden {
        parts.push(WalkPart::HiddenFiles);
    }
    // `respects_ignore[ignore_slot(...)]` reads one switch; `let vcs` holds it because three answers ask for it.
    let vcs: bool = respects_ignore[ignore_slot(IgnoreSource::Vcs)];
    if !respects_ignore[ignore_slot(IgnoreSource::Dot)] {
        parts.push(WalkPart::IgnoreSource(IgnoreSource::Dot));
    }
    if !vcs {
        parts.push(WalkPart::IgnoreSource(IgnoreSource::Vcs));
    }
    if !respects_ignore[ignore_slot(IgnoreSource::Exclude)] || !vcs {
        parts.push(WalkPart::IgnoreSource(IgnoreSource::Exclude));
    }
    if !respects_ignore[ignore_slot(IgnoreSource::Global)] || !vcs {
        parts.push(WalkPart::IgnoreSource(IgnoreSource::Global));
    }
    // What:     `&& ignore_file_named` keeps the `files` source out of the answer unless some `--ignore-file` gave
    // ripgrep a rule file for that source to govern.
    // Why:      With none, `--no-ignore-files` changes no file of the walk, so `rg --no-ignore-files needle` is as
    //           bounded as `rg needle` and must not be refused.
    if !respects_ignore[ignore_slot(IgnoreSource::Files)] && ignore_file_named {
        parts.push(WalkPart::IgnoreSource(IgnoreSource::Files));
    }
    if !respects_ignore[ignore_slot(IgnoreSource::Parent)]
        || !respects_ignore[ignore_slot(IgnoreSource::Dot)]
    {
        parts.push(WalkPart::IgnoreSource(IgnoreSource::Parent));
    }
    return parts;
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
                        apply_unrestricted_step(&mut hidden, &mut respects_ignore, &mut unrestricted_count);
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
    let widened_parts: Vec<WalkPart> = widened_parts_of(hidden, &respects_ignore, ignore_file_named);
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
/// `pub fn rg_refusal(...) -> Option<String>` declares a public function returning `Some(message)` when the
/// invocation must be refused and `None` when it may run,
/// for a run whose words are the command line alone.
/// `String` is the owned text type (the sibling `&str` is the borrowed view).
/// Why:
/// Most callers and every case that names no configuration file ask the question this way;
/// `refusal_for` and the cases about a configuration file call
/// `rg_refusal_with_ripgrep_config`, which this function hands the words to.
/// The message is `String` and not `&str` because it is built here and outlives this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rgRefusal(name, args, allowWide, inRepositoryRoot, stdinKind, workingDirectory): string | undefined {
///   return rgRefusalWithRipgrepConfig(name, args, { kind: 'not-read' }, allowWide, inRepositoryRoot, stdinKind, workingDirectory);
/// }
/// ```
pub fn rg_refusal(
    name: &str,
    arguments: &[String],
    allow_wide: bool,
    in_repository_root: bool,
    stdin: StdinKind,
    working_directory: &str,
) -> Option<String> {
    return rg_refusal_with_ripgrep_config(
        name,
        arguments,
        &RipgrepConfig::NotRead,
        allow_wide,
        in_repository_root,
        stdin,
        working_directory,
    );
}

/// What:
/// `pub fn words_ripgrep_reads(arguments: &[String], configuration: &RipgrepConfig) -> Option<Vec<String>>` answers the
/// word list ripgrep parses for this run:
/// the configuration file's words in front of the command line's,
/// or `None` when the configuration file is one the shadow could not read.
/// `Option<Vec<String>>` is "a list or nothing" (the TS `string[] | undefined`);
/// `Vec<String>` owns the list, the sibling of a borrowed `&[String]` view.
/// Why:
/// One place builds the list the refusal describes the walk over,
/// and the test that holds the reader against the real tool's own runs asks for the same list,
/// so neither can drift from the other.
/// A `None` means the shadow must not decide at all: a word it never saw may widen the walk or name a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsRipgrepReads(args: string[], configuration: RipgrepConfig): string[] | undefined {
///   if (configuration.kind === 'not-read') return [...args];
///   if (configuration.kind === 'unknown') return undefined;
///   return [...configuration.words, ...args];
/// }
/// ```
pub fn words_ripgrep_reads(
    arguments: &[String],
    configuration: &RipgrepConfig,
) -> Option<Vec<String>> {
    // `match` splits the record's three cases; `NotRead` means ripgrep parses the command line alone.
    return match configuration {
        RipgrepConfig::NotRead => Some(arguments.to_vec()),
        // A file the shadow could not read may hold a widening flag or a search path, and the shadow must not guess:
        // both refusals decline and ripgrep decides, as it does for a flag word the shadow cannot place.
        RipgrepConfig::Unknown { .. } => None,
        // The file's words stand in front of the command line, in the order ripgrep prepends them.
        RipgrepConfig::Words { words, .. } => {
            let mut decision_words: Vec<String> = Vec::with_capacity(words.len() + arguments.len());
            decision_words.extend_from_slice(words);
            decision_words.extend_from_slice(arguments);
            // What:     `Some(decision_words)` wraps the built list in the present case of `Option`.
            // Why:      The caller gets the words ripgrep will parse, and knows the file was read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return decisionWords;
            // ```
            Some(decision_words)
        }
    };
}

/// What:
/// `pub fn rg_refusal_with_ripgrep_config(...) -> Option<String>` answers the same question with the words a
/// configuration file prepends taken into account.
/// Why:
/// ripgrep reads those words before the command line,
/// so `--hidden` on a line of the file widens a walk exactly as `--hidden` on the command line does,
/// and a refusal that read only the command line would let that walk through (issue 6780).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rgRefusalWithRipgrepConfig(name, args, configuration, allowWide, inRepositoryRoot, stdinKind, workingDirectory): string | undefined
/// ```
pub fn rg_refusal_with_ripgrep_config(
    name: &str,
    arguments: &[String],
    configuration: &RipgrepConfig,
    allow_wide: bool,
    in_repository_root: bool,
    stdin: StdinKind,
    working_directory: &str,
) -> Option<String> {
    // Only ripgrep is policed for now; grep and find are only slowed down.
    if name != "rg" {
        return None;
    }

    // What:     `words_ripgrep_reads(arguments, configuration)?` gives the word list ripgrep parses; the `?` at the end
    // hands the absent case straight out of this function as its own `None` (the "nothing" case of `Option`).
    // Why:      The walk is described over the words ripgrep reads, which are the file's words followed by the command line,
    // and a configuration file the shadow could not read may hold a word that widens the walk, so this refusal declines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decisionWords = wordsRipgrepReads(args, configuration);
    // if (decisionWords === undefined) return undefined;
    // const walk = describeWalk(decisionWords);
    // ```
    let decision_words: Vec<String> = words_ripgrep_reads(arguments, configuration)?;
    let walk: WalkDescription = describe_walk(&decision_words);
    // The words a person typed, which the message names; a configuration file's words are named beside them.
    let typed: String = arguments.join(" ");
    // The sentence that says where a widening or path-naming word came from, empty for a run with no readable file.
    let from_the_file: String = match configuration {
        RipgrepConfig::Words { path, words } if !words.is_empty() => format!(
            " The file `{}`, named by {}, prepends `{}` to that command line.",
            rg_config::path_text(path),
            rg_config::CONFIG_PATH_VARIABLE,
            words.join(" "),
        ),
        _ => String::new(),
    };

    // The `-r` ban applies everywhere and has no escape hatch: the long `--replace` stays available for real replacement.
    if walk.short_replace {
        let replace_message: String = format!(
            "search-shadow: refused `rg {typed}`. In ripgrep `-r` is `--replace`, not grep's \"recursive\" flag: it rewrites each match in the output (`rg -rl PATTERN` prints the text `l` in place of every match, and lists no files). ripgrep already searches directories recursively, so drop `-r`; use `-l` to list file names, or write `--replace TEXT` if you really mean replacement.{from_the_file}",
        );
        return Some(replace_message);
    }

    // A pipe on standard input beside a named search path loses the caller's lines: ripgrep reads the paths and never
    // the pipe. This holds in any directory, so it comes before the repository-root question and has no wide-walk escape
    // hatch (`SEARCH_SHADOW_ALLOW_WIDE` names a full walk, not a dropped pipe).
    // A word this file cannot place makes the count of search paths a guess, and a guess is not grounds for refusing:
    // a refused search costs the search, and the flag's value may be the word taken for a path (`rg_flags.rs`).
    let pipe_would_be_ignored: bool = stdin.is_pipe()
        && !walk.informational
        && !walk.files_mode
        && !walk.stdin_marker_named
        && !walk.unknown_flag_seen
        && (walk.path_count > 0 || walk.paths_from_a_flag);
    if pipe_would_be_ignored {
        let pipe_message: String = format!(
            "search-shadow: refused `rg {typed}`. Its standard input is a pipe, and with these arguments ripgrep reads the named search paths and never the pipe, so the piped lines would be dropped. To filter those lines, drop the search path: with no path ripgrep reads its standard input. To search the path, run the same command without a pipe. To read both, name `-` beside the path: ripgrep treats `-` as its standard input. To keep the pipe and still name paths, hand ripgrep a file that is the pipe: `-f -` or `--file=-` reads the patterns from it, and `--in -` or `--in0 -` reads the list of search paths from it.{from_the_file}",
        );
        return Some(pipe_message);
    }

    // The escape hatch for one deliberate full walk.
    if allow_wide {
        return None;
    }
    // Outside a repository root a walk is bounded by the directory itself.
    if !in_repository_root {
        return None;
    }
    // With input to read and no path, ripgrep reads the input and walks nothing; `--files` is the exception, because
    // it lists files and never reads standard input (measured with ripgrep 16.0.0: `printf 'x\n' | rg --hidden --files`
    // lists the hidden files of the whole directory).
    if stdin.reads_input() && !walk.files_mode {
        return None;
    }

    // A word this file cannot place makes the count of search paths a guess, and a guess is not grounds for refusing
    // (`rg_flags.rs`).
    if walk.informational || !walk.widened || walk.path_count > 0 || walk.paths_from_a_flag || walk.unknown_flag_seen {
        return None;
    }

    // What:     `format!("...{}...", value)` builds an owned `String` by filling each `{}` with the next value (a
    // macro, which is why it ends in `!`).
    // Why:      The message names the affected command and directory, then every way to proceed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `search-shadow: refused ...${workingDirectory}...`;
    // ```
    let message: String = format!(
        "search-shadow: refused `rg {typed}`. With hidden or ignored files included and no search path, it would walk all of {working_directory} (.git, .cache, .claude/worktrees, node_modules and target hold hundreds of thousands of files), which stalls this machine's disk for every session. Name a narrower path, for example `rg --hidden PATTERN .github`, or set {ALLOW_WIDE_VARIABLE}=1 for one deliberate full walk.{from_the_file}",
    );

    // What:     `Some(message)` wraps the text in the "present" case of `Option`.
    // Why:      Tell the shadow to refuse and print this message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return message;
    // ```
    return Some(message);
}

/// What:
/// `pub struct Invocation { ... }` declares a record holding everything a policy may look at.
/// Every field is OWNED (`String` / `Vec<String>` / `PathBuf`)
/// and not borrowed (`&str` / `&[String]` / `&Path`).
/// Why:
/// One value to pass instead of a long list of arguments.
/// Owned fields mean no lifetime annotations,
/// which have no TypeScript analogue,
/// and copying a few short texts costs nothing next to the search that follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { name: string; args: string[]; allowWide: boolean; stdin: StdinKind; workingDirectory: string; home: string };
/// ```
pub struct Invocation {
    /// The tool name the binary was started under (`rg` / `grep` / `find` and so on).
    pub name: String,
    /// The tool's arguments as lossy text.
    pub arguments: Vec<String>,
    /// Whether the escape-hatch variable is set to `1`.
    pub allow_wide: bool,
    /// What standard input is attached to:
    /// nothing,
    /// a file,
    /// a pipe,
    /// or a socket.
    pub stdin: StdinKind,
    /// The directory the tool will run in.
    pub working_directory: PathBuf,
    /// The user's home directory.
    pub home: PathBuf,
    /// The ripgrep configuration file ripgrep will read for this run,
    /// and the words it prepends:
    /// none,
    /// the words the shadow could read,
    /// or a file the shadow could not read.
    pub ripgrep_config: RipgrepConfig,
}

/// What:
/// `pub fn refusal_for(invocation: &Invocation) -> Option<String>` declares the public entry the shim calls.
/// `&Invocation` lends the record without giving it away.
/// Why:
/// It picks the policy by tool name:
/// `rg`,
/// the `grep` family,
/// or `find` and its clone `bfs`.
/// Every other shadowed tool is only slowed down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function refusalFor(invocation: Invocation): string | undefined { ... }
/// ```
pub fn refusal_for(invocation: &Invocation) -> Option<String> {
    let name: &str = invocation.name.as_str();

    if name == "rg" {
        let in_repository_root: bool = invocation.working_directory.join(".git").exists();
        let directory_text: String = invocation.working_directory.to_string_lossy().to_string();
        return rg_refusal_with_ripgrep_config(
            name,
            &invocation.arguments,
            &invocation.ripgrep_config,
            invocation.allow_wide,
            in_repository_root,
            invocation.stdin,
            &directory_text,
        );
    }
    if name == "grep" || name == "egrep" || name == "fgrep" {
        return grep_refusal(
            name,
            &invocation.arguments,
            invocation.allow_wide,
            &invocation.working_directory,
            &invocation.home,
        );
    }
    if name == "find" || name == "bfs" {
        return find_refusal(
            name,
            &invocation.arguments,
            invocation.allow_wide,
            &invocation.working_directory,
            &invocation.home,
        );
    }
    return None;
}
