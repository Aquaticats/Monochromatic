//! What:
//! The controls of the flat downloads:
//! the files an install keeps directly inside `<toolchain root>/downloads`
//! instead of under the per-version folder `<toolchain root>/downloads/<tool>/<version>/`,
//! and what `store prune` does with each of them.
//! A finished flat file goes and is named in the run's own report;
//! a file an install is still writing (its name ends `.download`) stays;
//! a file a running child holds open stays,
//! because a readable process record names it;
//! a version's own directory inside `downloads` is not touched by the flat removal;
//! a version's own directory goes with the pass over version downloads;
//! and a dry run names the flat files and version download directories it would delete and leaves them.
//! Why:
//! The flat names are the layout an earlier release wrote,
//! `<tool id>-<version>-<file>` directly inside `downloads`,
//! and the wheel the `uv` route downloads and the Android archive are written there by this build too
//! (`install_managers.rs` and `install_rust_android.rs` name the two paths),
//! so the folder holds bytes nothing reads a second time
//! and nothing ever removed them.
//! The owner answered "Delete flat downloads (Recommended)"
//! (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 49 and 50),
//! and set no size bound and no age floor for it:
//! what goes is decided by fact alone,
//! a file no install is writing and no process holds
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8214 to 8221).
//! What a wrong removal could take is a download an install is still writing before it renames,
//! one a running program is reading,
//! and a version's own folder of downloads,
//! which is why three of the five controls are about what stays.
//! Each control runs in a fixture folder of its own and touches neither this workstation's tool folders
//! nor anything outside its own folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-flat-downloads-a-finished-install-left-tests.ts
//! test('a finished flat download an earlier release left goes');
//! test('a flat download an install is still writing stays');
//! test('a flat download a running child holds open stays');
//! test('a directory inside downloads is never touched by this removal');
//! test('a version directory of downloads goes with the pass');
//! test('a dry run names the flat downloads and leaves them');
//! ```

/// Imports what this file uses from `std::fs`:
/// the call that makes a folder,
/// the call that writes a download,
/// the call that opens one a child will hold,
/// and the question whether one is there afterwards.
/// Why:
/// Every control stages a folder on disk and asks the disk what the pass did to it,
/// because a printed line about a file that is still there is the whole defect this removal could have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createDirSync, existsSync, openSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root it builds paths under,
/// and the owned paths it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child process type and the calls that start it,
/// give it a file to hold and end it.
/// Why:
/// The third control's evidence is a real process holding the download open,
/// which is the one way a file an install has finished writing is still in use,
/// and a child left running after its control is a process the machine keeps.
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

/// Imports the rig a control builds:
/// a disposable scope under the build directory,
/// a lock of its own,
/// and fakes that reach no host and no network.
/// Why:
/// Each control runs in a fixture folder of its own,
/// so a removal this round is about can never point at this workstation's real tool folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rig } from '../fakes.ts';
/// ```
use super::super::fakes::Rig;
/// Imports the cleanup these controls hold to its promise.
/// Why:
/// The command itself is what a control drives,
/// so a control that passes says what `store prune` does and not what a helper inside it would do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pruneToolchain } from '../prune-cargo.ts';
/// ```
use super::super::prune_cargo::{
    a_scan_that_holds_nothing,
    prune_flat_downloads,
    prune_toolchain,
    read_the_table_as,
};

/// What:
/// The flat name the Android route's archive takes inside `downloads`:
/// `<tool id>-<version>-<file name of the archive>`,
/// as `install_rust_android.rs` builds it.
/// Why:
/// It is one of the two shapes this build still writes flat,
/// and it is a name this machine's store holds,
/// so a control that stages it poses a state a real install leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ANDROID_ARCHIVES_FLAT_NAME = 'android-sdk-23.0-commandlinetools-linux-16111833_latest.zip';
/// ```
const THE_ANDROID_ARCHIVES_FLAT_NAME: &str =
    "android-sdk-23.0-commandlinetools-linux-16111833_latest.zip";

/// What:
/// The flat name the `uv` route's wheel takes inside `downloads`,
/// which is the archive's own file name and carries no tool id and no version.
/// Why:
/// It is the other shape this build writes flat,
/// and it is what makes a rule written for the `<tool id>-<version>-` prefix alone miss a flat file,
/// which is the wheel this machine's store holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WHEELS_FLAT_NAME = 'sample_formatter-8.3.1-py3-none-any.whl';
/// ```
const THE_WHEELS_FLAT_NAME: &str = "sample_formatter-8.3.1-py3-none-any.whl";

/// What:
/// The text every control writes into a download it stages.
/// Why:
/// A control asks whether the file is there and not what it holds,
/// and a body far smaller than any archive keeps the fixture cheap.
/// The bytes are made up and stand for no archive:
/// no claim about a download's content rests on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BYTES_OF_A_STAGED_DOWNLOAD = 'x';
/// ```
const THE_BYTES_OF_A_STAGED_DOWNLOAD: &str = "x";

/// What:
/// A lock whose `tools` table names nothing,
/// which is a lock this build reads as naming no version of any tool.
/// Why:
/// The pass deletes only what no known lock names,
/// and a checkout whose own lock is missing refuses the run instead,
/// so every control writes this lock before it runs the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOCK_NAMING_NO_TOOL = '{"tools":{}}';
/// ```
const A_LOCK_NAMING_NO_TOOL: &str = "{\"tools\":{}}";

/// What:
/// The folder every flat download sits in,
/// `<toolchain root>/downloads`.
/// Why:
/// The path is stated here rather than read from the code,
/// so the controls prove the layout the removal is written for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDownloadsDirectory(root: string): string { return join(root, 'downloads'); }
/// ```
fn the_downloads_directory(root: &Path) -> PathBuf {
    return root.join("downloads");
}

/// What:
/// Writes the lock of `rig`,
/// which names no version of any tool.
/// Why:
/// The pass refuses a checkout whose own lock is missing,
/// so a control that ran without one would stop before the removal it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheLock(rig: Rig): void { writeFileSync(rig.scope.lockFile, A_LOCK_NAMING_NO_TOOL); }
/// ```
fn write_the_lock(rig: &Rig) {
    fs::write(&rig.scope.lock_file, A_LOCK_NAMING_NO_TOOL).expect("write the lock");
}

/// What:
/// Writes one download with the flat name `name` directly inside `downloads`,
/// and answers with the path it wrote.
/// Why:
/// The removal judges a file directly inside that folder,
/// so every control hands it one there and asks about the same path afterwards.
/// The borrowed sibling `&Path` of the answer would borrow the folder it was built from;
/// the answer is owned because a control keeps it past the call that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFlatDownload(root: string, name: string): string {
///   const downloads = theDownloadsDirectory(root);
///   createDirSync(downloads, { recursive: true });
///   const path = join(downloads, name);
///   writeFileSync(path, THE_BYTES_OF_A_STAGED_DOWNLOAD);
///   return path;
/// }
/// ```
fn a_flat_download(
    root: &Path,
    name: &str,
) -> PathBuf {
    // What: the folder the flat names sit in, made first.
    // Why: the pass judges the folder's entries, so the folder has to exist before the download does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const downloads = theDownloadsDirectory(root);
    // ```
    let downloads: PathBuf = the_downloads_directory(root);
    fs::create_dir_all(&downloads).expect("make the downloads directory");
    // What: the download's own path, which is what the pass answers with and what a control asks about.
    // Why: a name directly inside the folder is the flat layout, and the path is built from the listing's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(downloads, name);
    // ```
    let path: PathBuf = downloads.join(name);
    fs::write(&path, THE_BYTES_OF_A_STAGED_DOWNLOAD).expect("write the download");
    return path;
}

/// What:
/// The folder one tool's downloads are kept in under the per-version layout,
/// `<toolchain root>/downloads/<tool>/<version>`,
/// holding one archive.
/// Why:
/// A directory inside `downloads` is a version's own folder of downloads,
/// which the pass judges with its version and never on its own,
/// so the control of that rule needs the shape a real install leaves there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aVersionDirectoryOfDownloads(root: string, tool: string, version: string): string {
///   const directory = join(theDownloadsDirectory(root), tool, version);
///   createDirSync(directory, { recursive: true });
///   writeFileSync(join(directory, 'archive.zip'), THE_BYTES_OF_A_STAGED_DOWNLOAD);
///   return directory;
/// }
/// ```
fn a_version_directory_of_downloads(
    root: &Path,
    tool: &str,
    version: &str,
) -> PathBuf {
    // What: the version's own folder of downloads, which is the path the per-version layout uses.
    // Why: the removal judges the entries of `downloads` alone, so a folder one level below it is the state whose
    //  survival the control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(theDownloadsDirectory(root), tool, version);
    // ```
    let directory: PathBuf = the_downloads_directory(root).join(tool).join(version);
    fs::create_dir_all(&directory).expect("make the version's folder of downloads");
    // What: the archive that folder holds, which is the file a version's downloads go with.
    // Why: a folder removed with everything in it is the loss the control would see, and a folder that is empty
    //  would say less about what a removal takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(directory, 'archive.zip'), THE_BYTES_OF_A_STAGED_DOWNLOAD);
    // ```
    let archive: PathBuf = directory.join("archive.zip");
    fs::write(&archive, THE_BYTES_OF_A_STAGED_DOWNLOAD).expect("write the archive");
    return directory;
}

/// What:
/// A program that holds one file open until its guard drops,
/// and is ended and reaped when it does.
/// Why:
/// The third control's evidence is a real descriptor the kernel reports on the download,
/// which is the state of a download an install has finished writing and a program is reading;
/// and a stand-in child that outlives its control is left behind by a failure
/// and holds the process count of the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AProgramHoldingAFileOpen { constructor(file) { this.child = spawn('sleep', ['120'], { stdio: [openSync(file, 'r'), 'ignore', 'ignore'] }); } [Symbol.dispose]() { this.child.kill(); } }
/// ```
struct AProgramHoldingAFileOpen {
    /// The program itself.
    child: Child,
}

/// The methods of `AProgramHoldingAFileOpen`.
impl AProgramHoldingAFileOpen {
    /// What:
    /// Starts a program whose standard input is the file at `file`,
    /// so that the kernel reports that file among the descriptors the program holds.
    /// Why:
    /// A descriptor is one of the four things that makes the pass keep a file,
    /// and it is the one an install's reading program has while the install itself has moved on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(file: string): AProgramHoldingAFileOpen {
    ///   const held = openSync(file, 'r');
    ///   return new AProgramHoldingAFileOpen(spawn('sleep', ['120'], { stdio: [held, 'ignore', 'ignore'] }));
    /// }
    /// ```
    fn start(file: &Path) -> AProgramHoldingAFileOpen {
        // What: the file opened for reading, which is what the child is handed as its standard input.
        // Why: an `expect` here says the control never ran rather than reporting a pass for a child that never
        //  started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = openSync(file, 'r');
        // ```
        let held: fs::File = fs::File::open(file).expect("open the download the child holds");
        // What: `sleep` with that file as its standard input, its other two streams pointing nowhere.
        // Why: it is a program that stays alive without reading the file,
        //  so the descriptor is the only trace it leaves, which is exactly what the pass reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn('sleep', ['120'], { stdio: [held, 'ignore', 'ignore'] });
        // ```
        let child: Child = Command::new("sleep")
            .arg("120")
            .stdin(Stdio::from(held))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("a program that holds the download open");
        return AProgramHoldingAFileOpen {
            child,
        };
    }
}

/// Ends the program when the guard leaves,
/// so no control leaves a process behind it.
impl Drop for AProgramHoldingAFileOpen {
    /// Ends and reaps the program.
    fn drop(&mut self) {
        // What: `kill` ends the program and `wait` takes the number back, so nothing of it is left running.
        // Why: a child this control leaves behind holds the process count of the machine.
        let _ended = self.child.kill();
        let _reaped = self.child.wait();
    }
}

/// What:
/// A finished flat download of the Android route's archive,
/// a lock that names no version of any tool,
/// and a `store prune` run.
/// The run answers with that one path,
/// which is how the command's own report names each file it removes,
/// and the file is gone.
/// Why:
/// This is the whole task of the round:
/// the flat files nothing reads cost their bytes for ever,
/// and the owner answered that a pass deletes them.
/// Nothing on `main` names one,
/// so the file stays there before this work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new(); writeTheLock(rig);
/// const download = aFlatDownload(rig.scope.toolchainRoot, THE_ANDROID_ARCHIVES_FLAT_NAME);
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toEqual([download]);
/// expect(existsSync(download)).toBe(false);
/// ```
#[test]
fn a_finished_flat_download_an_earlier_release_left_goes() {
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
    // What: the rig of this control's own, which is one disposable folder under the build directory.
    // Why: no control of a removal may stand at this workstation's real tool folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root the download sits under.
    // Why: the write and the question afterwards both name it, and it is the rig's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    write_the_lock(&rig);
    // What: the flat download, written directly inside `downloads` under the name the Android route builds.
    // Why: it is the shape this build leaves there and the shape an earlier release left, and the flat name is
    //  what the removal judges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const download = aFlatDownload(root, THE_ANDROID_ARCHIVES_FLAT_NAME);
    // ```
    let download: PathBuf = a_flat_download(&root, THE_ANDROID_ARCHIVES_FLAT_NAME);
    // What: every path the run removed or would remove, which is what the command prints one line for each.
    // Why: the report line is the only place a person learns which flat file went, so the answer is the path the
    //  run has to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no version leaves the pass its own answer");
    assert_eq!(
        removed,
        vec![download.clone()],
        "the flat download is the one path this run removes, and its own report names it: {removed:?}"
    );
    assert!(
        !download.exists(),
        "the flat download an install had finished went, and its bytes are back: {removed:?}"
    );
}

/// What:
/// The half-written download of an install that is still running,
/// whose name is the one `download_verified` writes before it renames,
/// and a `store prune` run.
/// The run removes nothing and the file stays.
/// Why:
/// An install writes its download under `<file>.download` and renames it into place only once the SHA-256 matched,
/// so a removal that took that name would end the install it belongs to
/// (`install_support/the_download_a_lock_checks.rs` builds and renames it).
/// This is the guard the owner's rule needs:
/// the file goes when no install is writing it,
/// and this name is the proof that one may be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new(); writeTheLock(rig);
/// const inFlight = aFlatDownload(rig.scope.toolchainRoot, `${THE_WHEELS_FLAT_NAME}.download`);
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toEqual([]);
/// expect(existsSync(inFlight)).toBe(true);
/// ```
#[test]
fn a_flat_download_an_install_is_still_writing_stays() {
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
    // What: the rig of this control's own, of its own folder.
    // Why: one control's removal must never be readable as another's decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root this control's downloads sit under.
    // Why: the write and the question afterwards both name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    write_the_lock(&rig);
    // What: the file's final name with the text the download step appends to it, which is the name it writes into
    //  before the rename.
    // Why: the removal reads that suffix as "an install is writing this", and the name is built the way the
    //  download step builds it rather than typed out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temporaryName = `${THE_WHEELS_FLAT_NAME}.download`;
    // ```
    let temporary_name: String = format!("{THE_WHEELS_FLAT_NAME}.download");
    // What: that half-written download, sitting directly inside `downloads`.
    // Why: it is the state of an install between the first byte and the rename.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inFlight = aFlatDownload(root, temporaryName);
    // ```
    let in_flight: PathBuf = a_flat_download(&root, &temporary_name);
    // What: every path the run removes, which must be none.
    // Why: the file belongs to an install that is still writing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no version leaves the pass its own answer");
    assert!(
        removed.is_empty(),
        "a download an install is still writing stays, so nothing is removed: {removed:?}"
    );
    assert!(
        in_flight.is_file(),
        "the half-written download is still there for the install to rename: {removed:?}"
    );
}

/// What:
/// A finished flat download and a real child holding it open,
/// and a `store prune` run.
/// The run removes nothing and the file stays,
/// and the child is still running while the pass judges it.
/// Why:
/// An archive an install is unpacking is named by that install's process,
/// and a file a running child holds open stays as readable evidence that the process uses it.
/// An unpacked archive with no such evidence is removed by the pass,
/// which the other control shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new(); writeTheLock(rig);
/// const held = aFlatDownload(rig.scope.toolchainRoot, THE_WHEELS_FLAT_NAME);
/// using child = AProgramHoldingAFileOpen.start(held);
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toEqual([]);
/// expect(existsSync(held)).toBe(true);
/// ```
#[test]
fn a_flat_download_a_running_child_holds_open_stays() {
    // What: the rig of this control's own, of its own folder.
    // Why: the download it is about is its own, so the answer cannot come from another control's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root this control's download sits under.
    // Why: the write, the child's descriptor and the question afterwards all name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    write_the_lock(&rig);
    // What: the finished flat download the child will hold open.
    // Why: it is a file nothing is writing, so the descriptor is the one fact that keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = aFlatDownload(root, THE_WHEELS_FLAT_NAME);
    // ```
    let held: PathBuf = a_flat_download(&root, THE_WHEELS_FLAT_NAME);
    // What: the program holding that download open, ended when this control's body leaves.
    // Why: the kernel's answer about an open descriptor is what the pass reads, so the process is real.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using holder = AProgramHoldingAFileOpen.start(held);
    // ```
    let holder: AProgramHoldingAFileOpen = AProgramHoldingAFileOpen::start(&held);
    // What: every path the run removes, which must be none.
    // Why: a file a running process holds is no file this pass unlinks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no version leaves the pass its own answer");
    assert!(
        removed.is_empty(),
        "a download a running child holds open stays, so nothing is removed: {removed:?}"
    );
    assert!(
        held.is_file(),
        "the download the child holds is still there: {removed:?}"
    );
    assert!(
        holder.child.id() > 0,
        "the program holding the download is alive while the pass judges it"
    );
}

/// What:
/// A version's own folder of downloads under the per-version layout,
/// `<toolchain root>/downloads/<tool>/<version>`,
/// and the flat-download removal alone.
/// The flat removal removes nothing,
/// the folder is still there,
/// and the archive inside it is still there.
/// Why:
/// A directory directly inside `downloads` is a version's downloads,
/// which the pass over version downloads judges and is never the flat removal's to touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new(); writeTheLock(rig);
/// const versionDirectory = aVersionDirectoryOfDownloads(rig.scope.toolchainRoot, 'android-sdk', '23.0');
/// const removed = pruneFlatDownloads(rig.scope.toolchainRoot, false, [], aScanThatHoldsNothing());
/// expect(removed).toEqual([]);
/// expect(existsSync(join(versionDirectory, 'archive.zip'))).toBe(true);
/// ```
#[test]
fn a_directory_inside_downloads_is_never_touched_by_this_removal() {
    let rig: Rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    let version_directory: PathBuf = a_version_directory_of_downloads(&root, "android-sdk", "23.0");
    let running = a_scan_that_holds_nothing();
    let mut removed: Vec<PathBuf> = Vec::new();
    prune_flat_downloads(&root, false, &mut removed, &running).expect("the flat removal runs");
    assert!(
        removed.is_empty(),
        "a directory inside downloads is no flat download, so nothing is removed: {removed:?}"
    );
    assert!(
        version_directory.is_dir(),
        "the version's own folder of downloads stays: {removed:?}"
    );
    assert!(
        version_directory.join("archive.zip").is_file(),
        "the archive inside a version's folder of downloads stays: {removed:?}"
    );
}

/// What:
/// A version's own folder of downloads under the per-version layout,
/// `<toolchain root>/downloads/<tool>/<version>`,
/// and a `store prune` run.
/// The run removes the folder and the archive inside it,
/// and its report names the folder.
/// Why:
/// An archive that was downloaded and unpacked is no copy a program can be using,
/// and the owner decided on 2026-12-23 that it goes with the next pass whatever processes are there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new(); writeTheLock(rig);
/// const versionDirectory = aVersionDirectoryOfDownloads(rig.scope.toolchainRoot, 'android-sdk', '23.0');
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toEqual([versionDirectory]);
/// expect(existsSync(join(versionDirectory, 'archive.zip'))).toBe(false);
/// ```
#[test]
fn a_version_directory_of_downloads_goes_with_the_pass() {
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
    // What: the rig of this control's own, of its own folder.
    // Why: the folder it is about is its own, so nothing another control removed can be read as this answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root this control's folder sits under.
    // Why: the write and the question afterwards both name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    write_the_lock(&rig);
    // What: one version's folder of downloads, holding one archive, directly inside `downloads`.
    // Why: it is the per-version layout the removal must not judge, and the archive makes a removal that emptied it
    //  visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionDirectory = aVersionDirectoryOfDownloads(root, 'android-sdk', '23.0');
    // ```
    let version_directory: PathBuf = a_version_directory_of_downloads(&root, "android-sdk", "23.0");
    // What: every path the run removes, which must be none.
    // Why: a version's downloads go with the version, and this run deletes no version of that tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], false);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names no version leaves the pass its own answer");
    assert_eq!(
        removed,
        vec![version_directory.clone()],
        "the version's download directory is the path the report names: {removed:?}"
    );
    assert!(
        !version_directory.exists(),
        "the version's own folder of downloads goes: {removed:?}"
    );
    assert!(
        !version_directory.join("archive.zip").exists(),
        "the archive inside it goes too: {removed:?}"
    );
}

/// What:
/// Two finished flat downloads of different shapes,
/// and a `store prune` run given a dry run.
/// The run answers with both paths and touches neither,
/// so a person sees every file the removal would take before it takes one.
/// Why:
/// The dry run is what this command promises for every deletion it makes,
/// and a removal added to it has to be listed there too:
/// a flat file deleted by a run that claimed it would delete nothing is worse than a file kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new(); writeTheLock(rig);
/// const first = aFlatDownload(rig.scope.toolchainRoot, THE_ANDROID_ARCHIVES_FLAT_NAME);
/// const second = aFlatDownload(rig.scope.toolchainRoot, THE_WHEELS_FLAT_NAME);
/// const removed = pruneToolchain(rig.scope, rig.runner, [], true);
/// expect(removed).toEqual([first, second]);
/// expect(existsSync(first)).toBe(true);
/// expect(existsSync(second)).toBe(true);
/// ```
#[test]
fn a_dry_run_names_the_flat_downloads_and_leaves_them() {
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
    // What: the rig of this control's own, of its own folder.
    // Why: one control's dry run must never be readable as another's deletion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = Rig.new();
    // ```
    let rig: Rig = Rig::new();
    // What: the toolchain root these downloads sit under.
    // Why: the writes and the questions afterwards all name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = rig.scope.toolchainRoot;
    // ```
    let root: PathBuf = rig.scope.toolchain_root.clone();
    write_the_lock(&rig);
    // What: the Android route's flat archive and the `uv` route's flat wheel, both finished.
    // Why: the two shapes a flat download takes are both named by the dry run, so one shape alone cannot pass this.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = aFlatDownload(root, THE_ANDROID_ARCHIVES_FLAT_NAME);
    // const second = aFlatDownload(root, THE_WHEELS_FLAT_NAME);
    // ```
    let first: PathBuf = a_flat_download(&root, THE_ANDROID_ARCHIVES_FLAT_NAME);
    let second: PathBuf = a_flat_download(&root, THE_WHEELS_FLAT_NAME);
    let version_downloads: PathBuf = a_version_directory_of_downloads(&root, "android-sdk", "23.0");
    // What: every path the dry run would delete, which is the whole of what it reports.
    // Why: a dry run deletes nothing, so its lines are what a person reads before saying yes to the removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = pruneToolchain(rig.scope, rig.runner, [], true);
    // ```
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], true)
        .expect("a lock that names no version leaves the pass its own answer");
    let mut named: Vec<PathBuf> = removed.clone();
    named.sort();
    let mut staged: Vec<PathBuf> = vec![first.clone(), second.clone(), version_downloads.clone()];
    staged.sort();
    assert_eq!(
        named, staged,
        "the dry run names both flat downloads and nothing else: {removed:?}"
    );
    assert!(
        first.is_file(),
        "a dry run leaves the first flat download where it is: {removed:?}"
    );
    assert!(
        second.is_file(),
        "a dry run leaves the second flat download where it is: {removed:?}"
    );
    assert!(
        version_downloads.is_dir(),
        "a dry run leaves the version download directory where it is: {removed:?}"
    );
}
