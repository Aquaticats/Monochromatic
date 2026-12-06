//! Unit tests of the removal of the version directories the routes other than cargo install into:
//! a release archive of another repository,
//! a build from a Git source,
//! a Go install and an Android SDK,
//! against a disposable toolchain root and the locks the prune reads.
//! Each control asserts what the run answers with and what stands on disk afterwards,
//! because a printed line about a directory that is still there is the whole defect of issue 6695.

use std::fs;
/// Imports the permission trait the unlistable-root control sets a mode through.
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

use super::an_unreadable_process_of_the_account_tests::{
    AStandInThatHidesItsRecord,
    the_program_is_refused,
};
use super::archive_staging::{
    ReaderView,
    read_as,
    write_complete_marker,
    write_completion_marker_without_a_digest,
};
use super::fakes::{
    Rig,
    write_executable,
};
use super::fixtures::SAMPLE_SHA256;
use super::prune_cargo::{
    a_scan_that_holds_nothing,
    prune_toolchain,
    read_the_table_as,
    the_line_about_a_version_a_lock_names_now,
    the_lock_a_control_rewrites_while_the_prune_runs,
};
use super::the_programs_a_finished_install_recorded::write_the_programs_the_install_placed;

/// What:
/// Where one tool's version directory sits under a toolchain root.
/// Why:
/// The test states the path itself,
/// so it proves the layout rather than agreeing with the function the code builds its own path from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionDirectory(root: string, id: string, version: string): string {
///   return join(root, id, version);
/// }
/// ```
fn version_directory(
    root: &Path,
    id: &str,
    version: &str,
) -> PathBuf {
    return root.join(id).join(version);
}

/// What:
/// The copy an `archive` install of a third-party release leaves:
/// the programs the archive held under `bin`,
/// the record of which of them it placed,
/// and the completion marker written last.
/// Why:
/// Those three files are what tells the prune that the version's install finished,
/// so a control that planted only the marker would pose a state no install leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnArchiveCopy(root, id, version, bins): string {
///   const dir = versionDirectory(root, id, version);
///   for (const bin of bins) writeExecutable(join(dir, 'bin', bin));
///   writeTheProgramsTheInstallPlaced(dir, bins);
///   writeCompleteMarker(dir, id, version, SAMPLE_SHA256);
///   return dir;
/// }
/// ```
fn write_an_archive_copy(
    root: &Path,
    id: &str,
    version: &str,
    bins: &[&str],
) -> PathBuf {
    let directory: PathBuf = version_directory(root, id, version);
    for bin in bins {
        write_executable(&directory.join("bin").join(bin));
    }
    // What: the names the archive route found and kept, which it writes before the marker.
    // Why: a finished copy of that route carries this record beside its marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheProgramsTheInstallPlaced(dir, bins);
    // ```
    let mut placed: Vec<String> = Vec::new();
    for name in bins {
        placed.push((*name).to_string());
    }
    write_the_programs_the_install_placed(&directory, &placed)
        .expect("write the record of the programs it placed");
    write_complete_marker(&directory, id, version, SAMPLE_SHA256).expect("write the marker");
    return directory;
}

/// What:
/// The copy a `go-install` install leaves:
/// the executables `go install` wrote into the `GOBIN` directory the route gave it,
/// and nothing else,
/// because that route writes no marker and no record anywhere.
/// Why:
/// Those executables are the whole proof that the version's install finished,
/// so this is the shape the prune has to read as finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAGoCopy(root, id, version, bins): string {
///   const dir = versionDirectory(root, id, version);
///   for (const bin of bins) writeExecutable(join(dir, 'bin', bin));
///   return dir;
/// }
/// ```
fn write_a_go_copy(
    root: &Path,
    id: &str,
    version: &str,
    bins: &[&str],
) -> PathBuf {
    let directory: PathBuf = version_directory(root, id, version);
    for bin in bins {
        write_executable(&directory.join("bin").join(bin));
    }
    return directory;
}

/// What:
/// The copy a finished `android-sdk` install leaves:
/// the command-line tools under `cmdline-tools/<version>`,
/// the packages the `android sdk install` step wrote beside them,
/// and the completion marker that step's end writes last.
/// Why:
/// The version directory is created before the tools are unpacked,
/// so a copy this test calls finished has to hold the programs the packages put there as well as the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnAndroidCopy(root, id, version, packages: [string, string][]): string {
///   const dir = versionDirectory(root, id, version);
///   writeExecutable(join(dir, 'cmdline-tools', version, 'bin', 'sdkmanager'));
///   writeExecutable(join(dir, 'cmdline-tools', version, 'bin', 'android'));
///   for (const [where, name] of packages) writeExecutable(join(dir, where, name));
///   writeCompletionMarkerWithoutADigest(dir, id, version);
///   return dir;
/// }
/// ```
fn write_an_android_copy(
    root: &Path,
    id: &str,
    version: &str,
    packages: &[(&str, &str)],
) -> PathBuf {
    let directory: PathBuf = version_directory(root, id, version);
    write_executable(
        &directory
            .join("cmdline-tools")
            .join(version)
            .join("bin")
            .join("sdkmanager"),
    );
    write_executable(
        &directory
            .join("cmdline-tools")
            .join(version)
            .join("bin")
            .join("android"),
    );
    for (where_it_sits, name) in packages {
        write_executable(&directory.join(where_it_sits).join(name));
    }
    write_completion_marker_without_a_digest(&directory, id, version)
        .expect("write the marker the package step's end writes");
    return directory;
}

/// What:
/// The copy an `android-sdk` install that was cut short leaves:
/// the command-line tools under `cmdline-tools/<version>`,
/// the packages written so far,
/// and no marker,
/// because the marker is the install's last write.
/// Why:
/// This is the shape a copy installed before the marker existed has too,
/// and both are kept by the prune.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnUnfinishedAndroidCopy(root, id, version, packages): string {
///   const dir = versionDirectory(root, id, version);
///   writeExecutable(join(dir, 'cmdline-tools', version, 'bin', 'sdkmanager'));
///   for (const [where, name] of packages) writeExecutable(join(dir, where, name));
///   return dir;
/// }
/// ```
fn write_an_unfinished_android_copy(
    root: &Path,
    id: &str,
    version: &str,
    packages: &[(&str, &str)],
) -> PathBuf {
    let directory: PathBuf = version_directory(root, id, version);
    write_executable(
        &directory
            .join("cmdline-tools")
            .join(version)
            .join("bin")
            .join("sdkmanager"),
    );
    for (where_it_sits, name) in packages {
        write_executable(&directory.join(where_it_sits).join(name));
    }
    return directory;
}

/// What:
/// A lock's text naming one row per given tool:
/// the tool's id,
/// the route it installs by,
/// the version the lock pins,
/// and the programs it declares.
/// Why:
/// Each control differs in which route's row a lock names and which version it pins,
/// so one builder keeps the difference to one line per test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLockNaming(rows: [string, string, string, string[]][]): string {
///   return JSON.stringify({ tools: Object.fromEntries(rows.map(([id, route, version, bins]) => [id, { route, version, bins }])) });
/// }
/// ```
fn a_lock_naming(rows: &[(&str, &str, &str, &[&str])]) -> String {
    let mut tools: Vec<String> = Vec::new();
    for (id, route, version, bins) in rows {
        let mut declared: Vec<String> = Vec::new();
        for name in *bins {
            declared.push(format!("\"{name}\""));
        }
        tools.push(format!(
            "\"{id}\":{{\"request\":\"{id}@latest\",\"route\":\"{route}\",\"version\":\"{version}\",\"bins\":[{}]}}",
            declared.join(",")
        ));
    }
    return format!("{{\"tools\":{{{}}}}}", tools.join(","));
}

/// What:
/// Writes `lock_text` as the lock of the scope the rig holds,
/// which is the one this scope's own installs write.
/// Why:
/// Every control's keep or remove follows from which rows this file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheScopesLock(rig: Rig, lockText: string): void {
///   writeFileSync(join(rig.scope.root, 'toolchain.lock.json'), lockText);
/// }
/// ```
fn write_the_scopes_lock(
    rig: &Rig,
    lock_text: &str,
) {
    fs::write(rig.scope.root.join("toolchain.lock.json"), lock_text)
        .expect("write the scope's lock");
}

/// What:
/// Answers the worktree list with `directories`,
/// which is what git reports for the repository.
/// Why:
/// The prune reads every worktree's lock,
/// so a control that gives no answer would not read its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listTheWorktrees(rig: Rig, directories: string[]): void {
///   rig.runner.answer('git -C', directories.map((d) => `worktree ${d}\nHEAD a\n\n`).join(''), 0);
/// }
/// ```
fn list_the_worktrees(
    rig: &Rig,
    directories: &[PathBuf],
) {
    let mut listing: String = String::new();
    for directory in directories {
        listing.push_str(&format!("worktree {}\nHEAD a\n\n", directory.display()));
    }
    rig.runner.answer("git -C", &listing, 0);
}

/// What:
/// The lines a dry run would print for the paths it would delete.
/// Why:
/// A person reads the dry run as the list of what a real run takes,
/// so the control compares the same words the command prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesAPersonWouldSee(paths: string[]): string[] {
///   return paths.map((path) => `would delete ${path}`);
/// }
/// ```
fn the_lines_a_person_would_see(paths: &[PathBuf]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for path in paths {
        lines.push(format!("would delete {}", path.display()));
    }
    return lines;
}

/// Issue 6695,
/// first of the three routes it names:
/// a `uv` row left the plan,
/// and the version directories of that third-party release stayed,
/// because the prune walked `<toolchain root>/cargo` and this repository's own release archives only.
/// After the change the dry run names the copy the keep rule leaves out and the real run takes it,
/// while the tool's two newest finished versions stay.
#[test]
fn a_third_party_archive_version_no_known_lock_names_is_printed_and_removed() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let newest: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let second_newest: PathBuf = write_an_archive_copy(&root, "uv", "0.12.0", &["uv"]);
    let superseded: PathBuf = write_an_archive_copy(&root, "uv", "0.11.0", &["uv"]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert_eq!(
        the_lines_a_person_would_see(&planned),
        vec![format!("would delete {}", superseded.display())],
        "a dry run names the third-newest finished copy of a third-party archive"
    );
    assert!(newest.is_dir(), "a dry run deletes nothing");
    assert!(second_newest.is_dir(), "a dry run deletes nothing");
    assert!(superseded.is_dir(), "a dry run deletes nothing");

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed, vec![superseded.clone()], "{removed:?}");
    assert!(
        newest.is_dir(),
        "the newest finished copy stays whatever the locks name"
    );
    assert!(
        second_newest.is_dir(),
        "the second-newest finished copy stays whatever the locks name"
    );
    assert!(!superseded.exists(), "the copy the count leaves out went");
}

/// Issue 6695's second route:
/// a `go-install` row leaves its `<tool id>/<version>/bin` behind,
/// and the walk over `<toolchain root>/cargo` never met it.
#[test]
fn a_go_install_version_no_known_lock_names_is_printed_and_removed() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let newest: PathBuf = write_a_go_copy(&root, "goserve", "3.0.0", &["goserve"]);
    let second_newest: PathBuf = write_a_go_copy(&root, "goserve", "2.0.0", &["goserve"]);
    let superseded: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));
    // What: a process of this test's own whose record this account may not read, started certainly after the
    //  second the copy the dry run names was born in.
    // Why: that is the state a read of this account's table keeps this copy for, so the case carries the state the
    //  answer it names has to override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standIn = AStandInThatHidesItsRecord.startedAfter(superseded);
    // ```
    let stand_in: AStandInThatHidesItsRecord =
        AStandInThatHidesItsRecord::started_after(&superseded);

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert_eq!(
        the_lines_a_person_would_see(&planned),
        vec![format!("would delete {}", superseded.display())],
        "a dry run names the third-newest finished copy of a Go install no lock names"
    );
    assert!(superseded.is_dir(), "a dry run deletes nothing");

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    // What: whether the stand-in was still alive and unreadable when the pass answered over it.
    // Why: a pass that read this machine's table would have kept the copy for this very process, so this line
    //  states the state the answer the case names overrode.
    assert!(
        the_program_is_refused(stand_in.pid()),
        "the stand-in lived through the pass"
    );
    assert_eq!(removed, vec![superseded.clone()], "{removed:?}");
    assert!(newest.is_dir(), "the newest finished copy stays");
    assert!(
        second_newest.is_dir(),
        "the second-newest finished copy stays"
    );
    assert!(!superseded.exists(), "the copy the count leaves out went");
}

/// Issue 6695's third route,
/// now that the route writes a marker after its package step:
/// a marked Android copy that no known lock names is printed by the dry run and removed by the real run,
/// as a copy of the archive and Go routes is.
#[test]
fn a_marked_android_version_no_known_lock_names_is_printed_and_removed() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let newest: PathBuf =
        write_an_android_copy(&root, "android-sdk", "25.0", &[("platform-tools", "adb")]);
    let second_newest: PathBuf =
        write_an_android_copy(&root, "android-sdk", "24.0", &[("platform-tools", "adb")]);
    let superseded: PathBuf = write_an_android_copy(
        &root,
        "android-sdk",
        "23.0",
        &[("platform-tools", "adb"), ("cmdline-tools", "sdkmanager")],
    );
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("android-sdk", "android-sdk", "26.0", &["adb"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert_eq!(
        the_lines_a_person_would_see(&planned),
        vec![format!("would delete {}", superseded.display())],
        "a dry run names the third-newest finished copy of an Android install no lock names"
    );
    assert!(superseded.is_dir(), "a dry run deletes nothing");

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed, vec![superseded.clone()], "{removed:?}");
    assert!(newest.is_dir(), "the newest finished copy stays");
    assert!(
        second_newest.is_dir(),
        "the second-newest finished copy stays"
    );
    assert!(
        !superseded.exists(),
        "the Android copy the count leaves out went"
    );
}

/// The other half of the same rule:
/// an Android copy the route's install did not finish carries no marker,
/// and an unmarked copy is the one state in which this walk cannot tell a finished copy
/// from one an install is writing,
/// so it stays.
/// A copy installed before the marker existed is in this state too,
/// which is why the marker deletes nothing the day it ships.
#[test]
fn an_unmarked_android_copy_is_left_alone_whatever_its_packages_hold() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: the copy an install cut short leaves, and the copy an earlier release made.
    // Why: the two are one shape here, because nothing on disk tells them apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cutShort = writeAnUnfinishedAndroidCopy(root, 'android-sdk', '24.0', [['platform-tools', 'adb']]);
    // const beforeTheMarker = writeAnUnfinishedAndroidCopy(root, 'android-sdk', '25.0', [['platform-tools', 'adb'], ['platforms', 'android.jar']]);
    // ```
    let cut_short: PathBuf = write_an_unfinished_android_copy(
        &root,
        "android-sdk",
        "24.0",
        &[("platform-tools", "adb")],
    );
    let before_the_marker: PathBuf = write_an_unfinished_android_copy(
        &root,
        "android-sdk",
        "25.0",
        &[("platform-tools", "adb"), ("platforms", "android.jar")],
    );
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("android-sdk", "android-sdk", "26.0", &["adb"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(planned.is_empty(), "{planned:?}");
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        cut_short.is_dir(),
        "nothing shows the package step ended, so this copy may be one an install is writing"
    );
    assert!(
        before_the_marker.is_dir(),
        "a copy installed before the marker existed carries none and stays kept"
    );
}

/// The shape before the marker reaches this walk:
/// an Android copy whose packages and programs are all there and which carries no marker
/// is one no shape here can rule out as an install still running,
/// so it stays.
#[test]
fn an_android_copy_with_every_declared_program_and_no_marker_is_still_left_alone() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let directory: PathBuf = write_an_unfinished_android_copy(
        &root,
        "android-sdk",
        "23.0",
        &[("platform-tools", "adb"), ("cmdline-tools", "sdkmanager")],
    );
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("android-sdk", "android-sdk", "26.0", &["adb"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(planned.is_empty(), "{planned:?}");
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        directory.is_dir(),
        "no marker shows the package step ended, so the programs alone judge nothing"
    );
}

/// The same state with no lock naming the tool at all:
/// a copy whose packages are there is still one whose package step no marker shows ended.
#[test]
fn an_unmarked_android_copy_no_known_lock_names_is_left_alone() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let directory: PathBuf = write_an_unfinished_android_copy(
        &root,
        "android-sdk",
        "23.0",
        &[("platform-tools", "adb")],
    );
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        directory.is_dir(),
        "no marker shows an Android package step ended"
    );
}

/// A copy an earlier release unpacked in place carries no completion marker,
/// and a tree of files beside its `bin` directory is what that copy looks like,
/// possibly with an installer still writing it.
/// A Go install leaves nothing but its `bin` directory,
/// so this one is not judged as one.
#[test]
fn an_archive_copy_an_earlier_release_unpacked_in_place_is_not_judged() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: a copy with the program an archive puts under `bin` and the `lib` directory one also unpacks,
    //  and no completion marker, which is the shape an earlier release left.
    // Why: the marker is this release's, so such a copy must not be read as a finished Go install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unpackedInPlace = versionDirectory(root, 'uv', '0.10.0');
    // writeExecutable(join(unpackedInPlace, 'bin', 'uv'));
    // mkdirSync(join(unpackedInPlace, 'lib'), { recursive: true });
    // ```
    let unpacked_in_place: PathBuf = version_directory(&root, "uv", "0.10.0");
    write_executable(&unpacked_in_place.join("bin").join("uv"));
    fs::create_dir_all(unpacked_in_place.join("lib")).expect("make the copy's lib directory");
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(planned.is_empty(), "{planned:?}");
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        unpacked_in_place.is_dir(),
        "a copy beside its `bin` directory is not the shape a Go install leaves"
    );
}

/// What must stay,
/// first case:
/// a version this scope's own lock names is kept on every route,
/// and a version of the same tool it does not name still goes.
#[test]
fn a_version_this_scopes_own_lock_names_stays_on_every_route() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let kept_archive: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let second_newest_archive: PathBuf = write_an_archive_copy(&root, "uv", "0.12.0", &["uv"]);
    let going_archive: PathBuf = write_an_archive_copy(&root, "uv", "0.11.0", &["uv"]);
    let kept_go: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    let kept_android: PathBuf =
        write_an_android_copy(&root, "android-sdk", "23.0", &[("platform-tools", "adb")]);
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[
            ("uv", "archive", "0.13.10", &["uv"]),
            ("goserve", "go-install", "1.0.0", &["goserve"]),
            ("android-sdk", "android-sdk", "23.0", &["adb"]),
        ]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed, vec![going_archive.clone()], "{removed:?}");
    assert!(
        kept_archive.is_dir(),
        "the archive version this lock names stays"
    );
    assert!(
        second_newest_archive.is_dir(),
        "the second-newest finished archive copy stays, though no lock names it"
    );
    assert!(kept_go.is_dir(), "the Go version this lock names stays");
    assert!(
        kept_android.is_dir(),
        "the Android version this lock names stays"
    );
    assert!(
        !going_archive.exists(),
        "the archive version it does not name goes"
    );
}

/// What must stay,
/// second case:
/// a version another worktree's lock names is kept,
/// because that checkout may run it.
#[test]
fn a_version_another_worktree_lock_names_stays_on_every_route() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let kept_archive: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let kept_go: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    let kept_android: PathBuf =
        write_an_android_copy(&root, "android-sdk", "23.0", &[("platform-tools", "adb")]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    let other_tree: PathBuf = rig._directory.path().join("other-tree");
    fs::create_dir_all(&other_tree).expect("make the other worktree");
    fs::write(
        other_tree.join("toolchain.lock.json"),
        a_lock_naming(&[
            ("uv", "archive", "0.13.10", &["uv"]),
            ("goserve", "go-install", "1.0.0", &["goserve"]),
            ("android-sdk", "android-sdk", "23.0", &["adb"]),
        ]),
    )
    .expect("write the other worktree's lock");
    list_the_worktrees(&rig, &[rig.scope.root.clone(), other_tree]);

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        kept_archive.is_dir(),
        "the version the other worktree names stays"
    );
    assert!(
        kept_go.is_dir(),
        "the version the other worktree names stays"
    );
    assert!(
        kept_android.is_dir(),
        "the version the other worktree names stays"
    );
}

/// What must stay,
/// third case:
/// a version a file given with `--lock` names is kept,
/// which is the only way to protect a clone git does not list.
#[test]
fn a_version_a_lock_given_on_the_command_line_names_stays_on_every_route() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let kept_archive: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let kept_go: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    let kept_android: PathBuf =
        write_an_android_copy(&root, "android-sdk", "23.0", &[("platform-tools", "adb")]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));
    let clone: PathBuf = rig._directory.path().join("clone");
    fs::create_dir_all(&clone).expect("make the clone's directory");
    let clone_lock: PathBuf = clone.join("toolchain.lock.json");
    fs::write(
        &clone_lock,
        a_lock_naming(&[
            ("uv", "archive", "0.13.10", &["uv"]),
            ("goserve", "go-install", "1.0.0", &["goserve"]),
            ("android-sdk", "android-sdk", "23.0", &["adb"]),
        ]),
    )
    .expect("write the clone's lock");

    let removed: Vec<PathBuf> = prune_toolchain(
        &rig.scope,
        &rig.runner,
        std::slice::from_ref(&clone_lock),
        false,
    )
    .expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        kept_archive.is_dir(),
        "the version the named lock names stays"
    );
    assert!(kept_go.is_dir(), "the version the named lock names stays");
    assert!(
        kept_android.is_dir(),
        "the version the named lock names stays"
    );
}

/// What must stay,
/// fourth case:
/// a known lock that cannot be read refuses the whole run before anything is deleted,
/// on the route directories as on the cargo ones.
#[test]
fn an_unreadable_known_lock_refuses_the_prune_before_any_route_directory_is_removed() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let archive: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let go: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    let android: PathBuf =
        write_an_android_copy(&root, "android-sdk", "23.0", &[("platform-tools", "adb")]);
    write_the_scopes_lock(&rig, "this is not json");
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let error: super::error::ToolchainError =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("the lock cannot be read");
    assert!(error.text().contains("not JSON"), "{error}");
    assert!(archive.is_dir(), "nothing was deleted");
    assert!(go.is_dir(), "nothing was deleted");
    assert!(android.is_dir(), "nothing was deleted");
}

/// A copy whose install has not finished belongs to that install:
/// the Go route creates the version's `bin` before `go` runs,
/// the Android route unpacks before it runs the package step,
/// and an archive copy reaches its version's name only once it is published.
/// None of them is judged,
/// so a walk cannot take the bytes another command is still writing.
#[test]
fn an_unfinished_copy_of_every_route_is_left_alone() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: the empty `bin` directory a Go install creates before `go` writes into it.
    // Why: it is the one state that proves the directory alone is no proof of a finished install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedGo = versionDirectory(root, 'goserve', '2.0.0');
    // mkdirSync(join(startedGo, 'bin'), { recursive: true });
    // ```
    let a_go_install_that_started: PathBuf = version_directory(&root, "goserve", "2.0.0");
    fs::create_dir_all(a_go_install_that_started.join("bin")).expect("make the Go install's bin");
    // What: the staging directory an Android install unpacks into before it moves the tools into place.
    // Why: it sits below the version directory the route created first, and nothing is published yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anAndroidUnpacking = versionDirectory(root, 'android-sdk', '24.0');
    // writeExecutable(join(anAndroidUnpacking, '.cmdline-tools-staging', 'bin', 'android'));
    // ```
    let an_android_install_unpacking: PathBuf = version_directory(&root, "android-sdk", "24.0");
    write_executable(
        &an_android_install_unpacking
            .join(".cmdline-tools-staging")
            .join("bin")
            .join("android"),
    );
    // What: an Android copy whose tools are published and whose marker no install has written yet.
    // Why: the marker is the install's last write, so a copy without one is one an install may still be finishing;
    //  the lock below names a version that is not installed, so this copy is judged and not kept for being named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anAndroidPackageStep = writeAnUnfinishedAndroidCopy(root, 'android-sdk', '25.0', [['platform-tools', 'adb']]);
    // ```
    let an_android_package_step: PathBuf = write_an_unfinished_android_copy(
        &root,
        "android-sdk",
        "25.0",
        &[("platform-tools", "adb")],
    );
    // What: a version directory an archive route cut short left, with no marker and no program.
    // Why: nothing here can tell it from one an earlier release unpacked in place, so it stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aCutShortArchive = versionDirectory(root, 'uv', '0.11.0');
    // mkdirSync(join(aCutShortArchive, 'lib'), { recursive: true });
    // ```
    let a_cut_short_archive: PathBuf = version_directory(&root, "uv", "0.11.0");
    fs::create_dir_all(a_cut_short_archive.join("lib")).expect("make the cut-short copy");
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("android-sdk", "android-sdk", "26.0", &["adb"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        a_go_install_that_started.is_dir(),
        "a Go install that started is another command's"
    );
    assert!(
        an_android_install_unpacking.is_dir(),
        "an Android install still unpacking is another command's"
    );
    assert!(
        an_android_package_step.is_dir(),
        "an Android copy no marker shows finished is one an install may be writing"
    );
    assert!(
        a_cut_short_archive.is_dir(),
        "a copy with no marker and no program is not judged"
    );
}

/// Two tool ids that are not the same text can become one directory name,
/// so a directory whose known locks spell it through two ids could be either tool's,
/// and nothing in it is judged.
#[test]
fn a_directory_name_two_different_tool_ids_share_is_not_judged() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: one copy at the directory name both ids below become, at a version neither lock names, which
    //  `install_dir_name` builds by turning `:`, `/` and `@` into `-`.
    // Why: it is the state the guard is for: the directory could be either tool's, and the copy in it is one no
    //  lock names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = writeAnArchiveCopy(root, 'npm-scope-tool', '3.0.0', ['tool']);
    // ```
    let shared: PathBuf = write_an_archive_copy(&root, "npm-scope-tool", "3.0.0", &["tool"]);
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("npm:@scope/tool", "archive", "1.0.0", &["tool"])]),
    );
    let other_tree: PathBuf = rig._directory.path().join("other-tree");
    fs::create_dir_all(&other_tree).expect("make the other worktree");
    fs::write(
        other_tree.join("toolchain.lock.json"),
        a_lock_naming(&[("npm:scope-tool", "archive", "2.0.0", &["tool"])]),
    )
    .expect("write the other worktree's lock");
    list_the_worktrees(&rig, &[rig.scope.root.clone(), other_tree]);

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        shared.is_dir(),
        "a directory two tool ids share is no one tool's to delete"
    );
}

/// A tool directory that holds a `current` link is a release archive of this repository's,
/// and the newest-finished rule is the one that judges it:
/// a directory no known lock names as a release archive is left alone rather than emptied,
/// because emptying it would take the version `current` names and leave the link dangling.
#[test]
fn a_tool_directory_that_holds_a_current_link_is_not_judged_here() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let copy: PathBuf =
        write_an_archive_copy(&root, "mpm-shadow", "0.2.7-alpha.28", &["mpm-shadow"]);
    std::os::unix::fs::symlink("0.2.7-alpha.28", root.join("mpm-shadow").join("current"))
        .expect("point current");
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(copy.is_dir(), "the version current names stays");
    assert!(
        root.join("mpm-shadow").join("current").exists(),
        "the link still resolves"
    );
}

/// The removal takes the version directory and leaves the tool's directory standing:
/// that directory may still hold hidden names an install left,
/// which the pass over them judges on its own.
#[test]
fn the_tool_directory_stays_after_its_last_version_goes() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: the two newest finished copies of the tool, which stay by count, and one older copy that goes.
    // Why: the removal takes the older copy and leaves the tool's directory standing, which is the whole subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAGoCopy(root, 'goserve', '3.0.0', ['goserve']);
    // writeAGoCopy(root, 'goserve', '2.0.0', ['goserve']);
    // const directory = writeAGoCopy(root, 'goserve', '1.0.0', ['goserve']);
    // ```
    write_a_go_copy(&root, "goserve", "3.0.0", &["goserve"]);
    write_a_go_copy(&root, "goserve", "2.0.0", &["goserve"]);
    let directory: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed, vec![directory.clone()], "{removed:?}");
    assert!(!directory.exists(), "the version went");
    assert!(root.join("goserve").is_dir(), "the tool's directory stays");
}

/// One id that `install_dir_name` rewrites into the directory name it stands at is that tool's alone,
/// so the copy in the directory is judged:
/// the guard is for a name two different ids share,
/// not for a name one id reaches by being spelled differently.
/// This repository's own lock holds such a row today (`conda:bubblewrap` on the `archive` route becomes
/// `conda-bubblewrap`),
/// and keeping every older version of it for ever is the defect.
#[test]
fn a_tool_directory_whose_one_id_is_spelled_differently_is_judged() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let newest: PathBuf = write_an_archive_copy(&root, "conda-bubblewrap", "0.13.0", &["bwrap"]);
    let pinned: PathBuf = write_an_archive_copy(&root, "conda-bubblewrap", "0.12.0", &["bwrap"]);
    let superseded: PathBuf =
        write_an_archive_copy(&root, "conda-bubblewrap", "0.11.0", &["bwrap"]);
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("conda:bubblewrap", "archive", "0.12.0", &["bwrap"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed, vec![superseded.clone()], "{removed:?}");
    assert!(newest.is_dir(), "the newest finished copy stays");
    assert!(pinned.is_dir(), "the copy the lock pins stays");
    assert!(!superseded.exists(), "the copy the count leaves out went");
}

/// A copy that only reaches its finish after the listing is not judged,
/// because a version an install finished inside that window is one this command promises never to touch:
/// a Go install creates `<toolchain root>/<id>/<version>/bin` first,
/// runs `go install` for however long it needs,
/// and writes the executables into that `bin` directory as `go` finishes each one.
/// The effect below writes a Go copy's executable while the locks are read,
/// which is the state a `go install` running through the listing leaves.
#[test]
fn a_copy_that_finishes_while_the_locks_are_read_is_not_in_the_plan() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: the version directory a Go install made, with its `bin` directory and no executable in it yet.
    // Why: that is the whole of what a Go install has on disk while it runs `go install`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = versionDirectory(root, 'goserve', '1.0.0');
    // mkdirSync(join(directory, 'bin'), { recursive: true });
    // ```
    let directory: PathBuf = version_directory(&root, "goserve", "1.0.0");
    fs::create_dir_all(directory.join("bin")).expect("make the Go copy's bin directory");
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    // What: whether the executable has already been written, so the dry run and the real run plant one copy.
    // Why: the effect runs on every worktree listing, and a second plant would pose no new state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let finished = false;
    // ```
    let finished: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let finishing_directory: PathBuf = directory.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            if finished.replace(true) {
                return;
            }
            write_executable(&finishing_directory.join("bin").join("goserve"));
        }),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(
        planned.is_empty(),
        "a copy whose finish arrived after the listing is not in the plan: {planned:?}"
    );
    assert!(directory.is_dir(), "a dry run deletes nothing");
}

/// A copy the walk over the toolchain root would delete stays when a lock gains a row naming it while the prune runs:
/// the read the walk's plan was made from named no version of that tool,
/// and the read the deletion takes again names this one.
/// The same state as the control of a `cargo` version,
/// held at the other kind of deletion site,
/// so the read again is shown at both.
#[test]
fn a_copy_a_lock_gains_a_row_for_while_the_prune_runs_stays() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: one third-party tool's three finished copies, of which the walk's count keeps the two newest.
    // Why: the third-newest is the only version the plan deletes, so a row naming it is the one thing that keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAnArchiveCopy(root, 'uv', '0.13.10', ['uv']);
    // writeAnArchiveCopy(root, 'uv', '0.12.0', ['uv']);
    // const judged = writeAnArchiveCopy(root, 'uv', '0.11.0', ['uv']);
    // ```
    write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    write_an_archive_copy(&root, "uv", "0.12.0", &["uv"]);
    let judged: PathBuf = write_an_archive_copy(&root, "uv", "0.11.0", &["uv"]);
    // What: the lock this scope's own install writes, naming no tool yet.
    // Why: the plan is made from this text, so the copy above is judged and planned for deletion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheScopesLock(rig, aLockNaming([]));
    // ```
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));
    // What: the row the lock gains, naming the copy the plan deletes on its route and at its version.
    // Why: this is what a worktree's install writes when it pins a tool while another run prunes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = aLockNaming([['uv', 'archive', '0.11.0', ['uv']]]);
    // ```
    let row: String = a_lock_naming(&[("uv", "archive", "0.11.0", &["uv"])]);
    // What: whether the row is written, so a second read of a second deletion writes nothing again.
    // Why: the hook runs once per copy the pass is about to delete, and a second write of one row says nothing new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let written = false;
    // ```
    let written: std::cell::Cell<bool> = std::cell::Cell::new(false);
    // What: the hook that gives the lock its row in the window between the two reads.
    // Why: no program of this crate writes a lock while it prunes, so a control is the only writer of that state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const armed = theLockAControlRewritesWhileThePruneRuns(() => { if (written) return; written = true; writeTheScopesLock(rig, row); });
    // ```
    let the_lock_the_control_rewrites: PathBuf = rig.scope.root.join("toolchain.lock.json");
    let _armed = the_lock_a_control_rewrites_while_the_prune_runs(Box::new(move || {
        if written.replace(true) {
            return;
        }
        fs::write(&the_lock_the_control_rewrites, &row).expect("the lock gains the row");
    }));
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        judged.is_dir(),
        "the copy a lock gained a row for while the prune ran was removed: {removed:?}"
    );
    assert!(
        removed.is_empty(),
        "the walk judged one copy and this run removed none: {removed:?}"
    );
    // What: the line the run says about the copy it kept, which names the lock that keeps it.
    // Why: a copy kept with no word is a store that grows with nothing saying which tree still wants it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineAboutAVersionALockNamesNow(judged, join(rig.scope.root, 'toolchain.lock.json'));
    // expect(line).toContain(lock);
    // ```
    let lock: PathBuf = rig.scope.root.join("toolchain.lock.json");
    let line: String = the_line_about_a_version_a_lock_names_now(&judged, &lock);
    assert!(
        line.contains(&lock.display().to_string()) && line.contains(&judged.display().to_string()),
        "the line names the lock that keeps the copy and the copy it keeps: {line}"
    );
}

/// What:
/// The boot identifier a hidden name carries when the fixture's installer ended in another boot.
/// Why:
/// A name of another boot is an installer that certainly ended,
/// so the pass over hidden names acts on it,
/// and a made-up identifier keeps the control off this machine's own boot id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_BOOT: string = '00000000-0000-4000-8000-000000000000';
/// ```
const ANOTHER_BOOT: &str = "00000000-0000-4000-8000-000000000000";

/// What:
/// The hidden name an ended run of `tool_directory`'s `version` left,
/// for `purpose`:
/// `.<version>.<purpose>.<process id>.<start>.<namespace>.<boot>`.
/// Why:
/// The name is the whole record of who made the copy,
/// so a control that wants the pass over hidden names to judge the copy has to write one in that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNameAnEndedInstallLeft(toolDirectory: string, purpose: string, version: string, boot: string): string {
///   return toolDirectory + '/' + `.${version}.${purpose}.42.100.7.${boot}`;
/// }
/// ```
fn a_name_an_ended_install_left(
    tool_directory: &Path,
    purpose: &str,
    version: &str,
    boot: &str,
) -> PathBuf {
    return tool_directory.join(format!(".{version}.{purpose}.42.100.7.{boot}"));
}

/// What:
/// The copy a finished install of `id` `version` left under the hidden name `hidden`:
/// the program the lock declares and the completion marker that records the archive's digest.
/// Why:
/// A hidden copy is kept only when it is finished and vouched for,
/// so a control that plants a name without those two files poses a state no install leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAFinishedCopyUnderTheHiddenName(hidden: string, id: string, version: string, bin: string): void {
///   writeExecutable(join(hidden, 'bin', bin));
///   writeCompleteMarker(hidden, id, version, SAMPLE_SHA256);
/// }
/// ```
fn write_a_finished_copy_under_the_hidden_name(
    hidden: &Path,
    id: &str,
    version: &str,
    bin: &str,
) {
    write_executable(&hidden.join("bin").join(bin));
    write_complete_marker(hidden, id, version, SAMPLE_SHA256).expect("mark the hidden copy");
}

/// A hidden,
/// finished,
/// vouched copy of a version a known lock names is kept,
/// and the lock spells that tool's id with a colon while the directory on disk spells it with a hyphen:
/// the pass over hidden names looks the tool up by its directory name,
/// so a lookup keyed by the id the lock writes finds no row and removes a copy the lock names.
/// This repository's own lock holds eight such rows on the `archive` route today
/// (`cargo:monochromatic-lint` becomes `cargo-monochromatic-lint`,
/// and seven more).
#[test]
fn a_hidden_copy_of_a_named_version_stays_when_the_lock_spells_the_tool_id_differently() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: the id the lock writes, and the directory name the install makes of it.
    // Why: the two differ by exactly the characters `install_dir_name` rewrites, which is the whole subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = 'cargo:monochromatic-lint';
    // const directory = 'cargo-monochromatic-lint';
    // ```
    let id: &str = "cargo:monochromatic-lint";
    let directory: PathBuf = root.join("cargo-monochromatic-lint");
    fs::create_dir_all(&directory).expect("make the tool's directory");
    let hidden: PathBuf = a_name_an_ended_install_left(
        &directory,
        super::archive_staging::STAGING_PURPOSE,
        "0.5.2-alpha.31",
        ANOTHER_BOOT,
    );
    write_a_finished_copy_under_the_hidden_name(
        &hidden,
        id,
        "0.5.2-alpha.31",
        "monochromatic-lint",
    );
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[(id, "archive", "0.5.2-alpha.31", &["monochromatic-lint"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(planned.is_empty(), "a dry run removes nothing: {planned:?}");
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        removed.is_empty(),
        "a version a known lock names is not this run's to delete: {removed:?}"
    );
    assert!(
        hidden.is_dir(),
        "the copy of a version a known lock names stays, and the lock spells the id with a colon"
    );
}

/// A lock row whose route this build does not know names a copy this build cannot place,
/// and a newer release may add a route that installs one per version at the same place,
/// so the directory it names is kept rather than judged.
#[test]
fn a_row_of_a_route_this_build_does_not_know_keeps_its_directory() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let copy: PathBuf = write_a_go_copy(&root, "newroute-tool", "1.0.0", &["newroute-tool"]);
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[(
            "newroute-tool",
            "a-route-of-a-later-release",
            "2.0.0",
            &["newroute-tool"],
        )]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(planned.is_empty(), "{planned:?}");
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        copy.is_dir(),
        "a row of a route this build does not know names a copy this build cannot place"
    );
}

/// A row whose `route` is there and is not text is no row this build reads,
/// and a newer lock format that changes that field's shape must not make the copies it names look unnamed:
/// the directory it would name is kept,
/// exactly as a row of a route this build does not know is.
#[test]
fn a_row_whose_route_is_not_text_keeps_its_directory() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let copy: PathBuf = write_a_go_copy(&root, "newroute-tool", "1.0.0", &["newroute-tool"]);
    // What: a lock row whose route is an object, which is the shape a later format could give that field.
    // Why: the two reads that judge copies have to agree that such a row names something this build cannot place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(rig.scope.root, 'toolchain.lock.json'), JSON.stringify({ tools: { 'newroute-tool': { request: 'newroute-tool@latest', version: '1.0.0', route: { kind: 'a-route-of-a-later-release' }, bins: ['newroute-tool'] } } }));
    // ```
    write_the_scopes_lock(
        &rig,
        r#"{"tools":{"newroute-tool":{"request":"newroute-tool@latest","version":"1.0.0","route":{"kind":"a-route-of-a-later-release"},"bins":["newroute-tool"]}}}"#,
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(planned.is_empty(), "{planned:?}");
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        copy.is_dir(),
        "a row whose route is not text names a copy this build cannot place"
    );
}

/// A toolchain root that can be searched but not listed fails the prune before anything is deleted,
/// and the failure says so and names the pass that needed the listing.
/// The cargo walk needs search permission alone,
/// so this listing fails after the run already knows what is installed.
#[test]
fn a_root_that_cannot_be_listed_says_nothing_was_deleted_and_which_pass_needed_it() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let copy: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));
    // What: the root with write and search permission for its owner and no read permission at all.
    // Why: that is a folder whose contents cannot be listed while everything below it can still be reached,
    //  which is the one state where the cargo scan and the toolchain listing differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(root, 0o300);
    // ```
    fs::set_permissions(&root, fs::Permissions::from_mode(0o300))
        .expect("take the root's read permission");
    let failure: super::error::ToolchainError =
        prune_toolchain(&rig.scope, &rig.runner, &[], false)
            .expect_err("the root cannot be listed");
    // What: the root's own permissions back, so the disposable directory is removed with everything in it.
    // Why: a folder this account cannot read is a folder the temporary directory's cleanup cannot empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(root, 0o700);
    // ```
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).expect("give the root back");

    assert!(
        failure.text().contains("nothing was deleted"),
        "a deletion command says nothing was deleted: {failure}"
    );
    assert!(
        failure
            .text()
            .contains("the version directories the other routes install into"),
        "the failure names the pass that needed the listing: {failure}"
    );
    assert!(
        failure.text().contains(root.to_str().expect("utf-8")),
        "the failure names the folder it could not list: {failure}"
    );
    assert!(copy.is_dir(), "nothing was deleted");
}

/// The tool directories and their versions are listed before any lock is read,
/// so a copy that arrives while the locks are read is not one this run can delete.
/// The effect below runs at the request `known_locks` makes first,
/// so the copy lands after the listing this run took and before the deletion it plans.
#[test]
fn a_copy_that_arrives_while_the_locks_are_read_is_not_in_the_plan() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    // What: whether the copy has already been planted, so the dry run and the real run below plant one copy.
    // Why: the effect runs on every worktree listing, and a second copy would pose no new state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let planted = false;
    // ```
    let planted: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let arriving_root: PathBuf = root.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            if planted.replace(true) {
                return;
            }
            let directory: PathBuf = version_directory(&arriving_root, "uv", "0.14.0");
            write_executable(&directory.join("bin").join("uv"));
            write_complete_marker(&directory, "uv", "0.14.0", SAMPLE_SHA256)
                .expect("mark the arriving copy");
        }),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let planned: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert!(
        planned.is_empty(),
        "a copy that arrived after the listing: {planned:?}"
    );
    let arriving: PathBuf = version_directory(&root, "uv", "0.14.0");
    assert!(arriving.is_dir(), "a dry run deletes nothing");
}

/// A known route and a route this build does not know can name one directory between them,
/// and this walk then judges nothing in it:
/// it cannot tell which of the copies there the unknown route owns,
/// so the known route's unnamed version stays as well.
/// That is the cost of the keep,
/// and a lock that says what the newer route installs is what ends it.
#[test]
fn a_directory_a_known_route_shares_with_an_unknown_one_is_not_judged() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let superseded: PathBuf = write_an_archive_copy(&root, "shared-tool", "1.0.0", &["tool"]);
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[
            ("shared-tool", "archive", "2.0.0", &["tool"]),
            (
                "shared-tool",
                "a-route-of-a-later-release",
                "2.0.0",
                &["tool"],
            ),
        ]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        superseded.is_dir(),
        "a directory an unknown route names is no directory this build judges"
    );
}

/// What:
/// What a `prune --toolchain` says when its removal of a copy it moved aside stops partway,
/// with this reader forced to `view`.
/// Why:
/// The failure that leaves such a copy is the one message this run prints about it,
/// and its sentence about who removes the copy later is chosen from what this run can say about itself,
/// so every state is posed through the same fixture and only the reader differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFailureOfARemovalThatStopsPartway(view: ReaderView): string {
///   const victim = writeAGoCopy(root, 'goserve', '1.0.0', ['goserve']);
///   const held = join(victim, 'bin', 'held'); mkdirSync(held); writeFileSync(join(held, 'inside'), ''); chmodSync(held, 0o500);
///   using reader = readAs(view);
///   const takenAside = hiddenSibling(victim, REMOVING_PURPOSE, here());
///   const failure = expectErr(pruneToolchain(scope, runner, [], false));
///   chmodSync(takenAside.isDirectory() ? join(takenAside, 'bin', 'held') : held, 0o755);
///   return failure.text();
/// }
/// ```
fn the_failure_of_a_removal_that_stops_partway(view: ReaderView) -> String {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: two newer finished copies of the tool, which stay by count, and the third copy below them.
    // Why: the pass judges a tool's third-newest finished copy and nothing newer, so the copy this control makes
    //  the removal fail on has to be that one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAGoCopy(root, 'goserve', '3.0.0', ['goserve']);
    // writeAGoCopy(root, 'goserve', '2.0.0', ['goserve']);
    // ```
    write_a_go_copy(&root, "goserve", "3.0.0", &["goserve"]);
    write_a_go_copy(&root, "goserve", "2.0.0", &["goserve"]);
    let victim: PathBuf = write_a_go_copy(&root, "goserve", "1.0.0", &["goserve"]);
    // What: a directory inside the copy that this account may not write, so the removal stops partway through it.
    // Why: a real removal that fails is the one state a kill inside `remove_dir_all` leaves, and no test can kill
    //  itself at an instruction; it sits inside `bin` so the copy keeps the shape a Go install leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = join(victim, 'bin', 'held'); mkdirSync(held); writeFileSync(join(held, 'inside'), ''); chmodSync(held, 0o500);
    // ```
    let held: PathBuf = victim.join("bin").join("held");
    fs::create_dir(&held).expect("make a directory the removal cannot empty");
    fs::write(held.join("inside"), "").expect("write a file into it");
    fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).expect("take its write bit away");
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));
    // What: the name this run moves the copy aside to and the failure it ends with, both read under `view`.
    // Why: this process is the run, so the name is the one it used, and a control that guessed it would prove nothing;
    //  the sentence about who removes the copy is chosen from the same facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using reader = readAs(view);
    // const takenAside = hiddenSibling(victim, REMOVING_PURPOSE, here());
    // const failure = expectErr(pruneToolchain(scope, runner, [], false));
    // ```
    let taken_aside: PathBuf;
    let failure: super::error::ToolchainError;
    {
        let _view = read_as(view);
        taken_aside = super::archive_staging::hidden_sibling(
            &victim,
            super::archive_staging::REMOVING_PURPOSE,
            super::archive_staging::Owner::here(),
        );
        failure = prune_toolchain(&rig.scope, &rig.runner, &[], false)
            .expect_err("the removal stops partway");
    }
    // What: the directory with its write bit back, at the place the copy stands now.
    // Why: the copy was moved aside before the removal failed, so the temporary directory's own cleanup needs the
    //  permission this control took away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const restore = takenAside.isDirectory() ? join(takenAside, 'bin', 'held') : held;
    // chmodSync(restore, 0o755);
    // ```
    let restore: PathBuf = if taken_aside.is_dir() {
        taken_aside.join("bin").join("held")
    } else {
        held
    };
    fs::set_permissions(&restore, fs::Permissions::from_mode(0o755))
        .expect("give the write bit back");
    assert!(
        !victim.exists(),
        "the version's name holds no half-removed tree: {failure}"
    );
    assert!(
        taken_aside.is_dir(),
        "the copy waits under a name the pass over hidden names judges: {failure}"
    );
    assert!(
        failure.text().contains(&taken_aside.display().to_string()),
        "the failure names the name it left: {failure}"
    );
    return failure.text();
}

/// A removal this run cannot finish leaves the copy under a hidden name and says which one,
/// because the copy is moved aside in one step before anything in it is unlinked:
/// a version directory part of whose tree is gone is a state no later run judges.
/// The name carries this run's own boot,
/// namespace and start time,
/// so the failure names a run of this process namespace as the one that removes it,
/// and the three reads that run makes before it does.
#[test]
fn a_removal_this_run_cannot_finish_leaves_the_copy_under_a_name_the_next_run_judges() {
    // What: the process-table answer the pass this case's helper drives judges by, armed for this thread.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let message: String = the_failure_of_a_removal_that_stops_partway(ReaderView::default());
    assert!(
        message.contains(
            "of this process namespace removes it once the run that moved it aside has ended"
        ),
        "the failure says which run removes the copy: {message}"
    );
    assert!(
        message.contains(
            "when its read of that run's record and of its own boot and process namespace answer"
        ),
        "and the failure names the reads that run makes first: {message}"
    );
}

/// A run that cannot read its own boot writes the shorter name,
/// which carries no place to judge the run that wrote it by,
/// so the failure that leaves such a copy says no run removes it
/// rather than promising a run after a reboot (M1 of the second-pass read of `0.2.7-alpha.32`).
#[test]
fn a_removal_a_run_that_cannot_read_its_boot_cannot_finish_says_no_run_removes_the_copy() {
    // What: the process-table answer the pass this case's helper drives judges by, armed for this thread.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let message: String = the_failure_of_a_removal_that_stops_partway(ReaderView {
        boot: Some(None),
        ..ReaderView::default()
    });
    assert!(
        message.contains("no `prune --toolchain` removes it, not even after a reboot"),
        "the failure says no run removes a copy whose name carries no boot: {message}"
    );
    assert!(
        !message.contains("in this process namespace removes it"),
        "and it promises no run of this process namespace: {message}"
    );
}

/// A copy a prune moved aside and did not remove is removed by the next run whatever the known locks say,
/// because that copy was already decided against:
/// a finished,
/// vouched copy of a version a lock names would be kept under any other purpose,
/// and a half-removed one would be kept for ever.
#[test]
fn a_copy_a_prune_moved_aside_is_removed_by_the_next_run_whatever_the_locks_name() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let tool_directory: PathBuf = root.join("uv");
    fs::create_dir_all(&tool_directory).expect("make the tool's directory");
    // What: a finished, vouched copy of a version a lock names, under the name a prune leaves it at.
    // Why: a purpose-aware keep rule must not keep it, and no arm of the keep rule would catch a half-removed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = aNameAnEndedInstallLeft(toolDirectory, REMOVING_PURPOSE, '0.13.10', ANOTHER_BOOT);
    // writeAFinishedCopyUnderTheHiddenName(finished, 'uv', '0.13.10', 'uv');
    // ```
    let finished: PathBuf = a_name_an_ended_install_left(
        &tool_directory,
        super::archive_staging::REMOVING_PURPOSE,
        "0.13.10",
        ANOTHER_BOOT,
    );
    write_a_finished_copy_under_the_hidden_name(&finished, "uv", "0.13.10", "uv");
    // What: the same name for a copy a kill cut in half: no marker and one file left in it.
    // Why: that is the state a kill inside a removal leaves, and nothing else judges it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const half = aNameAnEndedInstallLeft(toolDirectory, REMOVING_PURPOSE, '0.12.0', ANOTHER_BOOT);
    // mkdirSync(join(half, 'bin')); writeFileSync(join(half, 'bin', 'uv'), 'part');
    // ```
    let half: PathBuf = a_name_an_ended_install_left(
        &tool_directory,
        super::archive_staging::REMOVING_PURPOSE,
        "0.12.0",
        ANOTHER_BOOT,
    );
    fs::create_dir_all(half.join("bin")).expect("make the half-removed copy's bin directory");
    fs::write(half.join("bin").join("uv"), "part").expect("leave one file of it");
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("uv", "archive", "0.13.10", &["uv"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed.len(), 2, "both names went: {removed:?}");
    assert!(
        !finished.exists(),
        "the finished copy a prune moved aside went"
    );
    assert!(!half.exists(), "the half-removed copy a prune left went");
}

/// What:
/// A lock whose one row is a release of this program,
/// which is what makes a tool directory one this repository publishes.
/// Why:
/// The newest-finished rule reaches a tool directory only when a known lock names it as this repository's own,
/// and the row has to carry the request and the tag prefix that rule is read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOCK_NAMING_A_RELEASE_OF_THIS_REPOSITORY = '{"tools":{"mpm-shadow":{"request":"github:Aquaticats/Monochromatic@latest","version":"0.3.0","route":"archive","bins":["mpm-shadow-release"],"options":{"tagPrefix":"monochromatic-mpm-shadow-v"}}}}';
/// ```
const A_LOCK_NAMING_A_RELEASE_OF_THIS_REPOSITORY: &str = "{\"tools\":{\"mpm-shadow\":{\"request\":\
     \"github:Aquaticats/Monochromatic@latest\",\"version\":\"0.3.0\",\"route\":\"archive\",\
     \"bins\":[\"mpm-shadow-release\"],\"options\":{\"tagPrefix\":\"monochromatic-mpm-shadow-v\"}}}}";

/// What must stay,
/// fifth case:
/// a tool with three finished copies of another repository's release,
/// where a known lock pins the oldest.
/// The oldest stays as the pin and the two newest stay,
/// and the pass removes nothing.
/// Why:
/// The owner's answer keeps the tool's two newest finished versions and every version a known lock pins,
/// read as a limit
/// (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
/// lines 25 to 29),
/// and only a finished copy counts toward the two
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// lines 8214 to 8218);
/// a pass that deletes every copy no lock names takes the second-newest one with it,
/// which is the version a tree asks for and no lock pins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = Rig.new();
/// const newest = writeAnArchiveCopy(root, 'uv', '0.13.10', ['uv']);
/// const second = writeAnArchiveCopy(root, 'uv', '0.12.0', ['uv']);
/// const pinned = writeAnArchiveCopy(root, 'uv', '0.11.0', ['uv']);
/// writeTheScopesLock(rig, aLockNaming([['uv', 'archive', '0.11.0', ['uv']]]));
/// expect(pruneToolchain(rig.scope, rig.runner, [], false)).toEqual([]);
/// ```
#[test]
fn a_tool_keeps_its_two_newest_finished_versions_and_every_version_a_known_lock_pins() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let newest: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let second_newest: PathBuf = write_an_archive_copy(&root, "uv", "0.12.0", &["uv"]);
    let pinned: PathBuf = write_an_archive_copy(&root, "uv", "0.11.0", &["uv"]);
    write_the_scopes_lock(
        &rig,
        &a_lock_naming(&[("uv", "archive", "0.11.0", &["uv"])]),
    );
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        removed.is_empty(),
        "the two newest finished versions and the pinned one are every copy this tool has: {removed:?}"
    );
    for copy in [&newest, &second_newest, &pinned] {
        assert!(
            copy.is_dir(),
            "a copy of the tool stays: {} {removed:?}",
            copy.display()
        );
    }
}

/// What must go,
/// one case:
/// the same tool with three finished copies where a known lock names no version of it at all.
/// The two newest stay and the third goes.
/// Why:
/// The count is what decides outside the pins,
/// and a pass that kept every copy would leave the store growing for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removed = pruneToolchain(rig.scope, rig.runner, [], false);
/// expect(removed).toEqual([writeAnArchiveCopy(root, 'uv', '0.11.0', ['uv'])]);
/// ```
#[test]
fn a_tool_no_known_lock_pins_keeps_its_two_newest_finished_versions_and_the_third_goes() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let newest: PathBuf = write_an_archive_copy(&root, "uv", "0.13.10", &["uv"]);
    let second_newest: PathBuf = write_an_archive_copy(&root, "uv", "0.12.0", &["uv"]);
    let third: PathBuf = write_an_archive_copy(&root, "uv", "0.11.0", &["uv"]);
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(
        removed,
        vec![third.clone()],
        "the third finished copy is the one the count leaves out: {removed:?}"
    );
    assert!(!third.exists(), "the third finished copy went");
    assert!(second_newest.is_dir(), "the second-newest copy stays");
    assert!(newest.is_dir(), "the newest copy stays");
}

/// What must stay,
/// sixth case:
/// a finished copy beneath two names whose installs have not finished.
/// Why:
/// An unfinished name is no version of the tool:
/// it never takes one of the two places and it never makes a finished copy go,
/// which is the reading of 2026-12-04 that keeps a leftover of a killed install and an install in flight from
/// taking the tool's only working copy with them
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// lines 8214 to 8218).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = writeAnArchiveCopy(root, 'uv', '0.13.0', ['uv']);
/// writeAnUnfinishedArchiveCopy(root, 'uv', '0.14.0');
/// writeAnUnfinishedArchiveCopy(root, 'uv', '0.15.0');
/// expect(pruneToolchain(rig.scope, rig.runner, [], false)).toEqual([]);
/// expect(finished.isDirectory()).toBe(true);
/// ```
#[test]
fn a_finished_copy_beneath_two_unfinished_names_stays() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let finished: PathBuf = write_an_archive_copy(&root, "uv", "0.13.0", &["uv"]);
    // What: the shape a release unpacked into the version's directory leaves before its marker is written:
    //  the program under `bin` and one more directory beside it.
    // Why: it is what an archive install that is still running looks like, and nothing here reads it as finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const version of ['0.14.0', '0.15.0']) { writeExecutable(join(versionDirectory(root, 'uv', version), 'bin', 'uv')); mkdirSync(join(versionDirectory(root, 'uv', version), 'lib'), { recursive: true }); }
    // ```
    for version in ["0.14.0", "0.15.0"] {
        let unpacking: PathBuf = version_directory(&root, "uv", version);
        write_executable(&unpacking.join("bin").join("uv"));
        fs::create_dir_all(unpacking.join("lib")).expect("make the copy's lib directory");
    }
    write_the_scopes_lock(&rig, &a_lock_naming(&[]));
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        removed.is_empty(),
        "no name takes a place and none is judged, so the finished copy stays: {removed:?}"
    );
    assert!(
        finished.is_dir(),
        "the newest finished copy stays though two newer names stand beside it"
    );
}

/// The boundary the wider rule must not loosen:
/// a tool this repository publishes keeps the newest finished copy alone,
/// so three finished copies where a known lock names the tool as one of this repository's releases leave one.
/// Why:
/// Two older records are stricter than the count and stand for these tools:
/// "stale versions are deleted immediately after a new version is provisioned",
/// at `doc/decision/mpm-toolchain-adoption.md`,
/// lines 366 to 370,
/// and "No older repo-maintained tools should ever exist when newer is present",
/// at `doc/decision/file-enforcer-rust-rewrite.md`,
/// lines 261 to 267.
/// Such a directory carries a `current` link and is judged by the newest-finished rule,
/// never by the walk this round changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const older = writeAnArchiveCopy(root, 'mpm-shadow', '0.2.8', ['mpm-shadow-release']);
/// const middle = writeAnArchiveCopy(root, 'mpm-shadow', '0.2.9', ['mpm-shadow-release']);
/// const newest = writeAnArchiveCopy(root, 'mpm-shadow', '0.3.0', ['mpm-shadow-release']);
/// symlinkSync('0.3.0', join(root, 'mpm-shadow', 'current'));
/// expect(pruneToolchain(rig.scope, rig.runner, [], false)).toEqual([older, middle]);
/// expect(newest.isDirectory()).toBe(true);
/// ```
#[test]
fn a_tool_of_this_repository_keeps_its_newest_finished_copy_alone() {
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
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let older: PathBuf =
        write_an_archive_copy(&root, "mpm-shadow", "0.2.8", &["mpm-shadow-release"]);
    let middle: PathBuf =
        write_an_archive_copy(&root, "mpm-shadow", "0.2.9", &["mpm-shadow-release"]);
    let newest: PathBuf =
        write_an_archive_copy(&root, "mpm-shadow", "0.3.0", &["mpm-shadow-release"]);
    std::os::unix::fs::symlink("0.3.0", root.join("mpm-shadow").join("current"))
        .expect("point current at the newest copy");
    write_the_scopes_lock(&rig, A_LOCK_NAMING_A_RELEASE_OF_THIS_REPOSITORY);
    list_the_worktrees(&rig, std::slice::from_ref(&rig.scope.root));
    // What: a process of this test's own whose record this account may not read, started certainly after the
    //  second the oldest copy was born in.
    // Why: that is the state a read of this account's table keeps the copies it judges for, so the case carries the
    //  state the answer it names has to override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standIn = AStandInThatHidesItsRecord.startedAfter(older);
    // ```
    let stand_in: AStandInThatHidesItsRecord = AStandInThatHidesItsRecord::started_after(&older);

    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    // What: whether the stand-in was still alive and unreadable when the pass answered over it.
    // Why: a pass that read this machine's table would have kept the copies for this very process, so this line
    //  states the state the answer the case names overrode.
    assert!(
        the_program_is_refused(stand_in.pid()),
        "the stand-in lived through the pass"
    );
    assert_eq!(
        removed,
        vec![middle.clone(), older.clone()],
        "every older copy of a tool this repository publishes goes: {removed:?}"
    );
    assert!(!older.exists(), "the oldest copy went");
    assert!(!middle.exists(), "the middle copy went");
    assert!(
        newest.is_dir(),
        "the newest finished copy is the one that stays"
    );
    assert!(
        root.join("mpm-shadow").join("current").exists(),
        "the link still resolves"
    );
}
