//! Which watch owns a given executable.
//!
//! # Why this module exists
//!
//! Overlapping watches with conflicting policies are the motivating use case:
//!
//! ```text
//! wfwc watch add "C:\Program Files"        --direction out --action allow
//! wfwc watch add "C:\Program Files\Adobe"  --direction out --action block
//! ```
//!
//! **Windows Firewall has no rule ordering.**
//! Precedence is fixed and not
//! configurable:
//! an explicit block beats an explicit allow,
//! which beats the
//! profile default.
//! So if wfwc emitted *both* watches' rules for
//! `Adobe\reader.exe` — an ALLOW from the outer watch and a BLOCK from the inner
//! — the block would win by accident and the example above would appear to work.
//!
//! Invert it,
//! though — blocklist a tree,
//! allowlist a subfolder — and emitting
//! both rules **cannot** work,
//! because the outer block still wins.
//! There is no
//! firewall-level setting that fixes it.
//!
//! Hence the rule this module enforces:
//! **exactly one watch owns each
//! executable,
//! and only that watch's rules are ever emitted.**
//! Both nesting directions then behave identically,
//! because precedence is resolved here,
//! before anything reaches the firewall.

use std::path::{
    Path,
    PathBuf,
};

use globset::{
    Glob,
    GlobSet,
    GlobSetBuilder,
};

use crate::config::Watch;
use crate::error::{
    Result,
    WfwcError,
};

/// A watch with its exclude patterns compiled,
/// plus its root in comparison form.
struct Entry<'a> {
    watch: &'a Watch,
    excludes: GlobSet,
    /// Case-folded root,
    /// for prefix comparison.
    /// Windows paths are
    /// case-insensitive,
    /// so `c:\games` and `C:\Games` are the same directory.
    folded_root: PathBuf,
    /// Number of path components,
    /// used to order deepest-first.
    depth: usize,
}

/// Resolves ownership for a set of watches.
///
/// Compiles every watch's globs once,
/// because the claim predicate runs per file
/// on every sweep and a tree can hold tens of thousands of them.
pub struct Resolver<'a> {
    entries: Vec<Entry<'a>>,
}

impl<'a> Resolver<'a> {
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
    /// it means any wfwc rule that exists for this path
    /// should be removed.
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
    /// Used by `watch list --tree`.
    pub fn watches_deepest_first(&self) -> impl Iterator<Item = &'a Watch> {
        return self.entries.iter().map(|e| return e.watch);
    }

    /// Watches whose root lies inside another watch's root,
    /// as (inner,
    /// outer) pairs.
    /// Reported by `watch list` so overlap is visible rather than
    /// surprising.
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

#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
