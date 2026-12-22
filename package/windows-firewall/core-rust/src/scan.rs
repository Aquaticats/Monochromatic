//! Walking a watched directory tree.
//!
//! Recursion is the default here,
//! not an option — a game or application directory is never flat.
//! What the walker must not do is escape the tree it was pointed at,
//! which is why reparse points are skipped unless explicitly allowed.

/// What:
///     `use std::collections::HashSet;` imports `HashSet` from Rust's standard collection types,
///     kept in the standard library rather than a package.
/// Why:
///     This file needs `HashSet` for its job:
///     Walking a watched directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`, `Set`, `Array` and their iterators.
/// ```
use std::collections::HashSet;
/// What:
///     `use std::path::{ Path, PathBuf, };` imports `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Path`,
///     `PathBuf` for its job:
///     Walking a watched directory tree.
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
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     Walking a watched directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;
/// What:
///     `use crate::scan_path::{ strip_verbatim, to_verbatim, };` imports `strip_verbatim`,
///     `to_verbatim` from the sibling module `crate::scan_path` inside this crate.
/// Why:
///     This file needs `strip_verbatim`,
///     `to_verbatim` for its job:
///     Walking a watched directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { strip_verbatim, to_verbatim } from './scan_path';
/// ```
use crate::scan_path::{
    strip_verbatim,
    to_verbatim,
};

/// How to walk.
#[derive(Debug, Clone)]
pub struct WalkOpts {
    /// Lowercase,
    /// dot-prefixed extensions to collect.
    pub ext: Vec<String>,
    /// What:
    ///     `recursive: bool` holds recursive as a boolean `bool` with only `true` and `false` (Rust has no other boolean type).
    /// Why:
    ///     It records recursive for `WalkOpts`;
    ///     `bool` is used because the flag has exactly two states,
    ///     so a boolean makes the choice explicit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// boolean
    /// ```
    pub recursive: bool,
    /// What:
    ///     `max_depth: Option<usize>` holds max depth as an optional value `Option<usize>` that is either present or absent (Rust's explicit nullable wrapper around an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
    ///     `u64`,
    ///     `i32` and `i64`);
    ///     a sibling would be a bare nullable pointer or sentinel value).
    /// Why:
    ///     It records max depth for `WalkOpts`;
    ///     `Option<usize>` is used because the value may genuinely be absent,
    ///     and the ``Option<usize>`` type forces every reader to check before using it;
    ///     it counts or indexes memory and matches the standard library's size type without casts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number | undefined
    /// ```
    pub max_depth: Option<usize>,
    /// Require a valid PE header,
    /// not just a matching extension.
    ///
    /// Two reasons to leave this on.
    /// A `.exe` that is not a PE binary produces a firewall rule that can never match anything;
    /// and a file an installer is still writing usually fails the check,
    /// so the sniff doubles as a "finished copying" test on the live-event path.
    ///
    /// The cost is three short reads per candidate,
    /// which is negligible next to the directory enumeration that found it.
    pub verify_pe: bool,
}

/// One candidate executable,
/// in both the forms that matter.
///
/// These differ whenever a junction or symlink is involved,
/// and conflating them produces one of two silent failures:
///
/// * using the logical path for the rule → **the rule never matches**.
///   Verified:
///   a block rule naming a junction path does not block,
///   even when the program is launched through that exact path.
///   Windows Filtering Platform resolves the image to its real path before matching.
/// * using the real path for ownership → a followed junction escapes its own watch,
///   because the target lives outside the watched root.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FoundExe {
    /// Where the walk found it — under the watch root.
    /// Ownership is judged on this,
    /// so `own.rs` sees a path the watch actually contains.
    pub logical: PathBuf,
    /// The canonical path,
    /// junctions and symlinks resolved,
    /// `\\?\` stripped.
    /// **This is what goes into `ApplicationName`.**
    pub real: PathBuf,
}

/// What:
///     `impl FoundExe` adds the inherent methods and constants of `FoundExe`.
/// Why:
///     It gives `FoundExe` the operations it needs for its job in this file:
///     Walking a watched directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `FoundExe`
/// ```
impl FoundExe {
    /// True when the two forms differ,
    /// i.e. a link was involved somewhere in the path.
    /// Worth surfacing,
    /// because the rule will name somewhere the user did not type.
    pub fn is_indirect(&self) -> bool {
        return self.logical != self.real;
    }
}

/// A junction or symlink the walk encountered.
///
/// Links are **always followed** — there is no flag.
/// Version-managed tooling makes them the normal case rather than an exotic one:
/// mise,
/// scoop,
/// nvm and friends all install each version as a link into a content-addressed store,
/// so the executable a user points at is routinely behind one.
/// A walker that skipped links would silently cover nothing,
/// which is the worst possible outcome for a firewall tool and exactly the mistake a `--follow-links` flag
/// invites by defaulting one way or the other.
///
/// What replaces the flag is a refusal:
/// a link whose target lands in a system location is not followed,
/// and saying so is an error rather than a note.
#[derive(Debug, Clone)]
pub struct LinkNote {
    /// The junction or symlink itself,
    /// as found under the watch root.
    pub link: PathBuf,
    /// Where it points.
    pub target: PathBuf,
    /// Set when the link was **not** followed.
    /// Its contents are excluded from `files`,
    /// and the caller should treat this as an error rather than a note.
    pub refused: Option<String>,
    /// True when the target lies outside the watch root.
    /// Not a problem in itself — it is the whole point of following a link — but worth showing,
    /// because the resulting rules will name somewhere the user did not type.
    pub escapes_root: bool,
}

/// What a walk produced.
#[derive(Debug, Default)]
pub struct WalkResult {
    /// Candidate executables,
    /// in logical and real form.
    pub files: Vec<FoundExe>,
    /// Every junction or symlink met along the way,
    /// followed or refused.
    pub links: Vec<LinkNote>,
    /// Files with a matching extension that are not PE binaries — either not executables at all,
    /// or not finished being written yet.
    pub not_executable: Vec<PathBuf>,
    /// Directories that could not be read,
    /// with the reason.
    /// Reported rather than fatal:
    /// one unreadable subdirectory should not abort a sweep of 10,000 files,
    /// but it must not be silent either,
    /// because it means the resulting rule set is incomplete.
    pub errors: Vec<(PathBuf, String)>,
}

/// Walk `root`,
/// collecting files whose extension is in `opts.ext`.
///
/// Iterative rather than recursive:
/// a deep tree,
/// or a symlink cycle under `--follow-links`,
/// would otherwise be able to blow the stack — an ungraceful way for a service to die.
pub fn walk(
    root: &Path,
    opts: &WalkOpts,
) -> Result<WalkResult> {
    let mut out = WalkResult::default();

    // Only consulted when following links. Holds the *canonical* path of each
    // directory descended into: `fs::canonicalize` resolves junctions and
    // symlinks through to their target, so a directory reached by two different
    // routes canonicalises to one entry and the cycle is caught.
    //
    // The alternative — (volume serial, file index), Windows' nearest equivalent
    // of an inode — is behind the unstable `windows_by_handle` feature, and
    // making the crate nightly-only for this would be a poor trade.
    let mut visited: HashSet<PathBuf> = HashSet::new();

    // (directory, depth)
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];

    while let Some((dir, depth)) = stack.pop() {
        let entries = match std::fs::read_dir(to_verbatim(&dir)) {
            Ok(e) => e,
            Err(e) => {
                out.errors.push((dir.clone(), e.to_string()));
                continue;
            }
        };

        for item in entries {
            let entry = match item {
                Ok(e) => e,
                Err(e) => {
                    out.errors.push((dir.clone(), e.to_string()));
                    continue;
                }
            };

            // Paths are kept plain in the results even though the walk uses
            // verbatim ones for I/O — these end up in ApplicationName, where a
            // `\\?\` prefix produces a rule that silently never matches.
            let path = strip_verbatim(&entry.path());

            let ft = match entry.file_type() {
                Ok(t) => t,
                Err(e) => {
                    out.errors.push((path.clone(), e.to_string()));
                    continue;
                }
            };

            // On Windows a junction or symlink reports `is_symlink()` and NOT
            // `is_dir()`, so testing `is_dir()` first would let a junction fall
            // through to the file branch and be dropped silently — skipped, but
            // invisibly, which is the sort of "correct by accident" that stops
            // being correct the moment the code moves.
            let is_link = ft.is_symlink() || is_reparse_point(&entry);

            if is_link {
                // Links are always followed — except into system locations,
                // which is the one case where following would be a surprise the
                // user could not have anticipated from the path they typed.
                // `C:\Users\All Users -> C:\ProgramData` is the classic.
                match note_link(&path, root) {
                    Some(note) => {
                        let refused = note.refused.is_some();
                        out.links.push(note);
                        if refused {
                            continue;
                        }
                    }
                    // Unresolvable: a broken link, or one we lack rights to read
                    // through. Nothing to follow.
                    None => continue,
                }
            }

            // The entry's own file type describes the link, not its target, so
            // ask for the target's metadata explicitly.
            let target_is_dir = if is_link {
                std::fs::metadata(to_verbatim(&path))
                    .map(|m| return m.is_dir())
                    .unwrap_or(false)
            } else {
                ft.is_dir()
            };

            if target_is_dir {
                if !opts.recursive {
                    continue;
                }
                if let Some(max) = opts.max_depth
                    && depth + 1 > max
                {
                    continue;
                }

                // Cycle detection is unconditional now that links are always
                // followed: a junction pointing at its own ancestor would
                // otherwise walk forever.
                if !mark_visited(&path, &mut visited) {
                    continue;
                }

                stack.push((path, depth + 1));
                continue;
            }

            if !(ft.is_file() || is_link) {
                continue;
            }

            if !matches_ext(&path, &opts.ext) {
                continue;
            }

            if opts.verify_pe && !crate::scan_pe::is_pe(&path) {
                // Not an error: a half-written file will pass on a later sweep,
                // and a genuinely non-PE `.exe` should never have had a rule.
                out.not_executable.push(path);
                continue;
            }

            // Resolve to the canonical path. This is the one the firewall
            // matches on — a rule naming a path that reaches the file through a
            // junction is accepted, displays correctly in wf.msc, and never
            // fires. When no link is involved this is the same path, modulo
            // on-disk casing.
            let real = canonical_or(&path);
            out.files.push(FoundExe {
                logical: path,
                real,
            });
        }
    }

    // Sorted so a sweep produces a stable order regardless of how the filesystem
    // enumerated it. Without this, dry-run output would shuffle between runs and
    // be useless to diff.
    out.files.sort();
    return Ok(out);
}

/// The canonical path with `\\?\` stripped,
/// or the input unchanged if it cannot be resolved.
///
/// Falling back to the input is deliberate:
/// a file that vanished between being listed and being resolved should not abort a sweep of ten thousand others,
/// and the next sweep will not find it at all.
fn canonical_or(path: &Path) -> PathBuf {
    return std::fs::canonicalize(to_verbatim(path))
        .map(|p| return strip_verbatim(&p))
        .unwrap_or_else(|_| return path.to_path_buf());
}

/// Resolve a link and decide whether following it is safe.
///
/// Returns `None` when the target cannot be resolved at all,
/// which means there is nothing to follow.
fn note_link(
    link: &Path,
    root: &Path,
) -> Option<LinkNote> {
    let target = std::fs::canonicalize(to_verbatim(link))
        .map(|p| return strip_verbatim(&p))
        .ok()?;

    let folded_target = PathBuf::from(target.to_string_lossy().to_lowercase());
    let folded_root = PathBuf::from(root.to_string_lossy().to_lowercase());
    let escapes_root = !folded_target.starts_with(&folded_root);

    // Escaping the watch root is normal and is the point of following a link.
    // Escaping into a *system* location is not: the user asked to watch one
    // directory, and a link they may not have known about would silently pull
    // operating-system binaries into their rule set.
    let refused = if escapes_root {
        crate::guard::system_root_containing(&target).map(|sys| {
            return format!(
                "its target is inside {sys}, which holds operating-system binaries; \
                 following it would cover programs well outside the directory you named"
            );
        })
    } else {
        None
    };

    return Some(LinkNote {
        link: link.to_path_buf(),
        target,
        refused,
        escapes_root,
    });
}

/// Does the path end in one of these extensions?
/// Comparison is lowercase because Windows filenames are case-insensitive and `.EXE` is entirely legal.
pub fn matches_ext(
    path: &Path,
    ext: &[String],
) -> bool {
    let Some(found) = path.extension() else {
        return false;
    };
    let dotted = format!(".{}", found.to_string_lossy().to_lowercase());
    return ext.contains(&dotted);
}

/// What:
///     `#[cfg(windows)] fn is_reparse_point(entry: &std::fs::DirEntry) -> bool` computes `is reparse point` as part of this file.
/// Why:
///     This file needs `is_reparse_point` to is reparse point as part of its job:
///     Walking a watched directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function is_reparse_point(entry: std::fs::DirEntry): boolean;
/// ```
#[cfg(windows)]
fn is_reparse_point(entry: &std::fs::DirEntry) -> bool {
    /// What:
    ///     `use std::os::windows::fs::MetadataExt;` imports `MetadataExt` from Rust's standard library module `std::os`.
    /// Why:
    ///     This file needs `MetadataExt` for its job:
    ///     Walking a watched directory tree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built-in or Node equivalent of `std::os`.
    /// ```
    use std::os::windows::fs::MetadataExt;
    /// What:
    ///     `const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400` is the Win32 file-attribute bit that marks a reparse point (junctions and symlinks);
    ///     its sibling bits are the other file attributes,
    ///     and `u32` mirrors the Win32 attribute mask rather than `usize`.
    /// Why:
    ///     It lets `is_reparse_point` test the metadata flags with the documented Windows bit instead of a bare hexadecimal literal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FILE_ATTRIBUTE_REPARSE_POINT = 0x400;
    /// ```
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

    // `symlink_metadata` semantics: DirEntry::metadata does not traverse the
    // link, so the attribute is the link's own.
    return entry
        .metadata()
        .map(|m| return m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
        .unwrap_or(false);
}

/// What:
///     `#[cfg(not(windows))] fn is_reparse_point(entry: &std::fs::DirEntry) -> bool` computes `is reparse point` as part of this file.
/// Why:
///     This file needs `is_reparse_point` to is reparse point as part of its job:
///     Walking a watched directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function is_reparse_point(entry: std::fs::DirEntry): boolean;
/// ```
#[cfg(not(windows))]
fn is_reparse_point(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().map(|t| t.is_symlink()).unwrap_or(false)
}

/// Record a directory's canonical identity;
/// returns false if already seen.
///
/// When the path cannot be canonicalised the descent is allowed — the depth limit and the rule cap are the backstop,
/// and refusing to walk a directory
/// because its metadata was momentarily unreadable would silently drop coverage.
fn mark_visited(
    path: &Path,
    seen: &mut HashSet<PathBuf>,
) -> bool {
    match std::fs::canonicalize(to_verbatim(path)) {
        Ok(real) => return seen.insert(real),
        Err(_) => return true,
    }
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `scan.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
