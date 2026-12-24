//! Controls of the rule that forgets a mount point,
//! with stand-ins for what the computer says.

/// The record and the sets the rule reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map and Set
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Writing fixture folders and reading records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// A link that leads nowhere,
/// and a folder that refuses to be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync, chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// A stand-in's exit status is built from the number the kernel would give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a status is a number in TS.
/// ```
use std::os::unix::process::ExitStatusExt;
/// Paths of the fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What a stand-in for `zfs list` answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::{
    ExitStatus,
    Output,
};

/// The rule under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Computer, forgetWhatNothingCanMount, poolMountedAt } from './forgetting-a-mount-point';
/// ```
use super::{
    Computer,
    forget_what_nothing_can_mount,
};
/// The readers of the computer's answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as declares from './what-the-computer-declares';
/// ```
use crate::lean_mounts::what_the_computer_declares::{
    Answer,
    Declarations,
    ask_zfs,
    datasets_named,
    mount_point_of_unit_name,
    unit_mount_points,
};
/// Rows of a mount table written for a fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountTableLines } from './where-a-bind-mount-leads';
/// ```
use crate::lean_mounts::where_a_bind_mount_leads::mount_table_lines;
/// A disposable folder of this package's tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from '../test-scratch';
/// ```
use crate::test_scratch::scratch;

/// What the stand-in computer is told to say for one run of the rule.
struct Says {
    /// The answer about what is declared.
    answer: Answer,
    /// The folders the stand-in says are mounted now.
    mounted: Vec<PathBuf>,
    /// The mount table's text.
    table: String,
    /// The pool an earlier pass recorded for a mount point.
    pools: BTreeMap<PathBuf, String>,
}

/// A computer that declares nothing and has nothing mounted but `/`.
fn nothing_declared() -> Says {
    return Says {
        answer: Ok(Declarations::default()),
        mounted: vec![PathBuf::from("/")],
        table: String::new(),
        pools: BTreeMap::new(),
    };
}

/// A computer that declares a mount at each of these folders.
fn declaring(folders: &[&Path]) -> Says {
    let mut says: Says = nothing_declared();
    says.answer = Ok(Declarations {
        folders: folders
            .iter()
            .map(|folder| return folder.to_path_buf())
            .collect(),
        pools: BTreeSet::new(),
    });
    return says;
}

/// Runs the rule over these mount points and answers what stayed and what it said.
fn run(
    says: &Says,
    points: &[&Path],
    dry_run: bool,
) -> (BTreeSet<PathBuf>, Vec<String>) {
    let mut kept: BTreeSet<PathBuf> = points
        .iter()
        .map(|point| return point.to_path_buf())
        .collect();
    let mut notes: Vec<String> = Vec::new();
    forget_what_nothing_can_mount(
        &mut kept,
        &says.pools,
        &mount_table_lines(&says.table),
        &Computer {
            declared: &|| return says.answer.clone(),
            mounted_now: &|folder| return says.mounted.iter().any(|point| return point == folder),
        },
        dry_run,
        &mut notes,
    );
    return (kept, notes);
}

/// Whether the rule kept this one mount point.
fn keeps(
    says: &Says,
    point: &Path,
) -> bool {
    return run(says, &[point], false).0.contains(point);
}

/// A folder that holds a file,
/// so that a path beside it is answered by the file system under it.
fn folder_with_a_file(
    root: &Path,
    name: &str,
) -> PathBuf {
    let folder: PathBuf = root.join(name);
    fs::create_dir_all(&folder).expect("folder");
    fs::write(folder.join("file"), b"x").expect("file");
    return folder;
}

#[test]
fn a_folder_that_is_gone_and_that_nothing_declares_is_forgotten_and_said() {
    let root = scratch();
    let parent: PathBuf = folder_with_a_file(root.path(), "worktrees");
    let gone: PathBuf = parent.join("removed");
    let (kept, notes) = run(&nothing_declared(), &[&gone], false);
    assert!(kept.is_empty(), "{kept:?}");
    assert!(
        notes.iter().any(|note| return note.contains("forgot")),
        "{notes:?}"
    );
}

#[test]
fn a_folder_that_holds_files_of_its_own_and_that_nothing_declares_is_forgotten() {
    let root = scratch();
    let left: PathBuf = folder_with_a_file(root.path(), "left over");
    assert!(!keeps(&nothing_declared(), &left));
}

#[test]
fn a_dry_run_says_what_would_go_and_keeps_it() {
    let root = scratch();
    let gone: PathBuf = folder_with_a_file(root.path(), "p").join("removed");
    let (kept, notes) = run(&nothing_declared(), &[&gone], true);
    assert!(kept.contains(&gone));
    assert!(
        notes
            .iter()
            .any(|note| return note.contains("would forget")),
        "{notes:?}"
    );
}

#[test]
fn a_folder_mounted_now_is_kept() {
    let root = scratch();
    let point: PathBuf = folder_with_a_file(root.path(), "p").join("drive");
    let mut says: Says = nothing_declared();
    says.mounted.push(point.clone());
    assert!(keeps(&says, &point));
}

#[test]
fn a_folder_the_mount_table_names_is_kept() {
    let root = scratch();
    let point: PathBuf = folder_with_a_file(root.path(), "p").join("drive");
    let mut says: Says = nothing_declared();
    says.table = format!("9 1 0:9 / {} rw - ext4 /dev/sda1 rw\n", point.display());
    assert!(keeps(&says, &point));
}

#[test]
fn a_declared_folder_is_kept_while_nothing_is_mounted_there() {
    let root = scratch();
    let point: PathBuf = folder_with_a_file(root.path(), "p").join("dataset");
    assert!(keeps(&declaring(&[&point]), &point));
}

#[test]
fn a_mount_point_below_a_declared_mount_that_is_away_is_kept() {
    let root = scratch();
    let drive: PathBuf = folder_with_a_file(root.path(), "p").join("drive");
    let below: PathBuf = drive.join("nested");
    assert!(keeps(&declaring(&[&drive]), &below));
}

#[test]
fn a_mount_point_below_a_kept_one_that_is_not_mounted_is_kept() {
    let root = scratch();
    let drive: PathBuf = root.path().join("drive");
    fs::create_dir(&drive).expect("the empty folder of an unplugged drive");
    fs::write(root.path().join("file"), b"x").expect("file");
    let below: PathBuf = drive.join("nested");
    let (kept, _notes) = run(&nothing_declared(), &[&below, &drive], false);
    assert_eq!(kept, BTreeSet::from([drive, below]));
}

#[test]
fn an_empty_folder_is_kept_as_one_waiting_for_a_mount() {
    let root = scratch();
    let empty: PathBuf = root.path().join("usb");
    fs::create_dir(&empty).expect("empty");
    assert!(keeps(&nothing_declared(), &empty));
}

#[test]
fn a_symbolic_link_at_the_path_is_kept() {
    let root = scratch();
    let target: PathBuf = folder_with_a_file(root.path(), "target");
    let link: PathBuf = root.path().join("link");
    symlink(&target, &link).expect("link");
    assert!(keeps(&nothing_declared(), &link));
}

#[test]
fn a_mount_point_below_a_link_that_leads_nowhere_is_kept() {
    let root = scratch();
    let link: PathBuf = root.path().join("link");
    symlink(root.path().join("nowhere"), &link).expect("link");
    assert!(keeps(&nothing_declared(), &link.join("below")));
}

#[test]
fn a_folder_that_cannot_be_listed_is_kept() {
    let root = scratch();
    let closed: PathBuf = folder_with_a_file(root.path(), "closed");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).expect("close");
    let kept: bool = keeps(&nothing_declared(), &closed);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).expect("open");
    assert!(kept);
}

#[test]
fn a_path_that_cannot_be_looked_at_is_kept() {
    let root = scratch();
    let closed: PathBuf = folder_with_a_file(root.path(), "closed");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).expect("close");
    let kept: bool = keeps(&nothing_declared(), &closed.join("below"));
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).expect("open");
    assert!(kept);
}

#[test]
fn a_question_with_no_answer_keeps_every_mount_point_and_says_why() {
    let root = scratch();
    let gone: PathBuf = folder_with_a_file(root.path(), "p").join("removed");
    let mut says: Says = nothing_declared();
    says.answer = Err(String::from("zfs list: no answer"));
    let (kept, notes) = run(&says, &[&gone], false);
    assert!(kept.contains(&gone));
    assert!(
        notes
            .iter()
            .any(|note| return note.contains("zfs list: no answer")),
        "{notes:?}"
    );
}

#[test]
fn a_mount_point_of_a_pool_that_is_not_imported_is_kept_and_of_an_imported_pool_forgotten() {
    let root = scratch();
    let gone: PathBuf = folder_with_a_file(root.path(), "p").join("dataset");
    let mut says: Says = nothing_declared();
    says.pools.insert(gone.clone(), String::from("tank"));
    assert!(keeps(&says, &gone), "the pool is exported");
    says.answer = Ok(Declarations {
        folders: Vec::new(),
        pools: BTreeSet::from([String::from("tank")]),
    });
    assert!(
        !keeps(&says, &gone),
        "the pool is there and the dataset is not"
    );
}

/// A snapshot folder of the dataset mounted at `home`,
/// and the table's row for that dataset.
fn snapshot_of_a_mounted_dataset(home: &Path) -> (PathBuf, String) {
    let row: String = format!("9 1 0:9 / {} rw - zfs tank/home rw\n", home.display());
    return (home.join(".zfs/snapshot/hourly"), row);
}

#[test]
fn a_snapshot_folder_of_a_mounted_dataset_is_forgotten_whatever_the_questions_say() {
    let root = scratch();
    let (snapshot, row) = snapshot_of_a_mounted_dataset(root.path());
    let mut says: Says = nothing_declared();
    says.answer = Err(String::from("zfs list: no answer"));
    says.mounted.push(snapshot.clone());
    says.table = row;
    assert!(!keeps(&says, &snapshot));
}

#[test]
fn a_snapshot_folder_of_a_dataset_that_is_away_is_kept() {
    let root = scratch();
    let home: PathBuf = folder_with_a_file(root.path(), "p").join("home");
    let (snapshot, _row) = snapshot_of_a_mounted_dataset(&home);
    assert!(keeps(&declaring(&[&home]), &snapshot));
}

#[test]
fn a_folder_of_that_name_on_another_file_system_is_judged_as_any_other() {
    let root = scratch();
    let (snapshot, row) = snapshot_of_a_mounted_dataset(root.path());
    let mut says: Says = nothing_declared();
    says.mounted.push(snapshot.clone());
    says.table = row.replace(" - zfs ", " - ext4 ");
    assert!(
        keeps(&says, &snapshot),
        "it is mounted, and no snapshot folder of ZFS"
    );
}

#[test]
fn a_unit_name_is_read_back_as_its_mount_point() {
    for (name, point) in [
        ("-.mount", "/"),
        ("mnt-old\\x20disk.mount", "/mnt/old disk"),
        ("srv-a\\x2db.automount", "/srv/a-b"),
    ] {
        assert_eq!(
            mount_point_of_unit_name(name.as_bytes()),
            Some(PathBuf::from(point)),
            "{name}"
        );
    }
    assert_eq!(mount_point_of_unit_name(b"cargo.service"), None);
}

#[test]
fn units_are_listed_from_every_folder_that_is_there() {
    let root = scratch();
    fs::write(root.path().join("mnt-x.mount"), b"").expect("unit");
    let found = unit_mount_points(&[root.path().join("absent"), root.path().to_path_buf()]);
    assert_eq!(found, Ok(vec![PathBuf::from("/mnt/x")]));
}

#[test]
fn a_unit_folder_that_cannot_be_listed_is_no_answer() {
    let root = scratch();
    let file: PathBuf = root.path().join("not a folder");
    fs::write(&file, b"").expect("file");
    assert!(unit_mount_points(&[file]).is_err());
}

/// A stand-in for what `zfs list -H` printed,
/// built from `zfs-list(8)`:
/// tab-separated columns,
/// one dataset to a line.
fn zfs_printed(
    status: i32,
    text: &str,
) -> Output {
    return Output {
        status: ExitStatus::from_raw(status << 8),
        stdout: text.as_bytes().to_vec(),
        stderr: b"a stand-in's error".to_vec(),
    };
}

#[test]
fn every_dataset_that_can_be_mounted_declares_its_folder_and_every_dataset_names_its_pool() {
    let printed: Output = zfs_printed(
        0,
        "tank\tnone\toff\ntank/a\t/mnt/a\ton\ntank/b\t/mnt/b\tnoauto\ntank/c\t/mnt/c\toff\nold/d\tlegacy\ton\n",
    );
    let found: Declarations = datasets_named(&printed).expect("answered");
    assert_eq!(
        found.folders,
        vec![PathBuf::from("/mnt/a"), PathBuf::from("/mnt/b")]
    );
    assert_eq!(
        found.pools,
        BTreeSet::from([String::from("old"), String::from("tank")])
    );
}

#[test]
fn a_zfs_that_fails_or_prints_something_else_is_no_answer() {
    assert!(datasets_named(&zfs_printed(1, "")).is_err());
    assert!(datasets_named(&zfs_printed(0, "tank only\n")).is_err());
}

#[test]
fn no_zfs_program_is_an_answer_only_without_the_kernel_module() {
    let root = scratch();
    let none = root.path().as_os_str();
    let found: Declarations = ask_zfs(none, &root.path().join("no module")).expect("no ZFS here");
    assert!(found.folders.is_empty() && found.pools.is_empty());
    assert!(
        ask_zfs(none, root.path()).is_err(),
        "the module is there and nothing can ask it"
    );
}
