//! Which watch owns a given executable.
//!
//! # Why this module exists
//!
//! Overlapping watches with conflicting policies are the motivating use case:
//!
//! ```text
//! wfwc allow "C:\Program Files" --out
//! wfwc block "C:\Program Files\Adobe" --out
//! ```
//!
//! **Windows Firewall has no rule ordering.**
//! Precedence is fixed and not configurable:
//! an explicit block beats an explicit allow,
//! which beats the profile default.
//! So if wfwc emitted *both* watches' rules for
//! `Adobe\reader.exe` — an ALLOW from the outer watch and a BLOCK from the inner
//! — the block would win by accident and the example above would appear to work.
//!
//! Invert it,
//! though — blocklist a tree,
//! allowlist a subfolder — and emitting both rules **cannot** work,
//! because the outer block still wins.
//! There is no firewall-level setting that fixes it.
//!
//! Hence the rule this module enforces:
//! **exactly one watch owns each executable,
//! and only that watch's rules are ever emitted.**
//! Both nesting directions then behave identically,
//! because precedence is resolved here,
//! before anything reaches the firewall.

/// What:
///     `use std::path::{ Path, PathBuf, };` imports `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Path`,
///     `PathBuf` for its job:
///     Which watch owns a given executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `use globset::{ Glob, GlobSet, GlobSetBuilder, };` imports `Glob`,
///     `GlobSet`,
///     `GlobSetBuilder` from the `globset` crate for matching many paths against compiled shell-style glob patterns.
/// Why:
///     This file needs `Glob`,
///     `GlobSet`,
///     `GlobSetBuilder` for its job:
///     Which watch owns a given executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `minimatch` or `picomatch` package.
/// ```
use globset::{
    Glob,
    GlobSet,
    GlobSetBuilder,
};

/// What:
///     `use crate::config::Watch;` imports `Watch` from the sibling module `crate::config::Watch` inside this crate.
/// Why:
///     This file needs `Watch` for its job:
///     Which watch owns a given executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watch } from './config';
/// ```
use crate::config::Watch;
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Which watch owns a given executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};

/// A watch with its exclude patterns compiled,
/// plus its root in comparison form.
struct Entry<'a> {
    /// What:
    ///     `watch: &'a Watch` holds watch as a borrowed `&'a Watch` reference that only lends the value rather than owning it (its owning sibling is an owned `String`,
    ///     `PathBuf` or `Vec<T>`).
    /// Why:
    ///     It records watch for `Entry`;
    ///     `&'a Watch` is used because borrowing avoids taking ownership when this value must outlive or be shared with the owner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'a Watch
    /// ```
    watch: &'a Watch,
    /// What:
    ///     `excludes: GlobSet` holds excludes as a compiled set of glob patterns `GlobSet` (its sibling would be matching pattern strings one by one).
    /// Why:
    ///     It records excludes for `Entry`;
    ///     `GlobSet` is used because it matches many paths against the configured patterns quickly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// RegExp[]
    /// ```
    excludes: GlobSet,
    /// Case-folded root,
    /// for prefix comparison.
    /// Windows paths are case-insensitive,
    /// so `c:\games` and `C:\Games` are the same directory.
    folded_root: PathBuf,
    /// Number of path components,
    /// used to order deepest-first.
    depth: usize,
}

/// Resolves ownership for a set of watches.
///
/// Compiles every watch's globs once,
/// because the claim predicate runs per file on every sweep and a tree can hold tens of thousands of them.
pub struct Resolver<'a> {
    /// What:
    ///     `entries: Vec<Entry<'a>>` holds entries as a growable owned list `Vec<Entry<'a>>` of a `Entry<'a>` value (its siblings are a borrowed `&[T]` slice and a fixed-size `[T; N]` array).
    /// Why:
    ///     It records entries for `Resolver`;
    ///     `Vec<Entry<'a>>` is used because the list grows while the program runs and this value owns its elements;
    ///     it carries the `Entry` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Entry[]
    /// ```
    entries: Vec<Entry<'a>>,
}

/// What:
///     `impl Resolver<'a>` adds the inherent methods and constants of `Resolver<'a>`.
/// Why:
///     It gives `Resolver<'a>` the operations it needs for its job in this file:
///     Which watch owns a given executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Resolver`
/// ```
impl<'a> Resolver<'a> {
    /// What:
    ///     `pub fn new(watches: &'a [Watch]) -> Result<Self>` computes `new` as part of this file.
    /// Why:
    ///     This file needs `new` to new as part of its job:
    ///     Which watch owns a given executable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(watches: 'a [Watch]): Self;
    /// ```
    pub fn new(watches: &'a [Watch]) -> Result<Self> {
        let mut entries = Vec::with_capacity(watches.len());

        for watch in watches {
            let mut builder = GlobSetBuilder::new();
            for pattern in &watch.exclude {
                // Patterns are matched against the path relative to the root,
                // with forward slashes, so `Adobe/**` works the way a .gitignore
                // reader expects. `literal_separator(false)` lets `*` cross
                // separators only when the user wrote `**`.
                let glob = Glob::new(&normalise_pattern(pattern)).map_err(|e| {
                    return WfwcError::Invalid(format!(
                        "watch {}: invalid --exclude pattern {pattern:?}: {e}",
                        watch.display()
                    ));
                })?;
                builder.add(glob);
            }
            let excludes = builder.build().map_err(|e| {
                return WfwcError::Invalid(format!("watch {}: {e}", watch.display()));
            })?;

            let folded_root = fold(Path::new(&watch.root));
            let depth = folded_root.components().count();

            entries.push(Entry {
                watch,
                excludes,
                folded_root,
                depth,
            });
        }

        // Deepest first. This ordering *is* the precedence rule: the first watch
        // that claims a file owns it, so a nested watch always beats its parent.
        // `Reverse` rather than a comparator, so the intent (deepest first) is
        // in the key rather than in the argument order of a `cmp`.
        entries.sort_by_key(|e| return std::cmp::Reverse(e.depth));

        return Ok(Self {
            entries,
        });
    }

    /// The watch that owns `path`,
    /// or `None` if no watch claims it.
    ///
    /// `None` is meaningful:
    /// it means any wfwc rule that exists for this path should be removed.
    /// That is what makes an `--exclude` on an inner watch
    /// hand ownership back to an enclosing one rather than deleting coverage —
    /// the outer watch is simply the next candidate in the list.
    pub fn owner(
        &self,
        path: &Path,
    ) -> Option<&'a Watch> {
        return self
            .entries
            .iter()
            .find(|e| return claims(e, path))
            .map(|e| return e.watch);
    }

    /// Every watch,
    /// deepest first.
    /// Used by `wfwc sync`.
    pub fn watches_deepest_first(&self) -> impl Iterator<Item = &'a Watch> {
        return self.entries.iter().map(|e| return e.watch);
    }

    /// Watches whose root lies inside another watch's root,
    /// as (inner,
    /// outer) pairs.
    /// Reported by the folder-rule listing so overlap is visible rather than surprising.
    pub fn overlaps(&self) -> Vec<(&'a Watch, &'a Watch)> {
        let mut out = Vec::new();
        for inner in &self.entries {
            for outer in &self.entries {
                if inner.watch.id != outer.watch.id
                    && inner.depth > outer.depth
                    && inner.folded_root.starts_with(&outer.folded_root)
                {
                    out.push((inner.watch, outer.watch));
                    // Only the immediately-enclosing watch matters; entries are
                    // deepest-first so this is the first one found.
                    break;
                }
            }
        }
        return out;
    }
}

/// Does this watch claim this file?
///
/// All four conditions must hold.
/// Kept as one function used by both the sweep
/// and the live-event path,
/// so the two can never disagree about what is covered.
fn claims(
    entry: &Entry<'_>,
    path: &Path,
) -> bool {
    let folded = fold(path);

    // 1. Inside the root. `Path::starts_with` compares whole components, so
    //    `C:\Games2\a.exe` is correctly NOT inside `C:\Games`.
    let Ok(relative) = folded.strip_prefix(&entry.folded_root) else {
        return false;
    };

    // The root itself is not a file it can claim.
    if relative.as_os_str().is_empty() {
        return false;
    }

    let depth_below = relative.components().count();

    // 2. Recursion and depth.
    if !entry.watch.recursive && depth_below > 1 {
        return false;
    }
    if let Some(max) = entry.watch.max_depth
        && depth_below > max + 1
    {
        return false;
    }

    // 3. Extension.
    let Some(extension) = path.extension() else {
        return false;
    };
    let dotted = format!(".{}", extension.to_string_lossy().to_lowercase());
    if !entry.watch.wants_ext(&dotted) {
        return false;
    }

    // 4. Not excluded. Matched against the relative path with forward slashes,
    //    so a pattern written `Adobe/**` behaves as expected on Windows.
    let rel_slashes = relative.to_string_lossy().replace('\\', "/");
    return !entry.excludes.is_match(&rel_slashes);
}

/// Case-folded path for comparison.
/// Never displayed.
fn fold(path: &Path) -> PathBuf {
    return PathBuf::from(path.to_string_lossy().to_lowercase());
}

/// Accept both slash styles in user-supplied patterns and fold to lowercase,
/// so `Adobe\**` and `adobe/**` behave identically.
fn normalise_pattern(pattern: &str) -> String {
    return pattern.replace('\\', "/").to_lowercase();
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `own.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
