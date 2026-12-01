//! What:
//! The parts of a ripgrep walk that a flag can widen,
//! and the reading that turns the walk reader's switches into the list of them.
//! Why:
//! `walk_reader.rs` keeps the switches and `describe_walk` writes them;
//! this file says what they mean,
//! so the derivation sits beside the names it answers with
//! and `walk_reader.rs` is shorter by exactly that much.
//! The rules here are ripgrep's own traversal rules,
//! each with its source line and each held by a measurement
//! (`tests/widening_flag_pairs/table.json`,
//! `src/widening_flag_pair_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // walk-part.ts
//! export type WalkPart = { kind: 'hidden-files' } | { kind: 'ignore-source'; source: IgnoreSource };
//! export function widenedPartsOf(hidden: boolean, respectsIgnore: boolean[], ignoreFileNamed: boolean): WalkPart[] { ... }
//! ```

/// What:
/// Imports the six ignore sources these parts are named after.
/// Why:
/// A part is either hidden files or one of those six places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IgnoreSource } from './rg-flags.ts';
/// ```
use crate::rg_flags::IgnoreSource;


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
pub(crate) fn ignore_slot(source: IgnoreSource) -> usize {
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
/// `pub enum WalkPart { ... }` names one part of the walk a flag can widen:
/// hidden files and directories,
/// or one of the six places ripgrep reads ignore rules from.
/// Why:
/// ripgrep keeps one switch per part,
/// and so does this reader,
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
    /// Hidden files and directories,
    /// which ripgrep skips unless `--hidden` or a second `-u` asks for them.
    HiddenFiles,
    /// One of the six places ripgrep reads ignore rules from (`IgnoreSource`),
    /// which it respects unless a flag turns that source off.
    IgnoreSource(
        /// Which of the six places this part is.
        IgnoreSource,
    ),
}

/// What:
/// `pub(crate) fn widened_parts_of(hidden: bool, respects_ignore: &[bool; 6], ignore_file_named: bool) -> Vec<WalkPart>` answers
/// which parts of the walk a command line leaves wide.
/// `Vec<WalkPart>` is an owned growable list of parts (its sibling `&[WalkPart]` is a borrowed view).
/// Why:
/// One place turns the switches into the answer both `widened` and the tests read,
/// and the four rules below are the ones ripgrep's own traversal applies to the switches it was given.
/// Gotcha:
/// Four answers are not the switch of one source alone,
/// because ripgrep's traversal reads a second switch,
/// or a second word,
/// for them (ripgrep 16.0.0,
/// `crates/core/flags/hiargs.rs`,
/// `HiArgs::walk_builder`):
/// `.parents(!no_ignore_parent)`,
/// `.ignore(!no_ignore_dot)`,
/// `.git_global(!no_ignore_vcs && !no_ignore_global)`,
/// `.git_ignore(!no_ignore_vcs)`,
/// `.git_exclude(!no_ignore_vcs && !no_ignore_exclude)`,
/// and,
/// above that,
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
pub(crate) fn widened_parts_of(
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
