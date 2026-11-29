//! What:
//!  The `Cargo.lock` a package's offline answer is measured against,
//!  and whether it pins the git source that answer names.
//! Why:
//!  A git dependency whose database the cargo home lacks answers the same way
//!  whether its lockfile pins the revision the manifest names or pins none at all,
//!  and the two are opposite verdicts:
//!  the first is a gap `cargo fetch --locked` fills,
//!  and the second is a lockfile that command refuses to write,
//!  which ends in `cannot update the lock file ... because --locked was passed to prevent this`
//!  (measured 2026-11-29 in throwaway cargo homes:
//!  `doc/cargo-offline-failure-answers-2026-11-28/README.md`,
//!  "A git source its lockfile pins no revision for").
//!  Cargo's own answer names the source and never the lockfile,
//!  so the lockfile beside the package is what tells them apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function lockfileAtOrAbove(directory: string): string | undefined;
//! function pinsGitSource(lockText: string, url: string): boolean;
//! ```

/// Import the path types of the directory walked and of the lockfile found.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The words cargo writes in front of a git source in a lockfile,
///  so the line reads `source = "git+<url>?<reference>#<revision>"`.
/// Why:
///  Matching cargo's own line prefix keeps a lockfile's other fields
///  (`name`,
///  `version`,
///  `checksum`) from ever answering the question.
///  The form was read from a lockfile cargo wrote
///  (`Cargo.lock` of `package/terminal/app`,
///  whose `portable-pty` line is `source = "git+https://github.com/wezterm/wezterm?rev=f78f72...#f78f72..."`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_GIT_SOURCE_PREFIX = 'source = "git+';
/// ```
const LOCK_GIT_SOURCE_PREFIX: &str = "source = \"git+";

/// What:
///  The character that separates a git source's revision from the url cargo pins it under.
/// Why:
///  Requiring it after the url makes the match exact:
///  a source for `.../gitdep2` does not answer for `.../gitdep`,
///  because the next character there is `2` and not `#`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REVISION_SEPARATOR = '#';
/// ```
const REVISION_SEPARATOR: char = '#';

/// What:
///  The name of a lockfile,
///  which cargo writes beside the manifest that resolves it.
/// Why:
///  The file is found by this name alone,
///  so a directory walk needs no cargo source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_FILE_NAME = 'Cargo.lock';
/// ```
const LOCK_FILE_NAME: &str = "Cargo.lock";

/// What:
///  The lockfile cargo resolves a package's manifest with,
///  found at the package's own directory or at the nearest directory above it that holds one.
/// Why:
///  Cargo reads the lockfile of the workspace root,
///  so a member package keeps none beside itself and the file sits above it.
///  The walk stops at the first directory that holds one,
///  which is the workspace root in every layout this repository uses
///  (each package's `Cargo.toml` carries its own `[workspace]` table,
///  and so its own lockfile).
///  Gotcha:
///  a package that belongs to no workspace and sits below one that holds a lockfile
///  would be measured against that neighbour's file;
///  the walk cannot tell the two apart without reading every manifest above it,
///  and the answer's own url is what the file must pin,
///  so a neighbour's lockfile matches nothing
///  and only leaves the verdict where a lockfile the package does not use cannot help it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockfileAtOrAbove(directory: string): string | undefined {
///   let here: string | undefined = directory;
///   while (here !== undefined) {
///     const candidate = path.join(here, 'Cargo.lock');
///     if (existsSync(candidate)) return candidate;
///     here = path.dirname(here) === here ? undefined : path.dirname(here);
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn lockfile_at_or_above(directory: &Path) -> Option<PathBuf> {
    // What: the directory being asked, as the walk's cursor.
    // Why: the loop below needs a value it can replace with the parent at each step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let here: string | undefined = directory;
    // ```
    let mut here: Option<&Path> = Some(directory);
    // What: one step of the walk: a known directory's lockfile, or the parent's turn.
    // Why: `while let` stops at the filesystem root, whose parent is nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (here !== undefined) { ... }
    // ```
    while let Some(folder) = here {
        // What: the file cargo would read in that directory.
        // Why: `is_file` answers for a lockfile that exists and is not a directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = path.join(folder, 'Cargo.lock');
        // ```
        let candidate: PathBuf = folder.join(LOCK_FILE_NAME);
        if candidate.is_file() {
            // What: the lockfile, wrapped as the present variant of `Option`.
            // Why: the caller needs the path to quote it in a message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return candidate;
            // ```
            return Some(candidate);
        }
        here = folder.parent();
    }
    // What: `None`, the `Option` variant that holds nothing.
    // Why: no directory at or above the package holds a lockfile, and the caller says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  Whether a lockfile pins a revision for a git source named by its url.
/// Why:
///  That is the whole difference between the git gap a fetch fills and the lockfile `--locked` refuses to write.
///  The url comes from cargo's own answer,
///  so the file is asked about exactly the source cargo could not obtain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsGitSource(lockText: string, url: string): boolean {
///   const wanted = 'source = "git+' + url + '#';
///   return lockText.split('\n').some((line) => line.startsWith(wanted));
/// }
/// ```
pub(crate) fn pins_git_source(
    lock_text: &str,
    url: &str,
) -> bool {
    // What: the lockfile line prefix that answers yes for this url.
    // Why: building it once keeps the loop below a plain prefix test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = `source = "git+${url}#`;
    // ```
    let wanted: String = format!("{LOCK_GIT_SOURCE_PREFIX}{url}{REVISION_SEPARATOR}");
    for line in lock_text.lines() {
        if line.starts_with(wanted.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  A url without the `#<revision>` cargo appends when it already knows the commit.
/// Why:
///  An answer made by one cargo names the source as `?rev=x#short` and a lockfile writes the whole
///  revision after the same `#`,
///  so the revision part of the answer must be dropped before the two are compared.
///  Both forms were measured 2026-11-29
///  (`git-shapes-real-cargo.txt` in the round's `keep/` folder):
///  the answer for a lock that pins the revision read `?rev=<rev>#<short>`,
///  and the answer for a lock that pins none read `?rev=<rev>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutFragment(url: string): string { return url.split('#')[0]; }
/// ```
pub(crate) fn without_fragment(url: &str) -> &str {
    return match url.find(REVISION_SEPARATOR) {
        Some(position) => &url[..position],
        None => url,
    };
}

/// Controls of the lockfile reading stay outside release artifacts.
#[cfg(test)]
#[path = "closure_lockfile_tests.rs"]
mod tests;
