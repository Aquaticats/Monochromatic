//! What:
//! Chooses the `GIT_CEILING_DIRECTORIES` entry that stops Git's upward search.
//! Why:
//! Git 2.56.1 `setup.c:1320-1375` splits this variable on colons,
//! drops non-absolute entries,
//! canonicalizes entries until an empty entry,
//! and `path.c:1245-1271` keeps only a strictly shorter ancestor of the working folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function ceilingAncestorOf(workingFolder: string, value: string | undefined): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that resolves paths and reads metadata.
/// Its `canonicalize` follows symlinks.
/// Why:
/// Git canonicalizes ceiling entries unless an empty entry turns that off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync } from 'node:fs';
/// ```
use std::fs;

/// Import the operating system text type.
/// What:
/// `OsStr` is borrowed operating system text.
/// Its sibling `OsString` owns such text.
/// Why:
/// The ceiling variable's value comes from the environment as `OsStr`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a string in TS.
/// type OsStr = string;
/// ```
use std::ffi::OsStr;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// Comparing ancestors only reads the working folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function ceilingAncestorOf(workingFolder: string, value: string | undefined): string | undefined;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is only lent.
/// Why:
/// Parsed and canonicalized ceiling entries are owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// Parses the variable'value and returns the longest ceiling that is a strict ancestor.
/// Why:
/// The search stops before entering that folder,
/// as Git's `longest_ancestor_length` decides
/// (`path.c:1245-1271`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ceilingAncestorOf(workingFolder: string, value: string | undefined): string | undefined {
///   if (value === undefined) return undefined;
///   const ceilings: string[] = [];
///   let canonicalize = true;
///   for (const raw of value.split(':')) {
///     if (raw === '') { canonicalize = false; continue; }
///     if (!isAbsolute(raw)) continue;
///     if (canonicalize) {
///       const real = tryRealpath(raw);
///       if (real === undefined) continue;
///       ceilings.push(real);
///     } else {
///       ceilings.push(raw);
///     }
///   }
///   let best: string | undefined;
///   for (const ceiling of ceilings) {
///     if (!workingFolder.startsWith(ceiling) || workingFolder === ceiling) continue;
///     if (best === undefined || ceils(ceiling) > ceils(best)) best = ceiling;
///   }
///   return best;
/// }
/// ```
pub fn ceiling_ancestor_of(
    working_folder: &Path,
    value: Option<&OsStr>,
) -> Option<PathBuf> {
    // What:
    // `let Some(...) = ... else` extracts the set variable or returns early.
    // Why:
    // With no variable there is no ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === undefined) return undefined;
    // ```
    let Some(variable_text) = value else {
        // What: `None` is the absent value of `Option`.
        // Why: No ceiling stops the search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    };
    // What:
    // `Vec<PathBuf>` is a growable owned list of paths.
    // Its siblings are the borrowed slice `&[PathBuf]` and fixed array `[PathBuf; N]`.
    // Why:
    // The ceilings have a count known only after the variable is split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ceilings: string[] = [];
    // ```
    let mut ceilings: Vec<PathBuf> = Vec::new();
    // What:
    // `canonicalize` says whether later entries still have symlinks resolved.
    // Why:
    // An empty entry turns canonicalization off for all later entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let canonicalize = true;
    // ```
    let mut canonicalize: bool = true;
    // What:
    // `std::env::split_paths` splits the variable at the platform separator,
    // which is `:` on Unix, and yields owned paths.
    // Why:
    // Git splits `GIT_CEILING_DIRECTORIES` on the same `PATH_SEP`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const raw of value.split(':')) {
    // ```
    for entry in std::env::split_paths(variable_text) {
        // What:
        // `.as_os_str()` borrows the path's operating system text,
        // and `.is_empty()` tests whether it is the empty entry.
        // Why:
        // An empty entry turns off canonicalization without adding a ceiling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry === '') { canonicalize = false; continue; }
        // ```
        if entry.as_os_str().is_empty() {
            // `false` turns canonicalization off for later entries.
            canonicalize = false;
            // `continue` starts the next turn of the loop.
            continue;
        }
        // What:
        // `.is_absolute()` tests whether a path starts at the file-tree root.
        // Why:
        // Git discards a ceiling entry that is not absolute (`setup.c:1345-1346`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isAbsolute(entry)) continue;
        // ```
        if !entry.is_absolute() {
            // A relative ceiling entry is ignored.
            continue;
        }
        // What:
        // `match` chooses between canonicalizing and keeping the entry as written.
        // `continue` skips an entry that cannot be resolved.
        // Why:
        // Git drops an unusable canonicalization result (`setup.c:1350-1354`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let kept: string;
        // if (canonicalize) {
        //   const real = tryRealpath(entry);
        //   if (real === undefined) continue;
        //   kept = real;
        // } else {
        //   kept = entry;
        // }
        // ```
        let kept: PathBuf = if canonicalize {
            // What:
            // `fs::canonicalize` resolves symlinks and the path becomes absolute.
            // `match` gives up on the entry when resolution fails.
            // Why:
            // Git resolves each earlier ceiling entry with `real_pathdup(ceil, 0)`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const resolved = tryRealpath(entry);
            // if (resolved === undefined) continue;
            // ```
            let resolved: Result<PathBuf, std::io::Error> = fs::canonicalize(&entry);
            match resolved {
                // What: `Ok(real)` carries the resolved path.
                // Why: The resolved path is what Git compares with the working folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // real;
                // ```
                Ok(real) => real,
                // What: `Err(_)` means the entry could not be resolved.
                // Why: The entry is discarded.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                Err(_) => continue,
            }
        } else {
            // What: `entry` is moved into the kept path unchanged.
            // Why:
            // After an empty entry, Git does not resolve symlinks in later entries.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entry;
            // ```
            entry
        };
        // `.push` adds the kept path to the end of the list.
        ceilings.push(kept);
    }
    // What:
    // `Option<PathBuf>` is either a kept ceiling or nothing.
    // Why:
    // Only the longest ancestor decides where the search stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let best: string | undefined = undefined;
    // ```
    let mut best: Option<PathBuf> = None;
    // `for` moves each ceiling out of the list in turn.
    for ceiling in ceilings {
        // What:
        // `starts_with` checks whole path components, and `!=` rejects equality.
        // `&&` requires both to hold.
        // Why:
        // Git accepts only a ceiling strictly above the working folder
        // (`path.c:1263-1265`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!workingFolder.startsWith(ceiling) || workingFolder === ceiling) continue;
        // ```
        if !working_folder.starts_with(&ceiling) || working_folder == ceiling {
            // A ceiling that is not a strict ancestor is ignored.
            continue;
        }
        // What:
        // `match` compares this ceiling's depth with the best one so far.
        // Why:
        // The longest ancestor is the closest ceiling above the working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (best === undefined || components(ceiling) > components(best)) best = ceiling;
        // ```
        let is_longer: bool = match &best {
            // What: `Some(current)` lends the best path kept so far.
            // Why: Its component count is the value to beat.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // components(ceiling) > components(current);
            // ```
            Some(current) => {
                // What:
                // `.components().count()` counts the path's components.
                // Why:
                // More components means the ceiling stands deeper in the tree.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // ceiling.split('/').length > current.split('/').length;
                // ```
                ceiling.components().count() > current.components().count()
            }
            // What: `None` means this is the first ancestor found.
            // Why: The first one becomes the best.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // true;
            // ```
            None => true,
        };
        // A longer ceiling replaces the best one.
        if is_longer {
            // `Some(ceiling)` moves this owned path into the best answer.
            best = Some(ceiling);
        }
    }
    // What: `return best` hands back the chosen ceiling or `None`.
    // Why: The search stops before entering that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return best;
    // ```
    return best;
}
