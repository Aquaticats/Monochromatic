//! Unit tests of the tool folders `prune --toolchain` names before it deletes,
//! and of the line it says about each:
//! a folder no known lock names is named,
//! a folder one names is not,
//! and the three states in which a folder holds nothing this command deletes earn no line.
//! Each test writes the listing, the crate scan and the locks it means,
//! so what is asserted is the rule and not a file system the tests share.

/// Imports `BTreeMap` and `BTreeSet` from `std::collections`,
/// the sorted collections the locks and the crate scan are held in.
/// Why:
/// The prune reads sorted collections, so a test states them in the same shape.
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
/// the call that makes a folder and the call that links a name inside it.
/// Why:
/// A folder holding the `current` link an install writes has to be a real folder for the question to be asked.
use std::fs;
/// Imports what this file uses from `std::path`:
/// the borrowed folder a line is built from,
/// and the owned paths the rule answers with.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the link name a tool folder this repository publishes holds.
use super::super::cargo_installs::CURRENT_LINK_NAME;
/// Imports the scratch folder the crate's unit tests make,
/// which is beside the build output and never under `/tmp`.
use crate::test_scratch::scratch;
/// Imports one version directory the crate scan found.
use super::the_rule_that_decides_what_goes::PresentVersion;
/// Imports the tool folders the rule is asked about,
/// the line it builds,
/// and the question whether a lock names a folder.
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

/// The toolchain root a test's folders sit under.
/// It is a path the rule joins, never a folder it reads,
/// except in the one test that writes a `current` link.
const A_ROOT: &str = "/a/toolchain/root";

/// What:
/// One listed tool folder,
/// named and empty of versions,
/// which is what a folder whose copies a test does not care about looks like.
/// Why:
/// Most cases are about the name alone,
/// so the folder and its versions are the plainest ones the rule accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aListedTool(name: string, versions: number): ListedVersionDirectories
/// ```
fn a_listed_tool(
    name: &str,
    versions: usize,
) -> ListedVersionDirectories {
    // What: the version directories this folder held at the listing,
    //  one per call, each with the shape a copy that matches no route shows.
    // Why: the rule reads the folder's versions only to ask whether there is any to delete,
    //  and what a copy shows about its finish is no question this rule asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed: ListedVersion[] = Array.from({ length: versions }, (_, index) => ({ name: `1.0.${index}`, finish: {} }));
    // ```
    let mut listed: Vec<ListedVersion> = Vec::new();
    for index in 0..versions {
        listed.push(ListedVersion {
            name: format!("1.0.{index}"),
            finish: WhatTheCopyShows::default(),
        });
    }
    return ListedVersionDirectories {
        name: name.to_string(),
        directory: Path::new(A_ROOT).join(name),
        versions: listed,
    };
}

/// What:
/// One crate's versions in the crate scan,
/// each finished,
/// which is what a `cargo-binstall` install leaves.
/// Why:
/// The rule reads the crate scan only to ask whether the crate has a version at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function the_versions(count: number): PresentVersion[]
/// ```
fn the_versions(count: usize) -> Vec<PresentVersion> {
    let mut versions: Vec<PresentVersion> = Vec::new();
    for index in 0..count {
        versions.push(PresentVersion {
            version: format!("1.0.{index}"),
            finished: true,
        });
    }
    return versions;
}

/// What:
/// The locks a test hands the rule,
/// built from the folder names and crate names a lock is said to name.
/// Why:
/// The rule asks two questions of them,
/// so a test states the two answers it means and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locksNaming(folders: string[], crates: string[]): NamedByTheLocks
/// ```
fn locks_naming(
    folders: &[&str],
    crates: &[&str],
) -> NamedByTheLocks {
    // What: one entry per folder, holding the versions that folder's row pins.
    // Why: the rule asks this map whether a folder is named at all, and the versions are no part of that answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = new Map<string, NamedCopies>();
    // ```
    let mut copies: BTreeMap<String, NamedCopies> = BTreeMap::new();
    for name in folders {
        // What: the copies one lock names for this folder,
        //  with one version and one id, which is the plainest row a lock holds.
        // Why: a folder named by a row is a folder this question answers yes about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // copies.set(name, { ids: new Set([name]), versions: new Set(['1.0.0']), bins: ['program'] });
        // ```
        let mut versions: BTreeSet<String> = BTreeSet::new();
        versions.insert("1.0.0".to_string());
        let mut ids: BTreeSet<String> = BTreeSet::new();
        ids.insert((*name).to_string());
        copies.insert(
            (*name).to_string(),
            NamedCopies {
                ids,
                versions,
                bins: vec!["program".to_string()],
            },
        );
    }
    // What: the crates the locks pin at a version, by crate name.
    // Why: a crate folder is named when a lock pins one of its versions, and not otherwise.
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

#[test]
fn a_tool_folder_no_known_lock_names_is_named_and_one_a_lock_names_is_not() {
    let listed: Vec<ListedVersionDirectories> = vec![
        a_listed_tool("github-example-b-tool", 1),
        a_listed_tool("goserve", 2),
        a_listed_tool("uv", 1),
    ];
    let named: NamedByTheLocks = locks_naming(&["goserve", "uv"], &[]);
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &named,
        Path::new(A_ROOT),
    );
    assert_eq!(
        found,
        vec![Path::new(A_ROOT).join("github-example-b-tool")],
        "the folder no row names is the only one named"
    );
}

#[test]
fn a_crate_folder_no_known_lock_names_is_named_and_one_a_lock_names_is_not() {
    // What: the crate scan the rule reads,
    //  holding the crate of the fixture no lock names and one a lock pins.
    // Why: a `cargo-binstall` copy lives one folder deeper than the other routes' copies,
    //  and it is that crate's folder a line has to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Map([['fd-find', the_versions(1)], ['ruff', the_versions(2)]]);
    // ```
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("fd-find".to_string(), the_versions(1));
    present.insert("ruff".to_string(), the_versions(2));
    let named: NamedByTheLocks = locks_naming(&[], &["ruff"]);
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &[],
        &named,
        Path::new(A_ROOT),
    );
    assert_eq!(
        found,
        vec![Path::new(A_ROOT).join("cargo").join("fd-find")],
        "a crate folder no lock names is named, under the cargo folder"
    );
}

#[test]
fn a_folder_holding_no_version_directory_is_not_named() {
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool("newsql", 0)];
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("fd-find".to_string(), Vec::new());
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &listed,
        &NamedByTheLocks::default(),
        Path::new(A_ROOT),
    );
    assert!(
        found.is_empty(),
        "nothing can be deleted from a folder holding no version: {found:?}"
    );
}

#[test]
fn a_folder_an_install_gave_a_current_link_is_not_named() {
    // What: a disposable folder,
    //  so the `current` link below is a real one the rule reads.
    // Why: the rule asks the disk for that link, and a path no folder stands at answers the same as one without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch();
    // ```
    let root: tempfile::TempDir = scratch();
    let folder: PathBuf = root.path().join("monochromatic-lint");
    fs::create_dir_all(folder.join("0.4.4")).expect("make the version folder");
    // What: the link an install of a tool this repository publishes writes,
    //  naming the version that runs.
    // Why: the walk judges no copy in a folder holding one, so no copy is deleted there and no line is owed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('0.4.4', join(folder, 'current'));
    // ```
    std::os::unix::fs::symlink("0.4.4", folder.join(CURRENT_LINK_NAME)).expect("write the current link");
    let listed: Vec<ListedVersionDirectories> = vec![ListedVersionDirectories {
        name: "monochromatic-lint".to_string(),
        directory: folder,
        versions: vec![ListedVersion {
            name: "0.4.4".to_string(),
            finish: WhatTheCopyShows::default(),
        }],
    }];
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
    // What: a folder named with a character `install_dir_name` replaces, and one spelled the way that mapping would
    //  spell it.
    // Why: the walk judges neither, so nothing is deleted there and the folder earns no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = [aListedTool('a+b', 1), aListedTool('a-b', 1)];
    // ```
    let listed: Vec<ListedVersionDirectories> =
        vec![a_listed_tool("a+b", 1), a_listed_tool("a-b", 0)];
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &BTreeMap::new(),
        &listed,
        &NamedByTheLocks::default(),
        Path::new(A_ROOT),
    );
    assert!(
        found.is_empty(),
        "a name this build would spell differently is no folder it judges: {found:?}"
    );
}

#[test]
fn a_folder_a_row_of_a_route_this_build_does_not_know_names_is_not_named() {
    // What: the locks a later release's lock makes,
    //  whose one row is on a route this build cannot read,
    //  and so names the folder that row installs into.
    // Why: such a folder may hold the versions that route installs, so the walk keeps them and no line is owed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = { copies: new Map(), unknownRouteDirectories: new Set(['newroute-tool']) };
    // ```
    let mut named: NamedByTheLocks = NamedByTheLocks::default();
    named.unknown_route_directories.insert("newroute-tool".to_string());
    let listed: Vec<ListedVersionDirectories> = vec![a_listed_tool("newroute-tool", 1)];
    let found: Vec<PathBuf> =
        the_tool_folders_no_known_lock_names(&BTreeMap::new(), &listed, &named, Path::new(A_ROOT));
    assert!(
        found.is_empty(),
        "a folder a route this build cannot read installs into is named by a lock, if not by a route it knows: {found:?}"
    );
}

#[test]
fn the_folders_come_in_name_order_and_the_crate_folders_among_them() {
    let listed: Vec<ListedVersionDirectories> = vec![
        a_listed_tool("uv", 1),
        a_listed_tool("newsql", 1),
        a_listed_tool("goserve", 1),
    ];
    let mut present: BTreeMap<String, Vec<PresentVersion>> = BTreeMap::new();
    present.insert("fd-find".to_string(), the_versions(1));
    let found: Vec<PathBuf> = the_tool_folders_no_known_lock_names(
        &present,
        &listed,
        &NamedByTheLocks::default(),
        Path::new(A_ROOT),
    );
    // What: the four folders in the order the rule answers with,
    //  which is the order a person reads them in.
    // Why: one order over two listings is what a reader compares a dry run's lines with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [join(root, 'cargo', 'fd-find'), join(root, 'goserve'), join(root, 'newsql'), join(root, 'uv')];
    // ```
    let expected: Vec<PathBuf> = vec![
        Path::new(A_ROOT).join("cargo").join("fd-find"),
        Path::new(A_ROOT).join("goserve"),
        Path::new(A_ROOT).join("newsql"),
        Path::new(A_ROOT).join("uv"),
    ];
    assert_eq!(found, expected, "one name order over both listings");
}

#[test]
fn the_line_names_the_folder_and_the_lock_flag_in_a_dry_run_and_in_a_real_run() {
    let folder: PathBuf = Path::new(A_ROOT).join("uv");
    assert_eq!(
        the_line(&folder, true),
        format!(
            "mpm-shadow: no lock this run reads names the tool folder {}, so the copies in it that no lock names \
             would be deleted; to keep them, pass `--lock <the lock of the repository that needs them>`",
            folder.display()
        ),
        "a dry run says nothing was deleted"
    );
    assert_eq!(
        the_line(&folder, false),
        format!(
            "mpm-shadow: no lock this run reads names the tool folder {}, so the copies in it that no lock names \
             are deleted; to keep them, pass `--lock <the lock of the repository that needs them>`",
            folder.display()
        ),
        "a real run says the copies go"
    );
}
