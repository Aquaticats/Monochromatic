//! What:
//! What one version directory shows about its own finish when this run lists it:
//! the completion marker an archive route writes last,
//! whether the directory holds only a Go install's `bin` directory,
//! and the executable names that modular directory holds.
//! Why:
//! The listing is taken before any lock is read and the judgement after,
//! so one read of every route's finish is kept in one shape and compared with the question at deletion time.
//! It sits in a file of its own because the walk next to it is longer than a person reads at once.
//! A caller imports from `the_version_directories_under_the_toolchain_root` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-version-directory-shows-about-its-finish.ts
//! export type WhatTheCopyShows = { hasCompletionMarker: boolean; holdsOnlyTheGoBin: boolean; executablesInTheGoBin: Set<string> };
//! export function whatTheCopyShows(directory: string): WhatTheCopyShows;
//! ```

/// Imports the sorted collection the executable names are kept in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`,
/// whose call lists a directory.
use std::fs;
/// Imports the borrowed directory and owned path this file builds.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the question whether a copy carries the completion marker an archive install writes last.
use super::super::super::archive_staging::has_complete_marker;
/// Imports the directory-name constant a Go install writes into,
/// and the executable check its `bin` directory is read by.
use super::super::super::layout::{
    GO_BIN_DIRECTORY_NAME,
    is_executable,
};

/// What:
/// What one version directory showed about its own finish when this run listed it.
/// Why:
/// The listing is taken before any lock is read and the judgement after,
/// so a copy an install was still writing can reach its finish between the two moments;
/// a copy judged by a read taken later is a copy that arrived inside that window,
/// which this command promises never to touch (L-3 of the second-pass read of `0.2.7-alpha.31`).
/// The three reads are the ones every route's finish is written by,
/// and each is read once,
/// here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCopyShows = {
///   theCommandLineTools: boolean;
///   hasCompletionMarker: boolean;
///   holdsOnlyTheGoBin: boolean;
///   executablesInTheGoBin: Set<string>;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct WhatTheCopyShows {
    /// Whether the completion marker the archive,
    /// Git and Android routes write last was there.
    pub(crate) has_completion_marker: bool,
    /// Whether the copy held nothing but the `bin` directory a Go install writes into.
    pub(crate) holds_only_the_go_bin: bool,
    /// The names of the executable files the Go route's `bin` directory held.
    pub(crate) executables_in_the_go_bin: BTreeSet<String>,
}

/// What:
/// What the version directory at `directory` shows about its own finish,
/// read once.
/// Why:
/// Every judgement of a copy's finish is made from this one read,
/// so no route's copy can be judged by a state it reached after the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheCopyShows(directory: string): WhatTheCopyShows {
///   return {
///     hasCompletionMarker: hasCompleteMarker(directory),
///     holdsOnlyTheGoBin: holdsOnlyTheGoBin(directory),
///     executablesInTheGoBin: executablesIn(join(directory, 'bin')),
///   };
/// }
/// ```
pub(crate) fn what_the_copy_shows(directory: &Path) -> WhatTheCopyShows {
    // What: the marker the archive, Git and Android routes write last, inside the copy they publish.
    // Why: the marker is written after the unpacking or the build finished, so a copy with no marker is one an earlier
    //  release unpacked in place or one that was cut short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasCompletionMarker = hasCompleteMarker(directory);
    // ```
    let has_completion_marker: bool = has_complete_marker(directory);
    // What: the directory this route gives `go install` as `GOBIN`.
    // Why: a Go install writes no marker and no record anywhere, so those executables are the whole proof that the
    //  version's install finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theGoBin = join(directory, GO_BIN_DIRECTORY_NAME);
    // ```
    let the_go_bin: PathBuf = directory.join(GO_BIN_DIRECTORY_NAME);
    return WhatTheCopyShows {
        has_completion_marker,
        holds_only_the_go_bin: holds_only_the_go_bin(directory),
        executables_in_the_go_bin: executables_in(&the_go_bin),
    };
}

/// What:
/// The names of the executable files directly inside `directory`.
/// Why:
/// A Go install writes one program per declared bin into the directory it was given,
/// so the names it wrote are the proof that its install finished,
/// and a read of them at one moment can be compared with a read at another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function executablesIn(directory: string): Set<string> {
///   const names = new Set<string>();
///   for (const entry of readDir(directory)) if (isExecutable(entry.path())) names.add(entry.name);
///   return names;
/// }
/// ```
fn executables_in(directory: &Path) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    let Ok(entries) = fs::read_dir(directory) else {
        return names;
    };
    for entry in entries.flatten() {
        // What: one entry's path, asked whether it is an executable file.
        // Why: the route's programs are executables, and a directory or a data file of the same name is not one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isExecutable(entry.path())) names.add(entry.fileName());
        // ```
        if is_executable(&entry.path()) {
            names.insert(entry.file_name().to_string_lossy().to_string());
        }
    }
    return names;
}

/// What:
/// Whether the version directory at `directory` holds nothing but the `bin` directory a Go install writes into,
/// which is the whole of what that route leaves there.
/// Why:
/// A completion marker is what the archive and Git routes write before a copy reaches its version's name,
/// so a copy with no marker and entries beside its `bin` directory is a tree an earlier release unpacked in place,
/// possibly with an installer still writing it;
/// nothing here can tell that copy from a finished one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsOnlyTheGoBin(directory: string): boolean {
///   let sawBin = false;
///   for (const entry of readDir(directory)) {
///     if (entry.name === GO_BIN_DIRECTORY_NAME) { sawBin = true; continue; }
///     return false;
///   }
///   return sawBin;
/// }
/// ```
fn holds_only_the_go_bin(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    let mut saw_the_go_bin: bool = false;
    for entry in entries.flatten() {
        // What: one entry's name, asked whether it is the directory the Go route's `GOBIN` names.
        // Why: an entry of any other name is what a marker-less archive copy carries, and this shape judges no such copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.fileName() !== GO_BIN_DIRECTORY_NAME) return false;
        // ```
        if entry.file_name() != GO_BIN_DIRECTORY_NAME {
            return false;
        }
        saw_the_go_bin = true;
    }
    return saw_the_go_bin;
}
