//! Controls of a process table that cannot be read:
//! every step that removes something because no program uses it keeps it,
//! and says so once.
//! Each step has a table that cannot be listed at all and one whose listing breaks off.

/// What:
///     `HashSet` is a set of values,
///     the sibling of the list type `Vec`,
///     which would allow duplicates.
/// Why:
///     The pins of the toolchain step are a set,
///     and these controls pin nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set<string>()`
/// ```
use std::collections::HashSet;
/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The controls build their fixture folders with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed file system path (its sibling `PathBuf` owns its text).
/// Why:
///     The helpers only look at the paths they are lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;
/// What:
///     `PathBuf` is an owned file system path (its sibling `&Path` only borrows one).
/// Why:
///     The fixtures are kept and asked about after the step ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;

/// What:
///     `arm_listing_that_fails_at` makes one later listing of a folder fail at a named entry.
/// Why:
///     No real folder can be made to break off in the middle of its listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armListingThatFailsAt } from './failpoints-directory-listing.ts'
/// ```
use crate::failpoints::directory_listing::arm_listing_that_fails_at;
/// What:
///     `arm_listing_that_fails_at_after` arms the failure for a later listing of the folder.
/// Why:
///     The toolchain step lists the process table twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armListingThatFailsAtAfter } from './failpoints-directory-listing.ts'
/// ```
use crate::failpoints::directory_listing::arm_listing_that_fails_at_after;
/// What:
///     `FolderCollection` is what that step did.
/// Why:
///     The report lines are made from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FolderCollection } from './lean-build-folders.ts'
/// ```
use crate::lean_build_folders::FolderCollection;
/// What:
///     `FolderCollectionRequest` is the step's options object.
/// Why:
///     The controls name the process table through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FolderCollectionRequest } from './lean-build-folders.ts'
/// ```
use crate::lean_build_folders::FolderCollectionRequest;
/// What:
///     `collect_build_folders` is the step that removes whole build folders.
/// Why:
///     One of the controlled steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectBuildFolders } from './lean-build-folders.ts'
/// ```
use crate::lean_build_folders::collect_build_folders;
/// What:
///     `GuardEnvironment` names the lock table and the process table a step reads.
/// Why:
///     Replacing the process table is what each control does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GuardEnvironment } from './lean-guard.ts'
/// ```
use crate::lean_guard::GuardEnvironment;
/// What:
///     `Deadline` is the moment a step must stop.
/// Why:
///     Every step takes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Deadline } from './lean-identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
///     `ProfilePlace` says whether a profile directory is in the shared build folder or in a checkout.
/// Why:
///     The units step is given it with each directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ProfilePlace } from './lean-run/unit-profile-listing.ts'
/// ```
use crate::lean_run::unit_profile_listing::ProfilePlace;
/// What:
///     `collection_lines` turns what the build folder step did into the lines a run prints.
/// Why:
///     The line about the unread table is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectionLines } from './lean-run-folders.ts'
/// ```
use crate::lean_run_folders::collection_lines;
/// What:
///     `run_records` is the run record step as a run calls it.
/// Why:
///     One of the controlled steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRecords } from './lean-run-steps.ts'
/// ```
use crate::lean_run_steps::run_records;
/// What:
///     `run_toolchains` is the toolchain step as a run calls it.
/// Why:
///     One of the controlled steps,
///     asked for its lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runToolchains } from './lean-run-steps.ts'
/// ```
use crate::lean_run_steps::run_toolchains;
/// What:
///     `sweep_and_cap` is the units step as a run calls it.
/// Why:
///     One of the controlled steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepAndCap } from './lean-run-steps.ts'
/// ```
use crate::lean_run_steps::sweep_and_cap;
/// What:
///     `Installed` is one installed toolchain:
///     its folder's name and path.
/// Why:
///     The retirement is given a list of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Installed } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::Installed;
/// What:
///     `Pins` is every toolchain name something pins.
/// Why:
///     The toolchain step is given it;
///     here it is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Pins } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::Pins;
/// What:
///     `Uninstaller` is the interface of whatever removes a toolchain.
/// Why:
///     A stand-in takes rustup's place,
///     so no control can uninstall a real toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Uninstaller } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::Uninstaller;
/// What:
///     `installed_toolchains` lists the toolchains of a folder.
/// Why:
///     The retirement is given what it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installedToolchains } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::installed_toolchains;
/// What:
///     `retire_nightlies` decides about every installed nightly and removes the free ones.
/// Why:
///     It is the part of the toolchain step a stand-in uninstaller can be handed to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { retireNightlies } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::retire_nightlies;
/// What:
///     `DAY` is the seconds in a day.
/// Why:
///     The fixtures are aged in days.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DAY } from './lean-test-support.ts'
/// ```
use crate::lean_test_support::DAY;
/// What:
///     `add_old_unit` writes one compiled unit into a profile directory.
/// Why:
///     The units step needs something it would remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addOldUnit } from './lean-test-support.ts'
/// ```
use crate::lean_test_support::add_old_unit;
/// What:
///     `age_everything` dates a folder and all in it.
/// Why:
///     Only old things are removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ageEverything } from './lean-test-support.ts'
/// ```
use crate::lean_test_support::age_everything;
/// What:
///     `make_profile` makes an empty profile directory with its build lock.
/// Why:
///     The units step judges profile directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeProfile } from './lean-test-support.ts'
/// ```
use crate::lean_test_support::make_profile;
/// What:
///     `make_tree` makes one build folder of the shared base.
/// Why:
///     The build folder step judges those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeTree } from './lean-test-support.ts'
/// ```
use crate::lean_test_support::make_tree;
/// What:
///     `scratch` makes a temporary folder that goes when the value is dropped.
/// Why:
///     Every control works in one of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts'
/// ```
use crate::test_scratch::scratch;

/// The name of the one process entry of a table whose listing breaks off.
const PROCESS_ENTRY: &str = "4242";

/// What a line says of a table that could not be listed.
const NOT_LISTED: &str = "the process table could not be listed";

/// What a line says of a table whose listing broke off.
const IN_PART: &str = "the process table could be read only in part";

/// Which way a control's process table cannot be read.
#[derive(Clone, Copy)]
enum Table {
    /// The folder cannot be listed at all.
    NotListed,
    /// The listing fails at its entry.
    BreaksOff,
}

/// What:
///     `environment` is the two tables a step reads,
///     under `root`.
/// Why:
///     The lock table is empty and the process table is the broken one the control asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environment(root: string, table: Table): GuardEnvironment
/// ```
fn environment(
    root: &Path,
    table: Table,
) -> GuardEnvironment {
    // What: `join` appends one name to a path, and `fs::write(..).expect(..)` writes the bytes or ends the test.
    // Why: the lock table of the fixture holds no lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(join(root, 'locks'), '')
    // ```
    let lock_table: PathBuf = root.join("locks");
    fs::write(&lock_table, b"").expect("an empty lock table");
    let proc_root: PathBuf = root.join("proc");
    // What: `match` picks one arm per variant of `Table`, and the compiler refuses a missing one.
    // Why: a table that cannot be listed is a folder that is not there; one that breaks off is there and armed to fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (table === 'breaks-off') { fs.mkdirSync(join(procRoot, PROCESS_ENTRY)); armListingThatFailsAt(procRoot, PROCESS_ENTRY) }
    // ```
    match table {
        Table::NotListed => {}
        Table::BreaksOff => {
            fs::create_dir_all(proc_root.join(PROCESS_ENTRY)).expect("a process entry");
            arm_listing_that_fails_at(&proc_root, PROCESS_ENTRY);
        }
    }
    return GuardEnvironment {
        lock_table,
        proc_root,
        own_pid: -1,
    };
}

/// What:
///     `saying` counts the lines that hold `words`.
///     `&[String]` borrows a list of owned texts.
/// Why:
///     Each step has to say it once,
///     not once for each thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saying = (lines: string[], words: string): number => lines.filter((line) => line.includes(words)).length
/// ```
fn saying(
    lines: &[String],
    words: &str,
) -> usize {
    // What: `iter` walks the list, `filter` keeps the entries the closure `|line| ..` (an arrow function) says yes to,
    // and `count` counts them.
    // Why: the number of lines is what the control asserts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.filter((line) => line.includes(words)).length
    // ```
    return lines
        .iter()
        .filter(|line| return line.contains(words))
        .count();
}

/// Runs the units step over two profile directories that each hold a unit of an older compiler.
fn units_control(
    table: Table,
    profile_count: usize,
    words: &str,
) {
    // This test's own state directory, so no record of the account's is read or written.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let now: i64 = crate::lean_clock::pass_now();
    let mut profiles: Vec<(PathBuf, u64, ProfilePlace)> = Vec::new();
    let mut stale: Vec<PathBuf> = Vec::new();
    // What: `0..profile_count` counts from zero up to but not including the number.
    // Why: two directories show that the line is printed once for the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < profileCount; index += 1) { ... }
    // ```
    for index in 0..profile_count {
        let profile: PathBuf = make_profile(&root.path().join(index.to_string()), "debug");
        stale.extend(add_old_unit(
            &profile,
            "alpha",
            "00000000000000aa",
            111,
            now - 30 * DAY,
        ));
        add_old_unit(&profile, "beta", "00000000000000bb", 222, now - 3600);
        // What: `u64::MAX` is the largest number the type holds.
        // Why: no size cap removes anything, so the older-compiler sweep alone is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // profiles.push([profile, Number.MAX_SAFE_INTEGER, 'checkout-target'])
        // ```
        profiles.push((profile, u64::MAX, ProfilePlace::Checkout));
    }
    let pass = sweep_and_cap(
        &profiles,
        None,
        None,
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &environment(root.path(), table),
    );
    for path in &stale {
        assert!(path.exists(), "{} went: {:?}", path.display(), pass.lines);
    }
    assert_eq!(saying(&pass.lines, words), 1, "{:?}", pass.lines);
}

#[test]
fn units_stay_when_the_process_table_cannot_be_listed() {
    units_control(Table::NotListed, 2, NOT_LISTED);
}

#[test]
fn units_stay_when_the_listing_of_the_process_table_breaks_off() {
    // One directory, because the armed failure fires for one listing.
    units_control(Table::BreaksOff, 1, IN_PART);
}

/// Runs the record step over two verification directories that each hold an old record.
fn records_control(
    table: Table,
    directory_count: usize,
    words: &str,
) {
    // This test's own state directory, so no record of the account's is read or written.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let now: i64 = crate::lean_clock::pass_now();
    let mut directories: Vec<PathBuf> = Vec::new();
    let mut records: Vec<PathBuf> = Vec::new();
    for index in 0..directory_count {
        let directory: PathBuf = root.path().join(format!("verification-{index}"));
        let record: PathBuf = directory.join("test-1");
        fs::create_dir_all(&record).expect("a record");
        fs::write(record.join("log"), b"log").expect("a record's log");
        age_everything(&record, now - 30 * DAY);
        directories.push(directory);
        records.push(record);
    }
    let lines: Vec<String> = run_records(
        &directories,
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &environment(root.path(), table),
    );
    for record in &records {
        assert!(record.exists(), "{} went: {lines:?}", record.display());
    }
    assert_eq!(saying(&lines, words), 1, "{lines:?}");
}

#[test]
fn run_records_stay_when_the_process_table_cannot_be_listed() {
    records_control(Table::NotListed, 2, NOT_LISTED);
}

#[test]
fn run_records_stay_when_the_listing_of_the_process_table_breaks_off() {
    records_control(Table::BreaksOff, 1, IN_PART);
}

/// What:
///     `Removing` is a stand-in for rustup that removes the folder it is asked to.
///     `struct` declares an object type,
///     and `'a` says the object may not outlive the folder it borrows.
/// Why:
///     A toolchain that went is then visibly gone,
///     and no real rustup is run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Removing = { toolchains: string }
/// ```
struct Removing<'a> {
    /// The fixture's toolchain folder.
    toolchains: &'a Path,
}

/// What:
///     `impl Uninstaller for Removing` gives the type the interface's method.
/// Why:
///     The retirement calls it in rustup's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Removing implements Uninstaller { uninstall(name: string): void { fs.rmSync(join(this.toolchains, name), { recursive: true }) } }
/// ```
impl Uninstaller for Removing<'_> {
    /// What:
    ///     `Result<(), String>` is nothing on success or the reason as text.
    ///     `map_err` rewrites the error into that text.
    /// Why:
    ///     The interface's own signature.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// uninstall(directoryName: string): void
    /// ```
    fn uninstall(
        &self,
        directory_name: &str,
    ) -> Result<(), String> {
        return fs::remove_dir_all(self.toolchains.join(directory_name)).map_err(|error| {
            return error.to_string();
        });
    }
}

/// Makes an old dated nightly in the fixture's toolchain folder.
fn old_nightly(
    toolchains: &Path,
    date: &str,
) -> PathBuf {
    let path: PathBuf = toolchains.join(format!("nightly-{date}-x86_64-unknown-linux-gnu"));
    fs::create_dir_all(path.join("bin")).expect("a toolchain");
    age_everything(&path, crate::lean_clock::pass_now() - 30 * DAY);
    return path;
}

/// Runs the retirement over one old nightly and asserts it stays.
fn retirement_keeps(
    root: &Path,
    environment: &GuardEnvironment,
) {
    // This test's own state directory, so no record of the account's is read or written.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let toolchains: PathBuf = root.join("toolchains");
    let nightly: PathBuf = old_nightly(&toolchains, "2026-01-01");
    let installed: Vec<Installed> = installed_toolchains(&toolchains);
    let mut log: Vec<String> = Vec::new();
    let verdicts = retire_nightlies(
        &installed,
        &Pins::from_names(&HashSet::new()),
        &environment.proc_root,
        environment.own_pid,
        DAY,
        crate::lean_clock::pass_now(),
        false,
        &Removing {
            toolchains: &toolchains,
        },
        &Deadline::after(std::time::Duration::from_secs(60)),
        &mut log,
    );
    assert!(nightly.exists(), "{verdicts:?} {log:?}");
}

#[test]
fn a_toolchain_stays_when_the_process_table_cannot_be_listed() {
    let root = scratch();
    retirement_keeps(root.path(), &environment(root.path(), Table::NotListed));
}

#[test]
fn a_toolchain_stays_when_the_listing_of_the_process_table_breaks_off() {
    let root = scratch();
    retirement_keeps(root.path(), &environment(root.path(), Table::BreaksOff));
}

#[test]
fn a_toolchain_stays_when_only_the_listing_for_its_uses_breaks_off() {
    let root = scratch();
    let environment: GuardEnvironment = environment(root.path(), Table::BreaksOff);
    // The listing for the environments goes through whole, and the one for the uses breaks off.
    arm_listing_that_fails_at_after(&environment.proc_root, PROCESS_ENTRY, 1);
    retirement_keeps(root.path(), &environment);
}

/// Runs the toolchain step over `count` old nightlies and asserts its lines name the unread table once.
/// It is a dry run:
/// the real step holds the real rustup,
/// which no control may reach.
fn toolchain_lines_control(
    table: Table,
    count: usize,
    words: &str,
) {
    // This test's own state directory, so no record of the account's is read or written.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let toolchains: PathBuf = root.path().join("toolchains");
    for index in 0..count {
        old_nightly(&toolchains, &format!("2026-01-0{}", index + 1));
    }
    let lines: Vec<String> = run_toolchains(
        &toolchains,
        &Pins::from_names(&HashSet::new()),
        true,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &environment(root.path(), table),
    );
    assert_eq!(saying(&lines, words), 1, "{lines:?}");
    assert_eq!(saying(&lines, "would retire 0 "), 1, "{lines:?}");
}

#[test]
fn the_toolchain_step_says_once_that_the_process_table_cannot_be_listed() {
    toolchain_lines_control(Table::NotListed, 2, NOT_LISTED);
}

#[test]
fn the_toolchain_step_says_once_that_the_listing_of_the_process_table_breaks_off() {
    toolchain_lines_control(Table::BreaksOff, 2, IN_PART);
}

/// Runs the build folder step over two old build folders.
fn build_folder_control(
    table: Table,
    words: &str,
) {
    // This test's own state directory, so no record of the account's is read or written.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let trees_made: [PathBuf; 2] = [
        make_tree(&base, "ab/00000000000001", None),
        make_tree(&base, "ab/00000000000002", None),
    ];
    let trees = crate::lean_build_trees::list_trees_with_the_folders_not_listed(
        &base,
        &Deadline::after(std::time::Duration::from_secs(60)),
    )
    .expect("the base is listed")
    .trees;
    // What: the clock is stated ten days ahead.
    // Why: folders written this moment are then older than the age bar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = passNow() + 10 * DAY
    // ```
    let now: i64 = crate::lean_clock::pass_now() + 10 * DAY;
    let collection: FolderCollection = collect_build_folders(
        FolderCollectionRequest {
            owners: &Default::default(),
            base: &base,
            trees: &trees,
            age_bar_seconds: DAY,
            environment: &environment(root.path(), table),
            now,
            drive_total_bytes: 0,
            free_room: Box::new(|| return Some(u64::MAX)),
            dry_run: false,
            deadline: &Deadline::after(std::time::Duration::from_secs(60)),
            deleter: None,
        },
        &mut Vec::new(),
    );
    let lines: Vec<String> = collection_lines(&collection, false);
    for tree in &trees_made {
        assert!(tree.exists(), "{lines:?}");
    }
    assert_eq!(saying(&lines, words), 1, "{lines:?}");
}

#[test]
fn build_folders_stay_when_the_process_table_cannot_be_listed() {
    build_folder_control(Table::NotListed, NOT_LISTED);
}

#[test]
fn build_folders_stay_when_the_listing_of_the_process_table_breaks_off() {
    build_folder_control(Table::BreaksOff, IN_PART);
}
