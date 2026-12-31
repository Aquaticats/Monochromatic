//! What:
//! The two controls of a lock row this build cannot read:
//! such a row stops `store prune` before it deletes anything and the refusal names the file and the row,
//! and a lock whose rows are whole still lets the pass remove a copy of a tool no lock names.
//! Why:
//! The owner answered on 2026-11-15 that a damaged row in a lock file makes the whole file unreadable and is named
//! (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 30 to 32),
//! and every reader of one lock's text skipped such a row,
//! so the tool it names was judged as one no lock names
//! and every finished copy of it went,
//! the version the lock asks for among them.
//! The second control holds the other half of the same rule:
//! a lock whose rows are all whole is still read as naming nothing for a tool it leaves out,
//! so the refusal is about damage and not about every tool a lock does not name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-row-of-a-lock-this-build-cannot-read-tests.ts
//! test('a lock row this build cannot read keeps every version and names the file and the row');
//! test('a lock whose rows are whole lets the pass remove a copy of a tool no lock names');
//! ```

/// Imports what this file uses from `std::fs`,
/// the call that writes a copy's program and the call that writes a lock.
/// Why:
/// Both controls work on a fixture folder on disk,
/// because the pass judges a copy by reading it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root a helper writes under,
/// and the owned path of a copy's program.
/// Why:
/// The helper below is handed the root it writes into and builds every path from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from './path-types.ts'; // no 1:1 equivalent: TS paths are plain strings
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports the marker an install writes last,
/// which is what makes a copy a finished one.
/// Why:
/// A copy with no marker is kept for want of it,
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
/// Imports the cleanup this file holds to its promise.
/// Why:
/// It is the command itself,
/// not a helper of it,
/// so a control that passes says what `store prune` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pruneToolchain } from '../prune-cargo.ts';
/// ```
use super::super::prune_cargo::{
    a_scan_that_holds_nothing,
    prune_toolchain,
    read_the_table_as,
};

/// What:
/// The tool both controls keep two finished copies of,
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
/// The two versions of the tool the store holds,
/// the newer one first,
/// which is the one a whole row of the lock would name.
/// Why:
/// The loss needs two finished copies:
/// one the lock asks for and removes with the rest,
/// and one no lock names,
/// which a whole row's lock would remove on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VERSIONS = ['4.5.1', '4.5.0'];
/// ```
const THE_VERSIONS: [&str; 2] = ["4.5.1", "4.5.0"];

/// What:
/// A third version of the same tool,
/// older than the two above,
/// which the keep rule leaves out and a whole lock therefore lets the pass remove.
/// Its borrowed sibling `String` would own the text,
/// which a constant never needs.
/// Why:
/// The two newest finished versions of a tool stay whatever the locks say,
/// so a control of a removal needs a copy below them,
/// and this is that copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_VERSION_THE_COUNT_LEAVES_OUT = '4.4.0';
/// ```
const A_VERSION_THE_COUNT_LEAVES_OUT: &str = "4.4.0";

/// What:
/// A lock whose row for the tool is a text where the row's object belongs.
/// Why:
/// This is the damage the owner's answer is about,
/// and a reader of the text that asks such a row for its `route` gets nothing back,
/// which is how the tool came to be judged as one no lock names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOCK_WHOSE_ROW_IS_A_TEXT = '{"schemaVersion":1,"tools":{"cmake":"4.5.1"}}';
/// ```
const A_LOCK_WHOSE_ROW_IS_A_TEXT: &str = "{\"schemaVersion\":1,\"tools\":{\"cmake\":\"4.5.1\"}}";

/// What:
/// A lock whose every row is whole,
/// naming a tool of another route and no row for the tool this file keeps copies of.
/// Why:
/// It is the state the refusal must not touch:
/// a lock that is whole and simply does not name a tool is the lock's own answer,
/// and what no lock names is what the pass deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOCK_WHOSE_ROWS_ARE_WHOLE = '{"schemaVersion":1,"tools":{"cargo:fd-find":{"request":"cargo:fd-find@latest","version":"10.2.0","route":"cargo-binstall"}}}';
/// ```
const A_LOCK_WHOSE_ROWS_ARE_WHOLE: &str = "{\"schemaVersion\":1,\"tools\":{\
     \"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"10.2.0\",\"route\":\
     \"cargo-binstall\"}}}";

/// What:
/// Writes one finished copy of the tool at `version` under `root`,
/// the way an archive install leaves it:
/// the program under `bin`,
/// then the completion marker.
/// Why:
/// A copy the walk does not judge as finished is kept whatever the locks say,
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
/// Whether both copies this file keeps are still on disk under `root`.
/// Why:
/// The loss the control is about is a copy that is gone,
/// so the control asks the disk rather than the list the pass answered with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bothCopiesAreThere(root: string): boolean {
///   return THE_VERSIONS.every((version) => existsSync(join(root, THE_TOOL, version)));
/// }
/// ```
fn both_copies_are_there(root: &Path) -> bool {
    // What: `all` over the two versions, asking the file system about each copy's own path.
    // Why: one surviving copy is the whole tool gone for the version a person runs, so the control needs both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return THE_VERSIONS.every((version) => existsSync(join(root, THE_TOOL, version)));
    // ```
    return THE_VERSIONS
        .iter()
        .all(|version| return root.join(THE_TOOL).join(version).is_dir());
}

/// What:
/// Writes the lock of `rig` with `text`,
/// which is the lock this run reads as its own.
/// Why:
/// The damaged row has to stand in a lock the run reads,
/// and a checkout whose own lock is missing refuses the run for that reason instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheLock(rig: Rig, text: string): void {
///   writeFileSync(rig.scope.lockFile, text);
/// }
/// ```
fn write_the_lock(
    rig: &Rig,
    text: &str,
) {
    fs::write(&rig.scope.lock_file, text).expect("write the lock");
}

/// What:
/// A lock whose row for a tool is a text where the row's object belongs,
/// two finished copies of that tool,
/// and a `store prune` run.
/// The refusal names the file and the row,
/// and both copies are still there.
/// Why:
/// Read as no row at all,
/// the lock names the tool nowhere,
/// so the walk over the toolchain root judges both copies and removes them,
/// the version the lock itself asks for among them:
/// a working tool lost to one damaged row.
/// This is the control of the rule that one bad row makes the whole file unreadable and is named,
/// which the owner chose on 2026-11-15 and which no control on `main` drove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new();
/// const root = rig.scope.toolchainRoot;
/// for (const version of THE_VERSIONS) aFinishedCopy(root, version);
/// writeTheLock(rig, A_LOCK_WHOSE_ROW_IS_A_TEXT);
/// expect(() => pruneToolchain(rig.scope, rig.runner, [], false)).toThrow(/is not an object/);
/// expect(bothCopiesAreThere(root)).toBe(true);
/// ```
#[test]
fn a_lock_row_this_build_cannot_read_keeps_every_version_and_names_the_file_and_the_row() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    // What: the fixture folder of this control, holding the toolchain root and the lock this run reads.
    // Why: no control of a deletion may stand at this workstation's real tool folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root the copies are written under.
    // Why: both the writes and the questions afterwards name it, and it is the rig's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    for version in THE_VERSIONS {
        a_finished_copy(&root, version);
    }
    write_the_lock(&rig, A_LOCK_WHOSE_ROW_IS_A_TEXT);
    // What: `expect_err` unwraps the failure variant of the `Result` the command answers with, and panics when the
    //  command answered `Ok`, which is the state this control exists to rule out.
    // Why: a run that answered `Ok` deleted something, and a control that read the deletion as a pass would be the
    //  silence this rule ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failure = expectThrows(() => pruneToolchain(rig.scope, rig.runner, [], false));
    // ```
    let refusal = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err(
        "a lock whose row this build cannot read must stop the run before it deletes anything",
    );
    // What: the lock's own path as this run reads it, which the refusal has to name.
    // Why: a person repairs the file the refusal names, and a refusal naming only the row leaves them searching.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theLock = rig.scope.lockFile;
    // ```
    let the_lock: String = rig.scope.lock_file.display().to_string();
    assert!(
        refusal.text().contains(&the_lock),
        "the refusal names the lock it could not read: {refusal}"
    );
    assert!(
        refusal.text().contains("tools.cmake"),
        "the refusal names the row it could not read: {refusal}"
    );
    assert!(
        refusal.text().contains("which is not an object")
            && refusal.text().contains("nothing was deleted"),
        "the refusal says what the row is and that nothing was deleted: {refusal}"
    );
    assert!(
        refusal.text().contains("`git checkout HEAD -- "),
        "the refusal names the remedy that fits a damaged lock: {refusal}"
    );
    assert!(
        both_copies_are_there(&root),
        "both finished copies stay, the version the lock asks for among them: {}",
        refusal.text()
    );
}

/// What:
/// A lock whose every row is whole and names no copy of the tool this file keeps,
/// three finished copies of that tool,
/// and a `store prune` run that removes the third-newest of them.
/// Why:
/// A pass that refused every tool no lock names would keep every tree that ever lost its row,
/// and the cleanup would stop cleaning;
/// so the second half of the rule is that a whole lock leaves the pass its own answer,
/// and the copy the tool's count leaves out goes.
/// The two newest finished copies stay,
/// which is the owner's answer of 2026-11-15 read for every tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new();
/// for (const version of THE_VERSIONS) aFinishedCopy(rig.scope.toolchainRoot, version);
/// aFinishedCopy(rig.scope.toolchainRoot, A_VERSION_THE_COUNT_LEAVES_OUT);
/// writeTheLock(rig, A_LOCK_WHOSE_ROWS_ARE_WHOLE);
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toHaveLength(1);
/// expect(bothCopiesAreThere(rig.scope.toolchainRoot)).toBe(true);
/// ```
#[test]
fn a_lock_whose_rows_are_whole_lets_the_pass_remove_a_copy_no_lock_names() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    // What: the fixture folder of this control, of its own, so the two controls share no copy.
    // Why: one control's deletion must not be readable as the other's decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root of this control's own folder.
    // Why: it is where the copies stand and what the assertions ask about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    for version in THE_VERSIONS {
        a_finished_copy(&root, version);
    }
    a_finished_copy(&root, A_VERSION_THE_COUNT_LEAVES_OUT);
    write_the_lock(&rig, A_LOCK_WHOSE_ROWS_ARE_WHOLE);
    rig.record_folder_listing(
        "git -C",
        &format!(
            "worktree {}
HEAD a

",
            rig.scope.root.display()
        ),
        0,
    );
    // What: every path this run removed, which is the answer a whole lock leaves the pass.
    // Why: a removal that did not happen is a folder a person has to clear by hand, and the list says it did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock whose rows are whole is read");
    assert_eq!(
        removed,
        vec![root.join(THE_TOOL).join(A_VERSION_THE_COUNT_LEAVES_OUT)],
        "a whole lock naming no copy of the tool leaves the pass the copy the count leaves out: {removed:?}"
    );
    assert!(
        both_copies_are_there(&root),
        "the tool's two newest finished copies stay, which is the answer this refusal must not take away: \
         {removed:?}"
    );
}
