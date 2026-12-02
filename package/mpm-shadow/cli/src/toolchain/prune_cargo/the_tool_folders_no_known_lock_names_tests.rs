//! Unit tests of the tool folders `prune --toolchain` names before it deletes,
//! and of the line it says about each:
//! a folder no known lock names is named,
//! a folder one names is not,
//! and the four states in which nothing this command deletes stands in a folder earn no line.
//! Every case builds its folders under a scratch folder of its own,
//! because the rule asks the disk two questions about a copy's finish,
//! and it asserts one reason at a time:
//! the other reasons' conditions are made true on purpose,
//! so a case that passed for the wrong reason would fail it.

/// Imports `BTreeMap` and `BTreeSet` from `std::collections`,
/// the sorted collections the locks and the crate scan are held in.
/// Why:
/// The prune reads sorted collections,
/// so a test states them in the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Map` and `Set` are built in.
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports what this file uses from `std::fs`,
/// the call that writes a copy's program and the call that links a name inside a folder.
/// Why:
/// A copy the walk judges finished is a copy on disk holding the program and the marker an install leaves.
use std::fs;
/// Imports what this file uses from `std::path`:
/// the borrowed folder the rule is asked about,
/// and the owned paths it answers with.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the marker an install writes last,
/// which is what makes a copy a finished one.
use super::super::archive_staging::write_complete_marker;
/// Imports the link name a tool folder this repository publishes holds.
use super::super::cargo_installs::CURRENT_LINK_NAME;
/// Imports one version directory the crate scan found.
use super::the_rule_that_decides_what_goes::PresentVersion;
/// Imports the tool folders the rule is asked about,
/// and the line it builds.
use super::the_tool_folders_no_known_lock_names::{
    the_line,
    the_tool_folders_no_known_lock_names,
};
/// Imports one listed tool folder,
/// its versions,
/// and what one version showed about its own finish.
use super::the_version_directories_under_the_toolchain_root::{
    ListedVersion,
    ListedVersionDirectories,
    WhatTheCopyShows,
};
/// Imports everything the known locks name,
/// and one tool's copies as the locks describe them.
use super::what_the_known_locks_name::{
    NamedByTheLocks,
    NamedCopies,
};
/// Imports the scratch folder the crate's unit tests make,
/// which is beside the build output and never under `/tmp`.
use crate::test_scratch::scratch;

/// What a copy of a route that writes the completion marker shows when it is finished:
/// the marker was there at the listing,
/// and the copy holds nothing like a Go install's `bin` directory alone.
/// Why:
/// It is the shape of every `archive`,
/// `cargo-git` and `android-sdk` copy a finished install leaves,
/// so it is the shape these cases start from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FINISHED_ARCHIVE_COPY: WhatTheCopyShows = { hasCompletionMarker: true, holdsOnlyTheGoBin: false, executablesInTheGoBin: new Set() };
/// ```
fn a_finished_archive_copy() -> WhatTheCopyShows {
    return WhatTheCopyShows {
        has_completion_marker: true,
        holds_only_the_go_bin: false,
        executables_in_the_go_bin: BTreeSet::new(),
    };
}

/// What:
/// The program a copy's lock declares,
/// which the walk looks for before it judges the copy finished.
/// Why:
/// A copy that does not hold the program its row declares is kept,
/// so a case about a folder's name has to make that copy whole first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM = 'program';
/// ```
const THE_PROGRAM: &str = "program";

/// What:
/// Writes one finished copy of `name` at `version` under `root`,
/// the way the `archive` route leaves it:
/// the program under `bin`,
/// then the completion marker.
/// Why:
/// A copy on disk is what lets a case hold one reason for its answer at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFinishedCopy(root: string, name: string, version: string): void
/// ```
fn a_finished_copy(
    root: &Path,
    name: &str,
    version: &str,
) {
    let directory: PathBuf = root.join(name).join(version);
    let program: PathBuf = directory.join("bin").join(THE_PROGRAM);
    fs::create_dir_all(program.parent().expect("a parent folder")).expect("make the copy");
    fs::write(&program, "#!/bin/sh\n").expect("write the program");
    write_complete_marker(&directory, name, version, &"0".repeat(64)).expect("write the marker");
}

/// What:
/// The listed folder `name` under `root`,
/// holding `versions` copies that each showed `finish` at the listing.
/// Why:
/// The rule reads the listing,
/// so a case states what the listing said and the disk says the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aListedTool(root: string, name: string, versions: string[], finish: WhatTheCopyShows): ListedVersionDirectories
/// ```
fn a_listed_tool(
    root: &Path,
    name: &str,
    versions: &[&str],
    finish: WhatTheCopyShows,
) -> ListedVersionDirectories {
    // What: the version directories the listing found,
    //  each showing the finish the case named.
    // Why: the rule asks two questions of that finish, and the case decides what the first answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed: ListedVersion[] = versions.map((version) => ({ name: version, finish }));
    // ```
    let mut listed: Vec<ListedVersion> = Vec::new();
    for version in versions {
        listed.push(ListedVersion {
            name: (*version).to_string(),
            finish: finish.clone(),
        });
    }
    return ListedVersionDirectories {
        name: name.to_string(),
        directory: root.join(name),
        versions: listed,
    };
}

/// What:
/// The locks a test hands the rule,
/// built from the folder names and crate names one lock names.
/// Why:
/// The rule asks the locks two questions,
/// so a case states the two answers it means and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locksNaming(folders: string[], crates: string[]): NamedByTheLocks
/// ```
fn locks_naming(
    folders: &[&str],
    crates: &[&str],
) -> NamedByTheLocks {
    // What: one entry per folder, holding the version and the program that folder's row names.
    // Why: the rule asks whether a folder is named, and the program is what a copy there has to hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = new Map<string, NamedCopies>();
    // ```
    let mut copies: BTreeMap<String, NamedCopies> = BTreeMap::new();
    for name in folders {
        let mut versions: BTreeSet<String> = BTreeSet::new();
        versions.insert("1.0.0".to_string());
        let mut ids: BTreeSet<String> = BTreeSet::new();
        ids.insert((*name).to_string());
        copies.insert(
            (*name).to_string(),
            NamedCopies {
                ids,
                versions,
                bins: vec![THE_PROGRAM.to_string()],
            },
        );
    }
    // What: the crates the locks pin at a version, by crate name.
    // Why: a crate's folder is named when a lock pins one of its versions, and not otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateVersions = new Map<string, Set<string>>();
    // ```
    let mut crate_versions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for crate_name in crates {
        let mut pinned: BTreeSet<String> = BTreeSet::new();
        pinned.insert("1.0.0".to_string());
        crate_versions.insert((*crate_name).to_string(), pinned);
    }
    return NamedByTheLocks {
        crates: crate_versions,
        copies,
        ..Default::default()
    };
}

/// What:
/// The crate scan's answer for one crate holding one finished version.
/// Why:
/// A crate folder an install finished is the state the line is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFinishedCrate(): PresentVersion[]
/// ```
fn a_finished_crate() -> Vec<PresentVersion> {
    let versions: Vec<PresentVersion> = vec![PresentVersion {
        version: "1.0.0".to_string(),
        finished: true,
    }];
    return versions;
}

#[test]
fn a_tool_folder_no_known_lock_names_is_named_and_one_a_lock_names_is_not() {
    let root: tempfile::TempDir = scratch();
    a_finished_copy(root.path(), "github-example-b-tool", "1.0.0");
    a_finished_copy(root.path(), "goserve", "1.0.0");
    let listed: Vec<ListedVersionDirectories> = vec![
        a_listed_tool(
            root.path(),
            "github-example-b-tool",
            &["1.0.0"],
            a_finished_archive_copy(),
        ),
        a_listed_tool(
            root.path(),
            "goserve",
            &["1.0.0"],
            a_finished_archive_copy(),
        ),
    ];
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &locks_naming(&["goserve"], &[]),
        root.path(),
    );
    assert_eq!(
        found,
        vec![root.path().join("github-example-b-tool")],
        "the folder no row names is the only one named"
    );
}

#[test]
fn a_crate_folder_no_known_lock_names_is_named_and_one_a_lock_names_is_not() {
    // What: the crate scan's answer,
    //  holding a crate no lock names and one a lock pins.
    // Why: a `cargo-binstall` copy lives one folder deeper than the other routes' copies,
    //  and it is that crate's folder a line has to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Map([['fd-find', aFinishedCrate()], ['ruff', aFinishedCrate()]]);
    // ```
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("fd-find".to_string(), a_finished_crate());
    present.insert("ruff".to_string(), a_finished_crate());
    let root: tempfile::TempDir = scratch();
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &[],
        &locks_naming(&[], &["ruff"]),
        root.path(),
    );
    assert_eq!(
        found,
        vec![root.path().join("cargo").join("fd-find")],
        "a crate folder no lock names is named, under the cargo folder"
    );
}

#[test]
fn a_folder_holding_only_a_copy_an_install_has_not_finished_is_not_named() {
    // What: a folder whose one copy shows no completion marker,
    //  which is what a copy an install is still writing shows.
    // Why: the walk keeps such a copy, so nothing is deleted there, and the line, which says a copy there can be
    //  lost, would be false about that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unfinished: WhatTheCopyShows = { hasCompletionMarker: false, holdsOnlyTheGoBin: false, executablesInTheGoBin: new Set() };
    // ```
    let root: tempfile::TempDir = scratch();
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool(
        root.path(),
        "android-sdk",
        &["23.0"],
        WhatTheCopyShows::default(),
    )];
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    assert!(
        found.is_empty(),
        "no lock names the copy, and the walk keeps it, so no copy is lost from it: {found:?}"
    );
}

#[test]
fn a_folder_whose_copy_only_reached_its_finish_after_the_listing_is_not_named() {
    // What: a folder whose listing read the copy as unfinished,
    //  holding a finished copy on disk now.
    // Why: that is an install that finished inside the window between the listing and the deletion,
    //  whose copy this command promises never to judge, so the line must not claim it can be lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = [aListedTool(root, 'uv', ['0.13.10'], { hasCompletionMarker: false, ... })];
    // aFinishedCopy(root, 'uv', '0.13.10');
    // ```
    let root: tempfile::TempDir = scratch();
    a_finished_copy(root.path(), "uv", "0.13.10");
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool(
        root.path(),
        "uv",
        &["0.13.10"],
        WhatTheCopyShows::default(),
    )];
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    assert!(
        found.is_empty(),
        "a copy that finished after the listing is never judged: {found:?}"
    );
}

#[test]
fn a_crate_folder_holding_only_a_version_that_did_not_finish_is_not_named() {
    // What: a crate whose one version the crate scan read as unfinished.
    // Why: the line's words are about a copy that can be lost, and a folder whose one copy an install has not
    //  finished holds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Map([['fd-find', [{ version: '1.0.0', finished: false }]]]);
    // ```
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert(
        "fd-find".to_string(),
        vec![PresentVersion {
            version: "1.0.0".to_string(),
            finished: false,
        }],
    );
    let root: tempfile::TempDir = scratch();
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &[],
        &NamedByTheLocks::default(),
        root.path(),
    );
    assert!(
        found.is_empty(),
        "a crate holding no finished version is no folder this line names: {found:?}"
    );
}

#[test]
fn a_folder_holding_no_version_directory_is_not_named() {
    let root: tempfile::TempDir = scratch();
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool(
        root.path(),
        "newsql",
        &[],
        a_finished_archive_copy(),
    )];
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("fd-find".to_string(), Vec::new());
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    assert!(
        found.is_empty(),
        "nothing can be deleted from a folder holding no version: {found:?}"
    );
}

#[test]
fn a_folder_an_install_gave_a_current_link_is_not_named() {
    // What: a finished copy,
    //  and the `current` link an install of a tool this repository publishes writes beside it.
    // Why: the walk judges no copy in a folder holding that link, so nothing is deleted there and no line is owed;
    //  the copy being whole is what leaves the link as the one reason for the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // aFinishedCopy(root, 'monochromatic-lint', '0.4.4');
    // symlinkSync('0.4.4', join(root, 'monochromatic-lint', 'current'));
    // ```
    let root: tempfile::TempDir = scratch();
    a_finished_copy(root.path(), "monochromatic-lint", "0.4.4");
    std::os::unix::fs::symlink(
        "0.4.4",
        root.path()
            .join("monochromatic-lint")
            .join(CURRENT_LINK_NAME),
    )
    .expect("write the current link");
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool(
        root.path(),
        "monochromatic-lint",
        &["0.4.4"],
        a_finished_archive_copy(),
    )];
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    assert!(
        found.is_empty(),
        "a folder the newest-finished rule owns is no folder this walk deletes from: {found:?}"
    );
}

#[test]
fn a_folder_whose_name_this_build_would_rewrite_is_not_named() {
    // What: a finished copy in a folder named with a character `install_dir_name` replaces.
    // Why: the walk judges no such folder, because it cannot tell which tool owns the copies in it, so nothing is
    //  deleted there and the folder earns no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // aFinishedCopy(root, 'a+b', '1.0.0');
    // ```
    let root: tempfile::TempDir = scratch();
    a_finished_copy(root.path(), "a+b", "1.0.0");
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool(
        root.path(),
        "a+b",
        &["1.0.0"],
        a_finished_archive_copy(),
    )];
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    assert!(
        found.is_empty(),
        "a name this build would spell differently is no folder it judges: {found:?}"
    );
}

#[test]
fn a_folder_a_row_of_a_route_this_build_does_not_know_names_is_not_named() {
    // What: a finished copy in a folder that one row of a later release's lock names,
    //  on a route this build cannot read.
    // Why: such a folder may hold the versions that route installs, so the walk keeps them and no line is owed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = { ...locksNaming([], []), unknownRouteDirectories: new Set(['newroute-tool']) };
    // ```
    let root: tempfile::TempDir = scratch();
    a_finished_copy(root.path(), "newroute-tool", "1.0.0");
    let mut named: NamedByTheLocks = locks_naming(&[], &[]);
    named
        .unknown_route_directories
        .insert("newroute-tool".to_string());
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool(
        root.path(),
        "newroute-tool",
        &["1.0.0"],
        a_finished_archive_copy(),
    )];
    let found: Vec<PathBuf> =
        the_tool_folders_no_known_lock_names(&BTreeMap::new(), &listed, &named, root.path());
    assert!(
        found.is_empty(),
        "a folder a route this build cannot read installs into is named by a lock, if not by a route it knows: {found:?}"
    );
}

#[test]
fn the_folders_come_in_name_order_and_the_crate_folders_among_them() {
    let root: tempfile::TempDir = scratch();
    for name in ["uv", "newsql", "goserve"] {
        a_finished_copy(root.path(), name, "1.0.0");
    }
    let listed: Vec<ListedVersionDirectories> = vec![
        a_listed_tool(root.path(), "uv", &["1.0.0"], a_finished_archive_copy()),
        a_listed_tool(root.path(), "newsql", &["1.0.0"], a_finished_archive_copy()),
        a_listed_tool(
            root.path(),
            "goserve",
            &["1.0.0"],
            a_finished_archive_copy(),
        ),
    ];
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("fd-find".to_string(), a_finished_crate());
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    // What: the four folders in the order the rule answers with,
    //  which is the order a person reads them in.
    // Why: one order over two listings is what lets a reader compare a dry run's lines with this run's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [join(root, 'cargo', 'fd-find'), join(root, 'goserve'), join(root, 'newsql'), join(root, 'uv')];
    // ```
    let expected: Vec<PathBuf> = vec![
        root.path().join("cargo").join("fd-find"),
        root.path().join("goserve"),
        root.path().join("newsql"),
        root.path().join("uv"),
    ];
    assert_eq!(found, expected, "one name order over both listings");
}

#[test]
fn the_crate_folders_come_before_the_tool_folders_whatever_their_names() {
    // What: a crate folder whose name sorts after two tool folders' names.
    // Why: the order is what a person reads the lines in, and it is the crate scan's answer before the root's listing;
    //  sorting every path as one text would put the crate's folder between the two, which is the order this holds
    //  against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Map([['zzz-crate', aFinishedCrate()]]);
    // const listed = [aListedTool(root, 'mmm', ['1.0.0'], finished), aListedTool(root, 'aaa', ['1.0.0'], finished)];
    // ```
    let root: tempfile::TempDir = scratch();
    for name in ["aaa", "mmm"] {
        a_finished_copy(root.path(), name, "1.0.0");
    }
    let listed: Vec<ListedVersionDirectories> = vec![
        a_listed_tool(root.path(), "mmm", &["1.0.0"], a_finished_archive_copy()),
        a_listed_tool(root.path(), "aaa", &["1.0.0"], a_finished_archive_copy()),
    ];
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("zzz-crate".to_string(), a_finished_crate());
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &listed,
        &NamedByTheLocks::default(),
        root.path(),
    );
    let expected: Vec<PathBuf> = vec![
        root.path().join("cargo").join("zzz-crate"),
        root.path().join("aaa"),
        root.path().join("mmm"),
    ];
    assert_eq!(
        found, expected,
        "the crate folders first, then the tool folders"
    );
}

#[test]
fn the_line_names_the_folder_and_the_lock_flag() {
    let folder: PathBuf = Path::new("/a/toolchain/root").join("uv");
    assert_eq!(
        the_line(&folder),
        format!(
            "mpm-shadow: no lock this run reads names the tool folder {}, so a copy in it that only another \
             repository's lock names can be deleted; `--lock <the lock of that repository>` keeps it",
            folder.display()
        ),
        "the line names the folder, what that state costs and the flag that answers it"
    );
}
