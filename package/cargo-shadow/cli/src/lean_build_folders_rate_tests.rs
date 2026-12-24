//! A measured run over fixture folders:
//! how many build folders a minute the free-room rule removes.
//! It is ignored in the suite because it only prints a rate;
//! run it with `cargo nextest run --run-ignored only` and read its standard error.

/// What:
///     The request the step is given.
/// Why:
///     The run states its own free room,
///     which stays at nothing so every folder is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderCollectionRequest } from './lean-build-folders';
/// ```
use super::FolderCollectionRequest;
/// What:
///     The entry point of the whole step,
///     which answers once every removal has ended.
/// Why:
///     The rate is taken over the whole step,
///     claims and deletions together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectBuildFolders } from './lean-build-folders';
/// ```
use super::collect_build_folders;
/// What:
///     The listing of the trees under a build base.
/// Why:
///     The step takes its folders from this listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listTrees } from './lean-build-trees';
/// ```
use crate::lean_build_trees::list_trees;
/// What:
///     The deadline of a run.
/// Why:
///     The measured run gets one it cannot reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from './lean-identity';
/// ```
use crate::lean_identity::Deadline;
/// What:
///     The age bar and the free-room bound.
/// Why:
///     The fixtures are younger than the one,
///     and the drive is sized from the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DAY_SECONDS, FREE_SPACE_BOUND_BYTES } from './lean-policy';
/// ```
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
};
/// What:
///     The reading of the process table that the step makes before it claims a folder.
/// Why:
///     The run times one reading by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanProcesses } from './lean-proc-scan';
/// ```
use crate::lean_proc_scan::scan_processes;
/// What:
///     The fixture builders every build-folder test shares,
///     and the guard environment that reads this computer's own process table.
/// Why:
///     The process table is read before each claim,
///     so its real size is part of the rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ageEverything, makeTree, realEnvironment } from './lean-test-support';
/// ```
use crate::lean_test_support::{
    age_everything,
    make_tree,
    real_environment,
};
/// What:
///     The scratch folder that is removed when the test ends.
/// Why:
///     Fixtures never go under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch';
/// ```
use crate::test_scratch::scratch;
/// What:
///     Files,
///     paths and two clocks:
///     `Instant` measures a span and `SystemTime` says what time it is.
/// Why:
///     The run writes fixtures,
///     ages them and times the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    path::PathBuf,
    time::{
        Duration,
        Instant,
        SystemTime,
        UNIX_EPOCH,
    },
};

/// How many fixture folders one measured run removes.
const FOLDERS: usize = 400;

/// How many files each fixture folder holds besides what every fixture tree has.
const FILES_IN_EACH: usize = 300;

/// The size of each of those files.
const BYTES_IN_EACH: usize = 16 * 1024;

#[test]
#[ignore = "a measurement that prints a rate; run it by name"]
fn folders_a_minute_while_room_is_short() {
    // What: `scratch()` makes a folder that is deleted when `root` goes out of scope.
    // Why: the fixtures of one run must not stay for the next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch()
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // A clock two days ahead, as the other controls use, so a status-change time of this moment does not decide the age.
    let now: i64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs() as i64
        + 2 * DAY_SECONDS;
    // What: `vec![7u8; N]` is a list of N bytes that are all 7.
    // Why: the contents of every fixture file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = new Uint8Array(BYTES_IN_EACH).fill(7)
    // ```
    let contents: Vec<u8> = vec![7u8; BYTES_IN_EACH];
    for folder in 0..FOLDERS {
        let tree: PathBuf = make_tree(&base, &format!("ab/{folder:014x}"), None);
        for file in 0..FILES_IN_EACH {
            fs::write(
                tree.join("debug")
                    .join("deps")
                    .join(format!("object-{file}")),
                &contents,
            )
            .expect("a fixture file");
        }
        age_everything(&tree, now - 3600);
    }
    let trees = list_trees(&base, &Deadline::after(Duration::from_secs(600)))
        .expect("a fixture base is listed whole");
    // What: one reading of this computer's process table, timed by itself.
    // Why: every folder is claimed only after its own reading, so this time is the floor of one claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = now(); scanProcesses('/proc', [base]); const oneScan = now() - before
    // ```
    let before_scan: Instant = Instant::now();
    let _report = scan_processes(
        &real_environment().proc_root,
        &[base.as_path()],
        &[],
        -1,
        &Deadline::after(Duration::from_secs(60)),
    );
    eprintln!(
        "measured: one reading of the process table took {:?}",
        before_scan.elapsed()
    );
    let started: Instant = Instant::now();
    let collection = collect_build_folders(
        FolderCollectionRequest {
            owners: &Default::default(),
            base: &base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment: &real_environment(),
            now,
            drive_total_bytes: 4 * FREE_SPACE_BOUND_BYTES,
            free_room: Box::new(|| return Some(0)),
            dry_run: false,
            deadline: &Deadline::after(Duration::from_secs(600)),
            deleter: None,
        },
        &mut Vec::new(),
    );
    let elapsed: Duration = started.elapsed();
    assert_eq!(
        collection.removed_for_room, FOLDERS,
        "{}",
        collection.removed_for_room
    );
    eprintln!(
        "measured: {FOLDERS} folders of {FILES_IN_EACH} files removed for room in {elapsed:?}, {:.0} folders a minute",
        FOLDERS as f64 * 60.0 / elapsed.as_secs_f64()
    );
}
