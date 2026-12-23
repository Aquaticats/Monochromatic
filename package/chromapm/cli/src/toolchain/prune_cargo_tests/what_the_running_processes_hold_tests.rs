//! What:
//! The controls of a version directory a running process holds:
//! a real child standing inside one,
//! whose version must stay,
//! a child standing in a store reached through a symbolic link,
//! whose version must stay as well,
//! and a file lock held on a file inside a copy,
//! which keeps that copy.
//! Why:
//! A cleanup pass that deletes such a version unlinks the files a running program is reading,
//! so a build in progress fails and a working tool is gone.
//! Issue 6381 records that loss,
//! reproduced by script on a disposable home and store,
//! and beside it a sighting of 2026-11-13:
//! 38 processes of this account running wrapper programs the store no longer held.
//! The owner decided on 2026-12-23 that only readable evidence a process uses a copy keeps it:
//! the program,
//! the working folder,
//! an open descriptor,
//! a mapping,
//! a held lock or a command line naming a path.
//! Every control runs in a fixture folder of its own and touches neither this workstation's tool folders
//! nor anything outside its own folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-running-processes-hold-tests.ts
//! test('a version a running child stands in stays');
//! test('a version a running child stands in stays when the store is reached through a link');
//! test('a locked file inside a copy keeps that copy');
//! ```

/// Imports what this file uses from `std::fs`,
/// the call that writes a copy and the call that asks whether a copy is there.
use std::fs;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root and version directory it builds,
/// and the owned paths it keeps.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child process type and the calls that start it,
/// give it its folder and end it.
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Imports the marker an install writes last,
/// which is what makes a copy one the walk judges finished.
use super::super::archive_staging::write_complete_marker;
/// Imports the rig a control builds:
/// a disposable scope under the build directory,
/// a lock of its own,
/// and fakes that reach no host and no network.
use super::super::fakes::Rig;
/// Imports the cleanup this file holds to its promise,
/// the answer a control names in place of this machine's process table,
/// the lock a control names as held,
/// and the guard that arms the answer.
use super::super::prune_cargo::{
    a_lock_on,
    a_scan_a_control_named,
    prune_toolchain,
    read_the_table_as,
};

/// What:
/// The tool every control keeps three finished copies of,
/// on the route a third-party archive installs by.
const THE_TOOL: &str = "cmake";

/// What:
/// The three versions of the tool the store holds,
/// the newest one first.
const THE_VERSIONS: [&str; 3] = ["4.5.2", "4.5.1", "4.5.0"];

/// What:
/// The oldest version of the tool,
/// which is the one copy of it this pass judges.
const THE_VERSION_THE_COUNT_LEAVES_OUT: &str = THE_VERSIONS[2];

/// What:
/// A lock whose every row is whole and which names no copy of the tool these controls keep.
const A_LOCK_THAT_NAMES_NO_COPY_OF_THE_TOOL: &str = "{\"schemaVersion\":1,\"tools\":{\
     \"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"10.2.0\",\"route\":\
     \"cargo-binstall\"}}}";

/// What:
/// A program that stands in one folder of a version's directory until its guard drops,
/// and is ended and reaped when it does.
struct AProgramStandingIn {
    /// The program itself.
    child: Child,
}

/// The methods of `AProgramStandingIn`.
impl AProgramStandingIn {
    /// What:
    /// Starts a program whose working folder is `folder`,
    /// so that the kernel reports it standing there.
    fn start(folder: &Path) -> AProgramStandingIn {
        // What: `sleep` started in `folder`, with no descriptor of this test's own handed to it.
        let child: Child = Command::new("sleep")
            .arg("120")
            .current_dir(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("a program that stands in the version directory");
        return AProgramStandingIn {
            child,
        };
    }
}

/// Ends the program when the guard leaves,
/// so no control leaves a process behind it.
impl Drop for AProgramStandingIn {
    /// Ends and reaps the program.
    fn drop(&mut self) {
        // What: `kill` ends the program and `wait` takes the number back, so nothing of it is left running.
        let _ended = self.child.kill();
        let _reaped = self.child.wait();
    }
}

/// What:
/// Writes one finished copy of the tool at `version` under `root`,
/// the way an archive install leaves it.
fn a_finished_copy(
    root: &Path,
    version: &str,
) {
    let directory: PathBuf = root.join(THE_TOOL).join(version);
    let program: PathBuf = directory.join("bin").join(THE_TOOL);
    fs::create_dir_all(program.parent().expect("a parent folder")).expect("make the copy");
    fs::write(&program, "#!/bin/sh\n").expect("write the program");
    write_complete_marker(&directory, THE_TOOL, version, &"0".repeat(64))
        .expect("write the marker");
}

/// What:
/// Whether the copy at `version` is still on disk under `root`.
fn the_copy_is_there(
    root: &Path,
    version: &str,
) -> bool {
    return root.join(THE_TOOL).join(version).is_dir();
}

/// What:
/// Writes the lock of `rig`,
/// which names no copy of the tool these controls keep.
fn write_the_lock(rig: &Rig) {
    fs::write(&rig.scope.lock_file, A_LOCK_THAT_NAMES_NO_COPY_OF_THE_TOOL).expect("write the lock");
}

/// What:
/// A fixture folder with three finished copies of the tool,
/// a lock that names none of them,
/// and a pass that judges them.
fn a_fixture_with_three_finished_copies() -> (Rig, PathBuf) {
    let rig: Rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    for version in THE_VERSIONS {
        a_finished_copy(&root, version);
    }
    write_the_lock(&rig);
    return (rig, root);
}

/// What:
/// A real child standing inside one version directory,
/// three finished copies of the tool,
/// and a `store prune` run.
/// The copy the child stands in is still there,
/// and the pass names no copy at all.
#[test]
fn a_version_a_running_child_stands_in_stays() {
    let (rig, root) = a_fixture_with_three_finished_copies();
    let held_version_directory: PathBuf =
        root.join(THE_TOOL).join(THE_VERSION_THE_COUNT_LEAVES_OUT);
    let standing: AProgramStandingIn =
        AProgramStandingIn::start(&held_version_directory.join("bin"));
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no copy of the tool leaves the pass its own answer");
    assert!(
        the_copy_is_there(&root, THE_VERSION_THE_COUNT_LEAVES_OUT),
        "the copy a running child stands in stays: {removed:?}"
    );
    assert!(
        removed.is_empty(),
        "the only copy this pass would judge is the one the child holds, so it names none: {removed:?}"
    );
    assert!(
        standing.child.id() > 0,
        "the program that stands in the held copy is alive while the pass judges it"
    );
}

/// What:
/// The three versions of the tool the control of a store reached through a link keeps,
/// the newest one first.
const THE_VERSIONS_OF_THE_LINKED_STORE: [&str; 3] = ["4.6.2", "4.6.1", "4.6.0"];

/// What:
/// The version of that store a running child stands in,
/// which is its oldest copy and so the one this pass judges.
const THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES: &str = THE_VERSIONS_OF_THE_LINKED_STORE[2];

/// What:
/// A fixture whose store this account reaches through a symbolic link,
/// three finished copies,
/// and a lock that names no copy of the tool.
fn a_fixture_whose_store_is_reached_through_a_link() -> (Rig, PathBuf) {
    let (rig, _canonical_home): (Rig, PathBuf) = Rig::through_symlinked_home();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    for version in THE_VERSIONS_OF_THE_LINKED_STORE {
        a_finished_copy(&root, version);
    }
    write_the_lock(&rig);
    return (rig, root);
}

/// What:
/// A real child standing inside the oldest copy of a store this account reaches through a symbolic link,
/// three finished copies of the tool,
/// and a `store prune` run.
/// The copy the child stands in is still there and the pass does not name it.
#[test]
fn a_version_a_running_child_stands_in_stays_when_the_store_is_reached_through_a_link() {
    let (rig, root) = a_fixture_whose_store_is_reached_through_a_link();
    let held: PathBuf = root
        .join(THE_TOOL)
        .join(THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES);
    let standing: AProgramStandingIn = AProgramStandingIn::start(&held.join("bin"));
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no copy of the tool leaves the pass its own answer");
    assert!(
        the_copy_is_there(&root, THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES),
        "the copy a running child stands in stays though the store is reached through a link: {removed:?}"
    );
    assert!(
        !removed.contains(&held),
        "the pass names no copy a running child holds, whatever spelling the account reaches the store by: \
         {removed:?}"
    );
    assert!(
        standing.child.id() > 0,
        "the program that stands in the held copy is alive while the pass judges it"
    );
}

/// What:
/// A file lock the kernel reports as held on a file inside the oldest copy,
/// three finished copies of the tool,
/// and a `store prune` run.
/// The locked copy stays and the pass names no copy at all.
/// Why:
/// A lock on a file inside a copy is readable evidence that some process uses that copy,
/// and no process of this fixture runs from it or stands in it.
#[test]
fn a_locked_file_inside_a_copy_keeps_that_copy() {
    let (rig, root) = a_fixture_with_three_finished_copies();
    let held: PathBuf = root.join(THE_TOOL).join(THE_VERSION_THE_COUNT_LEAVES_OUT);
    let locked_file: PathBuf = held.join("locked-by-a-process");
    fs::write(&locked_file, "in use\n").expect("write a file a process can lock");
    let lock = a_lock_on(&locked_file).expect("the locked file has a device and inode");
    let _scan = read_the_table_as(a_scan_a_control_named(Vec::new(), vec![lock]));
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no copy of the tool leaves the pass its own answer");
    assert!(
        the_copy_is_there(&root, THE_VERSION_THE_COUNT_LEAVES_OUT),
        "a copy holding a locked file stays: {removed:?}"
    );
    assert!(
        removed.is_empty(),
        "the only copy this pass would judge holds the locked file, so it names none: {removed:?}"
    );
}
