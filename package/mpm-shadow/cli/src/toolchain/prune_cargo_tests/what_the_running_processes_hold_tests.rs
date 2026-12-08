//! What:
//! The six controls of a version directory a running process holds:
//! a real child standing inside one,
//! whose version must stay,
//! a process this run cannot describe that started before the version,
//! which lets it go,
//! one that started after it,
//! which keeps it,
//! a version whose birth cannot be read,
//! which stays,
//! one whose two times are the machine's own,
//! which holds the birth read and the boot moment to what the file system and `/proc/stat` answer,
//! and a child standing in a store the account reaches through a symbolic link,
//! whose version must stay as well.
//! Why:
//! A cleanup pass that deletes such a version unlinks the files a running program is reading,
//! so a build in progress fails and a working tool is gone.
//! Issue 6381 records that loss,
//! reproduced by script on a disposable home and store,
//! and beside it a sighting of 2026-11-13:
//! 38 processes of this account running wrapper programs the store no longer held.
//! The owner read the rule as fact
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8219 to 8225):
//! a version a running process holds stays,
//! and a process that hides what it runs keeps a version unless that process started before the version existed.
//! That last clause is the gap the owner accepted
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 18 to 20,
//! "Age rule,
//! gap accepted"),
//! and the second control is the one that carries it.
//! Two of the four states cannot be made on this machine by a fixture,
//! because a version directory's birth and a process's start are the kernel's to give,
//! so the three cases of the comparison go through the seam the read of the process table has
//! (`read_the_table_as` and `a_scan_a_control_named`).
//! Every control runs in a fixture folder of its own and touches neither this workstation's tool folders
//! nor anything outside its own folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-running-processes-hold-tests.ts
//! test('a version a running child stands in stays');
//! test('a hidden process that started before the version lets it go');
//! test('a hidden process that started after the version keeps it');
//! test('a version whose birth cannot be read stays');
//! test('the two times a version made now is judged by are the machine\'s own');
//! test('a version a running child stands in stays when the store is reached through a link');
//! ```

/// Imports what this file uses from `std::fs`,
/// the call that writes a copy and the call that asks whether a copy is there.
/// Why:
/// Every control works on a fixture folder on disk,
/// because the pass judges a copy by reading it,
/// and the question afterwards is what the disk holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root and version directory it builds,
/// and the owned paths it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from './path-types.ts';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child process type and the calls that start it,
/// give it its folder and end it.
/// Why:
/// The first control's evidence is a real program standing inside a version directory,
/// and a program left running after its control is a process the machine keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Imports the marker an install writes last,
/// which is what makes a copy one the walk judges finished.
/// Why:
/// A copy with no marker is kept for want of it whatever the processes do,
/// and a control of a deletion has to hand the pass a copy it judges at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeCompleteMarker } from '../archive-staging.ts';
/// ```
use super::super::archive_staging::write_complete_marker;
/// Imports the rig a control builds:
/// a disposable scope under the build directory,
/// a lock of its own,
/// and fakes that reach no host and no network.
/// Why:
/// Each control runs in a fixture folder of its own,
/// so neither can stand at this workstation's real tool folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rig } from '../fakes.ts';
/// ```
use super::super::fakes::Rig;
/// Imports the cleanup this file holds to its promise,
/// and the two answers a control names in place of this machine's process table,
/// and the guard that arms them.
/// Why:
/// The command itself is what a control drives,
/// so a control that passes says what `prune --toolchain` does,
/// and the seam is how a state no fixture can make is still held to the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pruneToolchain, aScanAControlNamed, readTheTableAs } from '../prune-cargo.ts';
/// ```
use super::super::prune_cargo::{
    a_scan_a_control_named,
    prune_toolchain,
    read_the_table_as,
    the_boot_moment,
};

/// What:
/// The tool every control keeps two finished copies of,
/// on the route a third-party archive installs by.
/// Why:
/// It is the tool the owner's example of this loss names,
/// and a third-party archive tool's directory carries no `current` link,
/// which is the shape the walk over the toolchain root judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TOOL = 'cmake';
/// ```
const THE_TOOL: &str = "cmake";

/// What:
/// The three versions of the tool the store holds,
/// the newest one first.
/// Why:
/// A tool's two newest finished versions stay whatever the processes do,
/// so the copy a control is about has to be a third one below them:
/// with two copies every control of a removal would see nothing removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VERSIONS = ['4.5.2', '4.5.1', '4.5.0'];
/// ```
const THE_VERSIONS: [&str; 3] = ["4.5.2", "4.5.1", "4.5.0"];

/// What:
/// The oldest version of the tool,
/// which is the one copy of it this pass judges and the one every control of a removal is about.
/// Its borrowed sibling `String` would own the text,
/// which a constant never needs.
/// Why:
/// The controls ask about one named copy rather than about "some copy",
/// so a pass that kept or removed the wrong one could not pass them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VERSION_THE_COUNT_LEAVES_OUT = THE_VERSIONS[2];
/// ```
const THE_VERSION_THE_COUNT_LEAVES_OUT: &str = THE_VERSIONS[2];

/// What:
/// A lock whose every row is whole and which names no copy of the tool these controls keep.
/// Why:
/// The copies are what the pass deletes only when no known lock names them,
/// and a lock this build cannot read would stop the pass before it judged anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOCK_THAT_NAMES_NO_COPY_OF_THE_TOOL = '{"schemaVersion":1,"tools":{"cargo:fd-find":{"request":"cargo:fd-find@latest","version":"10.2.0","route":"cargo-binstall"}}}';
/// ```
const A_LOCK_THAT_NAMES_NO_COPY_OF_THE_TOOL: &str = "{\"schemaVersion\":1,\"tools\":{\
     \"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"10.2.0\",\"route\":\
     \"cargo-binstall\"}}}";

/// What:
/// The second a control names as a version directory's birth,
/// in whole seconds of the wall clock.
/// Why:
/// The comparison is made of two times and this is the one that belongs to the version,
/// which a control has to name because the file system of a fixture folder answers its own.
/// The value is a moment of no day in particular,
/// and it is not read from anything:
/// what the controls hold is the order of two times and not either of their sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BIRTH_A_CONTROL_NAMES = 1_000_000;
/// ```
const A_BIRTH_A_CONTROL_NAMES: i64 = 1_000_000;

/// What:
/// The moment a control names as this machine's boot,
/// in whole seconds of the wall clock.
/// Why:
/// A process's start is read in seconds counted from the boot,
/// so a control that names both times names a boot for them to be counted from,
/// and zero leaves the seconds a process started as the times themselves.
/// The value stands for no machine's boot;
/// it makes the two numbers of a control the two times the comparison reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BOOT_A_CONTROL_NAMES = 0;
/// ```
const A_BOOT_A_CONTROL_NAMES: i64 = 0;

/// What:
/// How far from the version's birth a control places the start of the process it cannot describe.
/// Why:
/// The rule is about the order of two times and not about how close they are,
/// and this distance is wide enough that no reading of either at a whole second could turn the order around,
/// which is what makes the two cases of the comparison differ in one fact alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DISTANCE_A_CONTROL_PLACES_A_START_AT = 60;
/// ```
const THE_DISTANCE_A_CONTROL_PLACES_A_START_AT: i64 = 60;

/// What:
/// A program that stands in one folder of a version's directory until its guard drops,
/// and is ended and reaped when it does.
/// Why:
/// The first control's evidence is a real process the kernel reports inside the version directory,
/// and a stand-in child that outlives its control is left behind by a failure
/// and holds the process count of the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AProgramStandingIn { constructor(folder) { this.child = spawn('sleep', ['120'], { cwd: folder }); } [Symbol.dispose]() { this.child.kill(); } }
/// ```
struct AProgramStandingIn {
    /// The program itself.
    child: Child,
}

/// The methods of `AProgramStandingIn`.
impl AProgramStandingIn {
    /// What:
    /// Starts a program whose working folder is `folder`,
    /// so that the kernel reports it standing there.
    /// Why:
    /// A process's working folder is one of the four things that makes the pass keep a version,
    /// and it is the one a person's shell or a build has without holding a file open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(folder: string): AProgramStandingIn {
    ///   return new AProgramStandingIn(spawn('sleep', ['120'], { cwd: folder, stdio: 'ignore' }));
    /// }
    /// ```
    fn start(folder: &Path) -> AProgramStandingIn {
        // What: `sleep` started in `folder`, with no descriptor of this test's own handed to it.
        // Why: it is a program that stays alive without doing anything,
        //  and its three standard streams point nowhere, so it holds no file of the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn('sleep', ['120'], { cwd: folder, stdio: 'ignore' });
        // ```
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
        // Why: a child this test leaves behind holds the process count of the machine.
        let _ended = self.child.kill();
        let _reaped = self.child.wait();
    }
}

/// What:
/// Writes one finished copy of the tool at `version` under `root`,
/// the way an archive install leaves it:
/// the program under `bin`,
/// then the completion marker.
/// Why:
/// A copy the walk does not judge as finished is kept whatever the processes do,
/// so a control of a deletion has to hand the pass a copy it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFinishedCopy(root: string, version: string): void {
///   const directory = join(root, THE_TOOL, version);
///   mkdirSync(join(directory, 'bin'), { recursive: true });
///   writeFileSync(join(directory, 'bin', THE_TOOL), '#!/bin/sh\n');
///   writeCompleteMarker(directory, THE_TOOL, version, '0'.repeat(64));
/// }
/// ```
fn a_finished_copy(
    root: &Path,
    version: &str,
) {
    // What: the version directory itself, `<toolchain root>/<tool>/<version>`.
    // Why: it is the path the marker is written into and the path a control asks about afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(root, THE_TOOL, version);
    // ```
    let directory: PathBuf = root.join(THE_TOOL).join(version);
    // What: the program the copy holds, inside its `bin` directory.
    // Why: a finished archive copy holds the program its row declares, and a copy holding none would be judged by
    //  its marker alone, which is a different shape from the one an install leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = join(directory, 'bin', THE_TOOL);
    // ```
    let program: PathBuf = directory.join("bin").join(THE_TOOL);
    // What: `expect` unwraps a `Result` and panics with the message when it is the failure variant.
    // Why: a fixture folder this test cannot write says the control never ran, and a panic says so where a silent
    //  early return would report the control as passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(program), { recursive: true }); // throws on failure
    // ```
    fs::create_dir_all(program.parent().expect("a parent folder")).expect("make the copy");
    fs::write(&program, "#!/bin/sh\n").expect("write the program");
    // What: the marker an install writes after everything else in the copy was checked, with a digest of zeros,
    //  which is no archive's digest and is what a copy no publish made records.
    // Why: without the marker the pass keeps the copy for want of it and no control of a deletion would see one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeCompleteMarker(directory, THE_TOOL, version, '0'.repeat(64));
    // ```
    write_complete_marker(&directory, THE_TOOL, version, &"0".repeat(64))
        .expect("write the marker");
}

/// What:
/// Whether the copy at `version` is still on disk under `root`.
/// Why:
/// The loss these controls are about is a copy that is gone,
/// so each of them asks the disk rather than the list the pass answered with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCopyIsThere(root: string, version: string): boolean {
///   return existsSync(join(root, THE_TOOL, version));
/// }
/// ```
fn the_copy_is_there(
    root: &Path,
    version: &str,
) -> bool {
    return root.join(THE_TOOL).join(version).is_dir();
}

/// What:
/// Writes the lock of `rig`,
/// which names no copy of the tool these controls keep.
/// Why:
/// The copies are the pass's to delete only when no known lock names them,
/// and a checkout whose own lock is missing refuses the run for that reason instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheLock(rig: Rig): void {
///   writeFileSync(rig.scope.lockFile, A_LOCK_THAT_NAMES_NO_COPY_OF_THE_TOOL);
/// }
/// ```
fn write_the_lock(rig: &Rig) {
    fs::write(&rig.scope.lock_file, A_LOCK_THAT_NAMES_NO_COPY_OF_THE_TOOL).expect("write the lock");
}

/// What:
/// A fixture folder with three finished copies of the tool,
/// a lock that names none of them,
/// and a pass that judges them.
/// Why:
/// Each control needs the same three things before the one fact it is about,
/// and one helper keeps the five from drifting apart in what they stage.
/// Three copies are what leaves the pass a copy to judge,
/// because a tool's two newest finished versions stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFixtureWithThreeFinishedCopies(): { rig: Rig; root: string } {
///   const rig = Rig.new();
///   for (const version of THE_VERSIONS) aFinishedCopy(rig.scope.toolchainRoot, version);
///   writeTheLock(rig);
///   return { rig, root: rig.scope.toolchainRoot };
/// }
/// ```
fn a_fixture_with_three_finished_copies() -> (Rig, PathBuf) {
    // What: the rig of this control's own, which is one disposable folder under the build directory.
    // Why: no control of a deletion may stand at this workstation's real tool folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root the copies stand under.
    // Why: the writes and the questions afterwards both name it, and it is the rig's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    for version in THE_VERSIONS {
        a_finished_copy(&root, version);
    }
    write_the_lock(&rig);
    // What: the rig and its root, which every control hands to the pass and to its own questions.
    // Why: the rig holds the scope and the fakes, and the root is the folder the copies are in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rig, root };
    // ```
    return (rig, root);
}

/// What:
/// The scan a control names for a process this run cannot describe,
/// whose start is `the_distance_from_the_birth` seconds from `A_BIRTH_A_CONTROL_NAMES`.
/// Why:
/// The three cases of the comparison differ in two facts alone,
/// when that process started and whether the version's birth can be read,
/// so one builder states what each of them holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScanWithAHiddenProcessStartedAt(theStart: number, birth: number | undefined) { ... }
/// ```
fn a_scan_with_a_hidden_process_started_at(
    the_start: i64,
    the_birth: Option<i64>,
) -> super::super::prune_cargo::WhatTheRunningProcessesHold {
    // What: one answer for a whole pass: no path any process holds, one process this run cannot describe whose
    //  start is `the_start` seconds from the boot the control names, that boot, and the birth the control names.
    // Why: it is every answer the comparison reads, named once, so the differences between the controls are the
    //  facts each of them is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return aScanAControlNamed([], [theStart], 1, 0, A_BOOT_A_CONTROL_NAMES, birth === undefined ? undefined : birth);
    // ```
    return a_scan_a_control_named(
        Vec::new(),
        vec![Some(the_start)],
        1,
        0,
        Some(A_BOOT_A_CONTROL_NAMES),
        Some(the_birth),
    );
}

/// What:
/// A real child standing inside one version directory,
/// three finished copies of the tool,
/// and a `prune --toolchain` run.
/// The copy the child stands in is still there,
/// and the pass names no copy at all,
/// because the one it would judge is the one the child holds.
/// Why:
/// A removal unlinks the files the program is reading,
/// so a build in progress fails and a working tool is gone;
/// this is the state a real run met on 2026-11-13 (issue 6381),
/// and no control on `main` drove it.
/// This control is the rule's first half with nothing named by hand:
/// the kernel reports the child's working folder inside the copy,
/// and the pass reads that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rig, root } = aFixtureWithThreeFinishedCopies();
/// using child = AProgramStandingIn.start(join(root, THE_TOOL, THE_VERSION_THE_COUNT_LEAVES_OUT, 'bin'));
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(theCopyIsThere(root, THE_VERSION_THE_COUNT_LEAVES_OUT)).toBe(true);
/// expect(removed).toHaveLength(0);
/// ```
#[test]
fn a_version_a_running_child_stands_in_stays() {
    // What: the fixture folder of this control, holding the toolchain root, three finished copies and the lock.
    // Why: no control of a deletion may stand at this workstation's real tool folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { rig, root } = aFixtureWithThreeFinishedCopies();
    // ```
    let (rig, root) = a_fixture_with_three_finished_copies();
    // What: the directory of the copy the child stands in, which is the copy that must stay.
    // Why: the child is started in a folder of it, so the kernel reports that copy as one a process uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldVersionDirectory = join(root, THE_TOOL, THE_VERSION_THE_COUNT_LEAVES_OUT);
    // ```
    let held_version_directory: PathBuf =
        root.join(THE_TOOL).join(THE_VERSION_THE_COUNT_LEAVES_OUT);
    // What: the program standing inside that copy, ended when this control's body leaves.
    // Why: the kernel's answer about where a process stands is what the pass reads, so the process has to be real.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using standing = AProgramStandingIn.start(heldVersionDirectory);
    // ```
    let standing: AProgramStandingIn =
        AProgramStandingIn::start(&held_version_directory.join("bin"));
    // What: every path this run removed, which must not name the copy the child is standing in.
    // Why: the copy the count would delete is the one the child holds, so a pass that names it has taken the files
    //  a running program is reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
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
    // What: the program is still running, which is what the held copy was kept for.
    // Why: a control whose child had already ended would prove that the pass deletes a copy no process holds,
    //  which is the answer `main` already gives.
    assert!(
        standing.child.id() > 0,
        "the program that stands in the held copy is alive while the pass judges it"
    );
}

/// What:
/// A process this run cannot describe that started a minute before the version was born,
/// three finished copies of the tool,
/// and a `prune --toolchain` run that removes the one copy this pass judges.
/// Why:
/// This is the gap the owner accepted:
/// "Age rule,
/// gap accepted",
/// for "every version kept for the hidden processes or something narrower"
/// (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
/// lines 18 to 20).
/// A process that started before a version directory existed is taken not to have opened it,
/// and the pass is allowed to delete it;
/// the next pass judges whatever it holds again.
/// The two times are named through the seam over what the scan read,
/// because a process that hides its own record,
/// and a start on either side of a version's birth,
/// are states no fixture on this machine can make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rig, root } = aFixtureWithThreeFinishedCopies();
/// using scan = readTheTableAs(aScanWithAHiddenProcessStartedAt(A_BIRTH_A_CONTROL_NAMES - THE_DISTANCE, A_BIRTH_A_CONTROL_NAMES));
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toHaveLength(1);
/// expect(theCopyIsThere(root, THE_VERSION_THE_COUNT_LEAVES_OUT)).toBe(false);
/// ```
#[test]
fn a_hidden_process_that_started_before_the_version_lets_it_go() {
    // What: the fixture folder of this control, of its own, so no other control's copies are read.
    // Why: one control's deletion must not be readable as another's decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { rig, root } = aFixtureWithThreeFinishedCopies();
    // ```
    let (rig, root) = a_fixture_with_three_finished_copies();
    // What: the armed answer of the process table, dropped when this control's body leaves.
    // Why: the read is what the pass asks, so the case is one the pass cannot tell from a real hidden process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanWithAHiddenProcessStartedAt(...));
    // ```
    let _scan = read_the_table_as(a_scan_with_a_hidden_process_started_at(
        A_BIRTH_A_CONTROL_NAMES - THE_DISTANCE_A_CONTROL_PLACES_A_START_AT,
        Some(A_BIRTH_A_CONTROL_NAMES),
    ));
    // What: every path the pass removed, which must be the one copy it judges.
    // Why: a process that started before the version existed is no reason to keep it, and that is the gap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no copy of the tool leaves the pass its own answer");
    assert_eq!(
        removed,
        vec![root.join(THE_TOOL).join(THE_VERSION_THE_COUNT_LEAVES_OUT)],
        "a process that started before the version existed keeps no copy: {removed:?}"
    );
    assert!(
        !the_copy_is_there(&root, THE_VERSION_THE_COUNT_LEAVES_OUT),
        "the copy whose birth is later than the hidden process's start goes, which is the accepted gap: \
         {removed:?}"
    );
    for version in [THE_VERSIONS[0], THE_VERSIONS[1]] {
        assert!(
            the_copy_is_there(&root, version),
            "the tool's two newest finished copies stay whatever the processes do: {version} {removed:?}"
        );
    }
}

/// What:
/// A process this run cannot describe that started a minute after the version was born,
/// three finished copies of the tool,
/// and a `prune --toolchain` run that removes nothing.
/// Why:
/// Such a process may have opened the version after its own start,
/// so the files it might be reading have to stay:
/// this is the half of the owner's answer that the gap does not cover
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// lines 8219 to 8225).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rig, root } = aFixtureWithThreeFinishedCopies();
/// using scan = readTheTableAs(aScanWithAHiddenProcessStartedAt(A_BIRTH_A_CONTROL_NAMES + THE_DISTANCE, A_BIRTH_A_CONTROL_NAMES));
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toHaveLength(0);
/// expect(theCopyIsThere(root, THE_VERSIONS[0])).toBe(true);
/// ```
#[test]
fn a_hidden_process_that_started_after_the_version_keeps_it() {
    // What: the fixture folder of this control, of its own.
    // Why: the copies it asks about are its own, so the answer cannot come from another control's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { rig, root } = aFixtureWithThreeFinishedCopies();
    // ```
    let (rig, root) = a_fixture_with_three_finished_copies();
    // What: the armed answer of the process table, whose one hidden process started after the version was born.
    // Why: such a process may hold the version, so the pass must keep it and say it removed nothing.
    let _scan = read_the_table_as(a_scan_with_a_hidden_process_started_at(
        A_BIRTH_A_CONTROL_NAMES + THE_DISTANCE_A_CONTROL_PLACES_A_START_AT,
        Some(A_BIRTH_A_CONTROL_NAMES),
    ));
    // What: every path the pass removed, which must be none.
    // Why: a copy a process may hold is no copy this pass deletes, and the list is how the pass says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no copy of the tool leaves the pass its own answer");
    assert!(
        removed.is_empty(),
        "a process that may hold the copy keeps it, so nothing is removed: {removed:?}"
    );
    for version in THE_VERSIONS {
        assert!(
            the_copy_is_there(&root, version),
            "the copy a hidden process may hold stays: {version} {removed:?}"
        );
    }
}

/// What:
/// A version directory whose birth cannot be read,
/// a process this run cannot describe that started long before it,
/// three finished copies of the tool,
/// and a `prune --toolchain` run that removes nothing.
/// Why:
/// The comparison needs both times,
/// and a version nobody can place in time is not one an older process is proved not to hold:
/// the owner's answer keeps what it cannot judge,
/// as this command already does for a copy whose finish does not show.
/// A file system that reports no birth is a state no fixture folder on this machine can make,
/// so the seam names the answer that read gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rig, root } = aFixtureWithThreeFinishedCopies();
/// using scan = readTheTableAs(aScanWithAHiddenProcessStartedAt(A_BIRTH_A_CONTROL_NAMES - THE_DISTANCE, undefined));
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toHaveLength(0);
/// ```
#[test]
fn a_version_whose_birth_cannot_be_read_stays() {
    // What: the fixture folder of this control, of its own.
    // Why: one control's copies and one control's armed answer never meet another's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { rig, root } = aFixtureWithThreeFinishedCopies();
    // ```
    let (rig, root) = a_fixture_with_three_finished_copies();
    // What: the armed answer of the process table, whose hidden process started before the version,
    //  and whose birth nothing reports.
    // Why: the start alone would let the copies go, so what keeps them is the missing birth and nothing else.
    let _scan = read_the_table_as(a_scan_with_a_hidden_process_started_at(
        A_BIRTH_A_CONTROL_NAMES - THE_DISTANCE_A_CONTROL_PLACES_A_START_AT,
        None,
    ));
    // What: every path the pass removed, which must be none.
    // Why: a version whose birth cannot be read is a version this pass keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no copy of the tool leaves the pass its own answer");
    assert!(
        removed.is_empty(),
        "a version whose birth cannot be read stays, so nothing is removed: {removed:?}"
    );
    for version in THE_VERSIONS {
        assert!(
            the_copy_is_there(&root, version),
            "the copy whose birth nothing reports stays: {version} {removed:?}"
        );
    }
}

/// What:
/// The start a control names as one no machine has reached,
/// in whole seconds since the boot.
/// Why:
/// A version directory of a fixture is made now,
/// so any start the machine can report is either near its birth or long before it,
/// and a start this far past the boot places a process after every version this test can make,
/// which is the case that keeps the version whatever second the two readings fall in.
/// The value is made up and stands for no program's output:
/// what it holds is the order of two times,
/// and no length of time is claimed by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_START_NO_MACHINE_HAS_REACHED = 2_147_483_647;
/// ```
const A_START_NO_MACHINE_HAS_REACHED: i64 = 2_147_483_647;

/// What:
/// Three finished copies of the tool,
/// and the pass asked about them with the two times this machine states itself:
/// a process that started at the boot lets the one copy this pass judges go,
/// and a process that started after any version this test can make keeps it.
/// Why:
/// The three seam controls name a birth and a boot moment of their own,
/// so nothing yet holds the birth `statx(2)` really reports,
/// the boot moment `/proc/stat` really records,
/// and the arithmetic between them.
/// This control names no birth and no boot moment:
/// it reads both from the machine and asks the pass through the real files,
/// which is the one thing a fixture folder can prove about that half of the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rig, root } = aFixtureWithThreeFinishedCopies();
/// const bootMoment = theBootMoment();
/// readTheTableAs(aScanAControlNamed([], [0], bootMoment, undefined));
/// expect(pruneToolchain(rig.scope, rig.runner, [], false)).toHaveLength(1);
/// readTheTableAs(aScanAControlNamed([], [A_START_NO_MACHINE_HAS_REACHED], bootMoment, undefined));
/// expect(pruneToolchain(rig.scope, rig.runner, [], false)).toHaveLength(0);
/// ```
#[test]
fn the_two_times_a_version_made_now_is_judged_by_are_the_machines_own() {
    // What: the boot moment this machine records, which is the one reading that turns a start into a
    //  wall-clock second.
    // Why: a control that typed a boot moment would prove nothing about the reading the pass makes in the
    //  field, and the machine's own answer is what the comparison is written against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theMachinesBootMoment = theBootMoment();
    // ```
    let the_machines_boot_moment: i64 =
        the_boot_moment().expect("this machine's own table reports the moment it booted");
    // What: the fixture folder of this control, holding three finished copies and the lock.
    // Why: the copy the count leaves out is what the two cases of the comparison are asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { rig, root } = aFixtureWithThreeFinishedCopies();
    // ```
    let (rig, root) = a_fixture_with_three_finished_copies();
    // What: the pass, driving the armed answer whose one hidden process started at the boot.
    // Why: the boot is a whole second in the past of every version directory a fixture can make,
    //  so the version goes, and the copies are asked for on disk afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // {
    //   using scan = readTheTableAs(aScanAControlNamed([], [0], theMachinesBootMoment, undefined));
    //   const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    //   expect(theCopyIsThere(root, THE_VERSION_THE_COUNT_LEAVES_OUT)).toBe(false);
    // }
    // ```
    {
        let _at_the_boot = read_the_table_as(a_scan_a_control_named(
            Vec::new(),
            vec![Some(0)],
            1,
            0,
            Some(the_machines_boot_moment),
            None,
        ));
        let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
            .expect("a lock that names no copy of the tool leaves the pass its own answer");
        assert_eq!(
            removed,
            vec![root.join(THE_TOOL).join(THE_VERSION_THE_COUNT_LEAVES_OUT)],
            "a process that started at the boot is before a version made now, whose birth is read by \
             statx: {removed:?}"
        );
    }
    // What: the copy the case above removed, written back for the second case.
    // Why: one control asks two questions of the same fixture folder, so the folder is restaged rather
    //  than shared with another control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const version of THE_VERSIONS) aFinishedCopy(root, version);
    // ```
    for version in THE_VERSIONS {
        a_finished_copy(&root, version);
    }
    // What: the pass, driving the armed answer whose one hidden process started after any version this
    //  test can make.
    // Why: such a process may hold the copy, so the pass keeps it, and the birth it compared against is
    //  the one the file system reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // {
    //   using scan = readTheTableAs(aScanAControlNamed([], [A_START_NO_MACHINE_HAS_REACHED], theMachinesBootMoment, undefined));
    //   const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    //   expect(removed).toHaveLength(0);
    // }
    // ```
    {
        let _after_every_version = read_the_table_as(a_scan_a_control_named(
            Vec::new(),
            vec![Some(A_START_NO_MACHINE_HAS_REACHED)],
            1,
            0,
            Some(the_machines_boot_moment),
            None,
        ));
        let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
            .expect("a lock that names no copy of the tool leaves the pass its own answer");
        assert!(
            removed.is_empty(),
            "a process that started after the version keeps the copies, whatever the file system \
             reported for their birth: {removed:?}"
        );
        for version in THE_VERSIONS {
            assert!(
                the_copy_is_there(&root, version),
                "the copy stays while a hidden process may hold it: {version} {removed:?}"
            );
        }
    }
    // What: the boot moment this machine gave, asked about once, so a machine that reports none is named
    //  where the test reads it rather than as a mismatch of the copies.
    // Why: nothing else in this control reads that number, and a person reading a failure needs to know it
    //  was there.
    assert!(
        the_machines_boot_moment > 0,
        "the boot moment this machine records is a moment of the wall clock: {the_machines_boot_moment}"
    );
}

/// What:
/// The three versions of the tool the control of a store reached through a link keeps,
/// the newest one first.
/// Why:
/// A tool's two newest finished copies stay whatever this pass does,
/// so a control that holds the copy a running process stands in has to hold a third version,
/// which is the only one this pass would otherwise delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VERSIONS_OF_THE_LINKED_STORE = ['4.6.2', '4.6.1', '4.6.0'];
/// ```
const THE_VERSIONS_OF_THE_LINKED_STORE: [&str; 3] = ["4.6.2", "4.6.1", "4.6.0"];

/// What:
/// The version of that store a running child stands in,
/// which is its oldest copy and so the one this pass judges.
/// Why:
/// The control asks about one named copy rather than about "some copy",
/// so a pass that kept the two newest ones alone could not pass it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES = THE_VERSIONS_OF_THE_LINKED_STORE[2];
/// ```
const THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES: &str = THE_VERSIONS_OF_THE_LINKED_STORE[2];

/// What:
/// A fixture whose store this account reaches through a symbolic link:
/// three finished copies under `<home>/.local/share/monochromatic-dev/toolchain` as `HOME` spells it,
/// `HOME` itself being a link to the folder that physically holds it,
/// and a lock that names no copy of the tool.
/// Why:
/// A machine whose home is a link (Fedora Atomic's `/home` to `/var/home`) hands every program one spelling
/// of the store and the kernel another,
/// and a pass that compares the two without resolving either finds nothing it should keep.
/// The three copies are what leaves this pass a copy to judge,
/// because a tool's two newest finished versions stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFixtureWhoseStoreIsReachedThroughALink(): { rig: Rig; root: string } {
///   const [rig] = Rig.throughSymlinkedHome();
///   for (const version of THE_VERSIONS_OF_THE_LINKED_STORE) aFinishedCopy(rig.scope.toolchainRoot, version);
///   writeTheLock(rig);
///   return { rig, root: rig.scope.toolchainRoot };
/// }
/// ```
fn a_fixture_whose_store_is_reached_through_a_link() -> (Rig, PathBuf) {
    // What: the rig whose `HOME` is spelled through a link, which is the whole subject here.
    // Why: a fixture with a physical home would compare one spelling with itself and prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [rig] = Rig.throughSymlinkedHome();
    // ```
    let (rig, _canonical_home): (Rig, PathBuf) = Rig::through_symlinked_home();
    // What: the store as the account spells it, which is the shape a symbolic link stands above.
    // Why: the copies and the questions afterwards both name it, and it is the rig's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    for version in THE_VERSIONS_OF_THE_LINKED_STORE {
        a_finished_copy(&root, version);
    }
    write_the_lock(&rig);
    // What: the rig and the store's spelling, which the control hands to the pass and to its own questions.
    // Why: the rig holds the scope and the fakes, and the root is where the copies stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rig, root };
    // ```
    return (rig, root);
}

/// What:
/// A real child standing inside the oldest copy of a store this account reaches through a symbolic link,
/// three finished copies of the tool,
/// and a `prune --toolchain` run.
/// The copy the child stands in is still there and the pass does not name it.
/// Why:
/// The kernel reports the physical path of a process's working folder and the pass compares it with the
/// toolchain root as the scope builds it,
/// which the data home under a link leaves unresolved;
/// the two then share no prefix and a copy a running program is reading would be unlinked under it.
/// No run has met it:
/// on this machine the data home's path is its own resolved form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rig, root } = aFixtureWhoseStoreIsReachedThroughALink();
/// const held = join(root, THE_TOOL, THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES);
/// using standing = AProgramStandingIn.start(join(held, 'bin'));
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(theCopyIsThere(root, THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES)).toBe(true);
/// expect(removed.includes(held)).toBe(false);
/// ```
#[test]
fn a_version_a_running_child_stands_in_stays_when_the_store_is_reached_through_a_link() {
    // What: the fixture folder of this control, whose home is a link to the folder that holds the store.
    // Why: no control of a deletion may stand at this workstation's real tool folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { rig, root } = aFixtureWhoseStoreIsReachedThroughALink();
    // ```
    let (rig, root) = a_fixture_whose_store_is_reached_through_a_link();
    // What: the oldest copy of the tool, which is the one this pass judges and the one the child stands in.
    // Why: the two newest finished copies stay by count, so this is the copy whose loss the control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = join(root, THE_TOOL, THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES);
    // ```
    let held: PathBuf = root
        .join(THE_TOOL)
        .join(THE_VERSION_OF_THE_LINKED_STORE_THAT_GOES);
    // What: the program standing inside that copy, ended when this control's body leaves.
    // Why: the kernel's answer about where a process stands is what the pass reads, so the process is real.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using standing = AProgramStandingIn.start(join(held, 'bin'));
    // ```
    let standing: AProgramStandingIn = AProgramStandingIn::start(&held.join("bin"));
    // What: every path the pass removed, which must not name the copy the child is standing in.
    // Why: the pass's own answer is the whole question: a copy it did not name is a copy it did not take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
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
    // What: the program is still running, which is what the held copy was kept for.
    // Why: a child that had already ended would prove only that the pass deletes a copy no process holds.
    assert!(
        standing.child.id() > 0,
        "the program that stands in the held copy is alive while the pass judges it"
    );
}
