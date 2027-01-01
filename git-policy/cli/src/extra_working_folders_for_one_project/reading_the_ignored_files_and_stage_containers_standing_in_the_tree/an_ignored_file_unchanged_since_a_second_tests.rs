//! What:
//!  Controls for which differing ignored files of a ZFS clone keep nothing:
//!  only a file the compared checkout also has,
//!  that nothing changed since the add's snapshot.
//! Why:
//!  The answer removes files,
//!  so each way a file can stop being the add's needs a control that fails when it is not noticed.
//!  A folder under `/tmp` or `/var/tmp` stands in for the clone:
//!  change times move there as on ZFS,
//!  and the guest controls ask the same on a real clone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(ignoredEntriesAloneHere(git, worktree, admin, main, () => second).count).toBe(1);
//! ```

use super::{
    AddMoment,
    unchanged_since,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::{
    copy_file_exclusive_with,
    try_clone,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::{
    BirthTimes,
    with_birth_times,
};
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_files::{
    AloneHere,
    TheAddsSnapshot,
    ignored_entries_alone_here,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::os::unix::fs::{
    MetadataExt as _,
    PermissionsExt as _,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Longer than the rest of the second a file was written in,
/// and than the lag of the kernel's coarse clock behind it.
const PAST_THE_NEXT_SECOND: Duration = Duration::from_millis(1100);

/// The differing file every control asks about,
/// inside a folder of the worktree.
const DRAFT: &str = "local/draft.secret";

/// What:
///  A main checkout and a linked worktree that both ignore `*.secret`,
///  the worktree holding `local/draft.secret` with other bytes than the main checkout's.
/// Why:
///  Every control starts from the state of a main checkout changed after the add.
struct Scene {
    main: PathBuf,
    worktree: PathBuf,
    admin: PathBuf,
    /// The second the add's snapshot is taken to be:
    /// the one after everything the scene wrote.
    second: i64,
}

fn write(
    path: &Path,
    bytes: &str,
) {
    std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("the folder");
    std::fs::write(path, bytes).expect("a fixture file");
}

/// Set up the files,
/// then wait until the clock is past the second the scene calls the snapshot's.
fn scene(
    label: &str,
    before_the_snapshot: impl FnOnce(&Path),
) -> Scene {
    let root: PathBuf = fixture(label);
    let main: PathBuf = repository(root.as_path(), "main");
    write(main.join(".gitignore").as_path(), "*.secret\n");
    git(main.as_path(), &["add", "--", ".gitignore"]);
    git(main.as_path(), &["commit", "--quiet", "--message=ignore"]);
    let worktree: PathBuf = root.join("worktree");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    write(
        main.join(DRAFT).as_path(),
        "the main checkout's newer text\n",
    );
    write(worktree.join(DRAFT).as_path(), "the text the add brought\n");
    before_the_snapshot(worktree.as_path());
    // The file system's own clock dates a file written last, so nothing the scene wrote lies in the snapshot's second.
    let written_last: PathBuf = root.join("written-last");
    write(written_last.as_path(), "");
    let written: i64 = std::fs::symlink_metadata(written_last.as_path())
        .expect("the file written last")
        .ctime();
    std::thread::sleep(PAST_THE_NEXT_SECOND * 2);
    return Scene {
        admin: main.join(".git").join("worktrees").join("worktree"),
        main,
        worktree,
        second: written + 1,
    };
}

/// A snapshot that answers what the control says.
struct ASecond(Option<i64>);

impl TheAddsSnapshot for ASecond {
    fn second(&self) -> Option<i64> {
        return self.0;
    }
}

fn alone_with(
    scene: &Scene,
    second: Option<i64>,
) -> AloneHere {
    return ignored_entries_alone_here(
        &git_context(),
        scene.worktree.as_path(),
        scene.admin.as_path(),
        Some(scene.main.as_path()),
        &ASecond(second),
    )
    .expect("Git lists the ignored files");
}

fn alone(scene: &Scene) -> AloneHere {
    return alone_with(scene, Some(scene.second));
}

/// The ignored folder rule would hide the file in a whole ignored folder,
/// so the folder holds a tracked file too.
fn keep_the_folder_listed(worktree: &Path) {
    write(worktree.join("local/tracked.txt").as_path(), "tracked\n");
    git(worktree, &["add", "--", "local/tracked.txt"]);
}

#[test]
fn a_file_nothing_changed_since_the_snapshot_keeps_nothing_though_main_differs() {
    let scene: Scene = scene("unchanged-untouched", keep_the_folder_listed);
    let found: AloneHere = alone(&scene);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn without_a_snapshot_to_date_it_against_a_differing_file_is_named() {
    let scene: Scene = scene("unchanged-no-second", keep_the_folder_listed);
    let found: AloneHere = alone_with(&scene, None);
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn a_file_changed_in_the_second_of_the_snapshot_is_named() {
    let scene: Scene = scene("unchanged-same-second", keep_the_folder_listed);
    let found: AloneHere = alone_with(&scene, Some(scene.second - 1));
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn a_file_written_after_the_snapshot_is_named_also_with_its_time_set_back() {
    let scene: Scene = scene("unchanged-written", keep_the_folder_listed);
    let path: PathBuf = scene.worktree.join(DRAFT);
    write(path.as_path(), "the person's own\n");
    std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the draft opens")
        .set_modified(SystemTime::UNIX_EPOCH)
        .expect("the modification time is set into the past");
    let found: AloneHere = alone(&scene);
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn an_inherited_unchanged_file_keeps_nothing_with_the_source_still_there() {
    let scene: Scene = scene("unchanged-source-same", keep_the_folder_listed);
    write(
        scene.main.join(DRAFT).as_path(),
        "the text the add brought\n",
    );
    let found: AloneHere = alone(&scene);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_unchanged_file_the_compared_checkout_lacks_keeps_nothing() {
    let scene: Scene = scene("unchanged-last-copy", keep_the_folder_listed);
    std::fs::remove_file(scene.main.join(DRAFT)).expect("main drops its file");
    let found: AloneHere = alone(&scene);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_unchanged_file_keeps_nothing_where_the_compared_checkout_has_another_kind() {
    let scene: Scene = scene("unchanged-other-kind", keep_the_folder_listed);
    let there: PathBuf = scene.main.join(DRAFT);
    std::fs::remove_file(there.as_path()).expect("main drops its file");
    std::os::unix::fs::symlink("elsewhere", there.as_path()).expect("a link in its place");
    let found: AloneHere = alone(&scene);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_file_whose_content_changed_alone_is_named() {
    let scene: Scene = scene("unchanged-content-only", keep_the_folder_listed);
    let path: PathBuf = scene.worktree.join(DRAFT);
    let before = std::fs::symlink_metadata(path.as_path())
        .expect("the draft")
        .modified()
        .expect("a modification time");
    write(path.as_path(), "the text the add BROUGHT\n");
    std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the draft opens")
        .set_modified(before)
        .expect("the modification time is put back");
    let found: AloneHere = alone(&scene);
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn a_file_whose_time_changed_alone_is_named() {
    let scene: Scene = scene("unchanged-time-only", keep_the_folder_listed);
    let path: PathBuf = scene.worktree.join(DRAFT);
    std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the draft opens")
        .set_modified(SystemTime::UNIX_EPOCH)
        .expect("the modification time changes");
    let found: AloneHere = alone(&scene);
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn a_link_whose_target_changed_alone_is_named() {
    let root: PathBuf = fixture("unchanged-link-target");
    let main: PathBuf = repository(root.as_path(), "main");
    write(main.join(".gitignore").as_path(), "*.secret\n");
    git(main.as_path(), &["add", "--", ".gitignore"]);
    git(main.as_path(), &["commit", "--quiet", "--message=ignore"]);
    let worktree: PathBuf = root.join("worktree");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    write(main.join("local/tracked.txt").as_path(), "tracked\n");
    write(worktree.join("local/tracked.txt").as_path(), "tracked\n");
    git(worktree.as_path(), &["add", "--", "local/tracked.txt"]);
    let main_link: PathBuf = main.join(DRAFT);
    let link: PathBuf = worktree.join(DRAFT);
    std::fs::create_dir_all(link.parent().expect("a folder")).expect("the local folder");
    std::os::unix::fs::symlink("first-target", main_link.as_path()).expect("main's link");
    std::os::unix::fs::symlink("first-target", link.as_path()).expect("the add's link");
    let second: i64 = std::fs::symlink_metadata(link.as_path())
        .expect("the link")
        .ctime()
        + 1;
    std::thread::sleep(PAST_THE_NEXT_SECOND * 2);
    std::fs::remove_file(link.as_path()).expect("the link goes");
    std::os::unix::fs::symlink("second-target", link.as_path()).expect("the target changes");
    let admin: PathBuf = main.join(".git").join("worktrees").join("worktree");
    let found: AloneHere = ignored_entries_alone_here(
        &git_context(),
        worktree.as_path(),
        admin.as_path(),
        Some(main.as_path()),
        &ASecond(Some(second)),
    )
    .expect("Git lists the ignored files");
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn a_file_the_add_did_not_bring_is_named() {
    let scene: Scene = scene("unchanged-added-later", keep_the_folder_listed);
    write(scene.main.join("later.secret").as_path(), "main's\n");
    write(
        scene.worktree.join("later.secret").as_path(),
        "the worktree's\n",
    );
    let found: AloneHere = alone(&scene);
    assert_eq!(found.shown, vec![String::from("later.secret")], "{found:?}");
}

/// One thing a person can do to a file or its folders after the add,
/// none of which is a write of the file.
fn named_after(
    label: &str,
    change: impl FnOnce(&Path),
) {
    let scene: Scene = scene(label, |worktree: &Path| {
        keep_the_folder_listed(worktree);
        write(
            worktree.join("other/draft.secret").as_path(),
            "another file\n",
        );
        write(worktree.join("other/tracked.txt").as_path(), "tracked\n");
    });
    change(scene.worktree.as_path());
    let found: AloneHere = alone(&scene);
    assert!(
        found.shown.contains(&String::from(DRAFT)),
        "{label}: {found:?}"
    );
}

#[test]
fn a_file_moved_over_it_is_named() {
    named_after("unchanged-moved-over", |worktree: &Path| {
        std::fs::rename(worktree.join("other/draft.secret"), worktree.join(DRAFT))
            .expect("the other file takes its place");
    });
}

#[test]
fn a_file_with_a_changed_mode_is_named() {
    named_after("unchanged-mode", |worktree: &Path| {
        std::fs::set_permissions(worktree.join(DRAFT), std::fs::Permissions::from_mode(0o600))
            .expect("the mode changes");
    });
}

#[test]
fn a_file_given_a_second_name_is_named() {
    named_after("unchanged-hard-link", |worktree: &Path| {
        std::fs::hard_link(worktree.join(DRAFT), worktree.join("second-name.secret"))
            .expect("a second name");
    });
}

/// What:
///  A cloned file moved along with a folder onto the ignored path keeps nothing.
/// Why:
///  Its birth time is before the clone's snapshot and its own change time is before that snapshot,
///  so the file came with the clone;
///  moving it about inside the clone changed only its folders.
#[test]
fn a_file_of_a_folder_put_in_place_of_its_folder_in_a_clone_keeps_nothing() {
    let scene: Scene = scene("unchanged-folder-swapped", |worktree: &Path| {
        keep_the_folder_listed(worktree);
        write(
            worktree.join("other/draft.secret").as_path(),
            "another file
",
        );
        write(
            worktree.join("other/tracked.txt").as_path(),
            "tracked
",
        );
    });
    std::fs::rename(scene.worktree.join("local"), scene.worktree.join("aside"))
        .expect("the folder moves");
    std::fs::rename(scene.worktree.join("other"), scene.worktree.join("local"))
        .expect("another folder takes its name");
    let found: AloneHere = alone(&scene);
    assert!(found.is_empty(), "{found:?}");
}

/// What:
///  A cloned file whose folder gained a later name keeps nothing,
///  as a package relink after the add does.
/// Why:
///  The file came with the clone and its own change time is before the snapshot,
///  so the folder's change cannot put an older file there.
#[test]
fn a_file_kept_while_a_later_name_joins_its_folder_keeps_nothing() {
    let scene: Scene = scene("unchanged-sibling-added", keep_the_folder_listed);
    write(
        worktree_join(&scene, "local/sibling.txt").as_path(),
        "a later sibling
",
    );
    let found: AloneHere = alone(&scene);
    assert!(found.is_empty(), "{found:?}");
}

/// What:
///  A clone's file whose folder gained a later name keeps the worktree when the file system reports no birth time.
/// Why:
///  Without a birth time the strict folder rule is all that is left,
///  and it keeps the worktree rather than risk an older file moved in.
#[test]
fn a_file_kept_while_a_later_name_joins_its_folder_is_named_without_birth_times() {
    let scene: Scene = scene("unchanged-sibling-added-hidden", keep_the_folder_listed);
    write(
        worktree_join(&scene, "local/sibling.txt").as_path(),
        "a later sibling
",
    );
    let found: AloneHere = with_birth_times(BirthTimes::Hidden, || return alone(&scene));
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

/// What:
///  A file of an older folder copied into a clone after its snapshot,
///  then touched by a name made and removed in that folder,
///  keeps the worktree.
/// Why:
///  The copy from outside the dataset gave the file a new change time,
///  so it keeps the worktree by its own change time alone.
#[test]
fn a_file_of_an_older_folder_copied_into_a_clone_and_touched_is_named() {
    let scene: Scene = scene("unchanged-folder-copied-into-clone", keep_the_folder_listed);
    let incoming: PathBuf = scene.worktree.join("incoming");
    write(
        incoming.join("draft.secret").as_path(),
        "older moved file
",
    );
    write(
        incoming.join("note.txt").as_path(),
        "a note
",
    );
    std::fs::File::options()
        .write(true)
        .open(incoming.join("draft.secret").as_path())
        .expect("the draft opens")
        .set_modified(SystemTime::UNIX_EPOCH)
        .expect("the older modification time stays");
    write(
        scene.main.join("local/nested/draft.secret").as_path(),
        "the compared checkout's file
",
    );
    std::fs::create_dir_all(scene.worktree.join("local").as_path()).expect("the local folder");
    std::fs::rename(
        incoming.as_path(),
        scene.worktree.join("local/nested").as_path(),
    )
    .expect("the older folder takes the ignored path");
    git(
        scene.worktree.as_path(),
        &["add", "--", "local/nested/note.txt"],
    );
    let swap: PathBuf = scene.worktree.join("local/nested/swap");
    write(
        swap.as_path(),
        "temporary
",
    );
    std::fs::remove_file(swap.as_path()).expect("the temporary name goes");
    let found: AloneHere = alone(&scene);
    assert_eq!(
        found.shown,
        vec![String::from("local/nested/draft.secret")],
        "{found:?}"
    );
}

/// What:
///  The modification time of a record written now below `root`,
///  as seconds and nanoseconds since 1970.
/// Why:
///  An ordinary add's moment is the time the file system gave the record it writes,
///  and the kernel takes the times of files from a clock that runs a few milliseconds behind the exact one.
///  A moment read from the exact clock can therefore lie after a change made later,
///  and that change then looks older than the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordWrittenNow = (root) => { writeFileSync(join(root, 'record'), ''); return mtimeInParts(join(root, 'record')); };
/// ```
fn record_written_now(root: &Path) -> (i64, u32) {
    let record: PathBuf = root.join("record-the-add-writes");
    write(
        record.as_path(),
        "written after the copy
",
    );
    let entry = std::fs::symlink_metadata(record.as_path()).expect("the record is read");
    return (
        entry.mtime(),
        u32::try_from(entry.mtime_nsec()).expect("the nanoseconds fit"),
    );
}

/// What:
///  An ordinary add's copied file whose folder gained a name after the record is unchanged.
/// Why:
///  It was born after the registration folder and changed before the record was written,
///  so the folder's relink cannot put an older file there.
#[test]
fn an_ordinary_add_copied_file_whose_folder_gained_a_name_is_unchanged() {
    let root: PathBuf = fixture("unchanged-ordinary-copied-relink");
    let worktree: PathBuf = root.join("worktree");
    let admin: PathBuf = root.join("admin");
    let modules: PathBuf = worktree.join("package/x/node_modules");
    std::fs::create_dir_all(modules.as_path()).expect("the modules folder");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    let copied: PathBuf = modules.join("draft.secret");
    write(
        copied.as_path(),
        "the text the add brought
",
    );
    // A copied file keeps the source's older modification time.
    std::fs::File::options()
        .write(true)
        .open(copied.as_path())
        .expect("the copied file opens")
        .set_modified(SystemTime::now() - Duration::from_secs(60))
        .expect("the old modification time stays");
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(root.as_path());
    std::thread::sleep(Duration::from_millis(20));
    write(
        modules.join("sibling.txt").as_path(),
        "a later sibling
",
    );
    let add: AddMoment = AddMoment::ordinary(moment.0, moment.1, admin.as_path());
    assert!(
        unchanged_since(worktree.as_path(), copied.as_path(), add),
        "the copied file was born after the registration folder and changed before the record"
    );
    let hidden: bool = with_birth_times(BirthTimes::Hidden, || {
        return unchanged_since(
            worktree.as_path(),
            copied.as_path(),
            AddMoment::ordinary(moment.0, moment.1, admin.as_path()),
        );
    });
    assert!(
        !hidden,
        "without birth times the changed folder keeps the worktree"
    );
}

/// What:
///  A note written elsewhere while an ordinary add ran and moved into the new worktree afterwards keeps the worktree,
///  even though it was born after the registration folder and changed before the record.
/// Why:
///  Its modification time is newer than the registration folder,
///  unlike a copied file's older source time.
#[test]
fn an_ordinary_add_note_written_while_it_ran_is_named() {
    let root: PathBuf = fixture("unchanged-ordinary-note-during-add");
    let worktree: PathBuf = root.join("worktree");
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    std::thread::sleep(Duration::from_millis(20));
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    let note: PathBuf = worktree.join("local/note.secret");
    write(
        note.as_path(),
        "written while the add ran
",
    );
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(root.as_path());
    std::thread::sleep(Duration::from_millis(20));
    write(
        worktree.join("local/sibling.txt").as_path(),
        "a later sibling
",
    );
    let add: AddMoment = AddMoment::ordinary(moment.0, moment.1, admin.as_path());
    assert!(
        !unchanged_since(worktree.as_path(), note.as_path(), add),
        "a note written after the registration folder keeps the worktree"
    );
}

/// What:
///  An ordinary add's file born before the registration folder,
///  moved in with its older folder and then touched by a name made and removed there,
///  keeps the worktree.
/// Why:
///  Its birth time is older than the add whatever its folders' times say.
#[test]
fn a_file_of_an_older_folder_moved_into_an_ordinary_add_is_named() {
    let root: PathBuf = fixture("unchanged-ordinary-older-folder");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree folder");
    let incoming: PathBuf = root.join("incoming");
    write(
        incoming.join("draft.secret").as_path(),
        "older moved file
",
    );
    write(
        incoming.join("note.txt").as_path(),
        "a note
",
    );
    std::thread::sleep(PAST_THE_NEXT_SECOND);
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    let moved: PathBuf = worktree.join("local/nested");
    std::fs::rename(incoming.as_path(), moved.as_path()).expect("the older folder moves in");
    let moment: (i64, u32) = record_written_now(root.as_path());
    let swap: PathBuf = moved.join("swap");
    write(
        swap.as_path(),
        "temporary
",
    );
    std::fs::remove_file(swap.as_path()).expect("the temporary name goes");
    let add: AddMoment = AddMoment::ordinary(moment.0, moment.1, admin.as_path());
    assert!(
        !unchanged_since(
            worktree.as_path(),
            moved.join("draft.secret").as_path(),
            add
        ),
        "a file born before the registration folder keeps the worktree"
    );
}

/// What:
///  A root with an ignored source file older than the registration folder,
///  a worktree folder made after that folder,
///  and the registration folder itself.
/// Why:
///  Every copy control below puts a new inode into the worktree after the registration folder
///  and must still be judged as the add's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, worktree, admin, source } = copyScene('label');
/// ```
struct CopyScene {
    root: PathBuf,
    worktree: PathBuf,
    admin: PathBuf,
    source: PathBuf,
}

/// What:
///  The root,
///  worktree,
///  registration folder and source file of one copy control.
/// Why:
///  Every copy control starts with a source older than the registration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = copyScene('label');
/// ```
fn copy_scene(label: &str) -> CopyScene {
    let root: PathBuf = fixture(label);
    let source: PathBuf = root.join("source.secret");
    write(source.as_path(), "the text the add brought\n");
    // A copied file keeps the source's older modification time.
    std::fs::File::options()
        .write(true)
        .open(source.as_path())
        .expect("the source file opens")
        .set_modified(SystemTime::now() - Duration::from_secs(60))
        .expect("the old modification time stays");
    std::thread::sleep(Duration::from_millis(20));
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    std::thread::sleep(Duration::from_millis(20));
    return CopyScene {
        root,
        worktree,
        admin,
        source,
    };
}

/// What:
///  The moment an ordinary add wrote its record in `scene`.
/// Why:
///  A control's add moment is the time of a record written there,
///  never the exact clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const add = addMomentAfterRecord(scene);
/// ```
fn add_moment_after_record(scene: &CopyScene) -> AddMoment {
    // The record is written past the clock tick the copy's own change time may share,
    // so the copy stays strictly before the moment.
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(scene.root.as_path());
    return AddMoment::ordinary(moment.0, moment.1, scene.admin.as_path());
}

/// What:
///  A clone request that refuses every clone.
/// Why:
///  The byte-copy control runs it to take the plain copy path on every filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noClone = (_source, _destination) => false;
/// ```
fn no_clone(
    _source: &std::fs::File,
    _destination: &std::fs::File,
) -> bool {
    return false;
}

/// What:
///  A file born before an ordinary add's registration folder,
///  moved in with its older folder before the record and untouched after,
///  keeps the worktree.
/// Why:
///  Its folder's change time and its own change time both lie before the record,
///  so only its birth time before the registration folder shows it did not come from the add.
#[test]
fn a_file_of_an_older_folder_moved_in_before_the_record_and_untouched_is_named() {
    let root: PathBuf = fixture("unchanged-ordinary-older-folder-before-record");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree folder");
    let incoming: PathBuf = root.join("incoming");
    write(
        incoming.join("draft.secret").as_path(),
        "older moved file\n",
    );
    std::thread::sleep(PAST_THE_NEXT_SECOND);
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    let moved: PathBuf = worktree.join("local/nested");
    std::fs::rename(incoming.as_path(), moved.as_path()).expect("the older folder moves in");
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(root.as_path());
    let add: AddMoment = AddMoment::ordinary(moment.0, moment.1, admin.as_path());
    assert!(
        !unchanged_since(
            worktree.as_path(),
            moved.join("draft.secret").as_path(),
            add
        ),
        "a file born before the registration folder keeps the worktree"
    );
}

/// What:
///  The same older folder moved in before the record stays unchanged where the file system reports no birth time.
/// Why:
///  Without birth times today's rule stays:
///  the path's own and its folders' change times all lie before the record,
///  so the file answers unchanged.
#[test]
fn a_file_of_an_older_folder_moved_in_before_the_record_stays_unchanged_without_birth_times() {
    let root: PathBuf = fixture("unchanged-ordinary-older-folder-hidden-birth");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree folder");
    let incoming: PathBuf = root.join("incoming");
    write(
        incoming.join("draft.secret").as_path(),
        "older moved file\n",
    );
    std::thread::sleep(PAST_THE_NEXT_SECOND);
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    let moved: PathBuf = worktree.join("local/nested");
    std::fs::rename(incoming.as_path(), moved.as_path()).expect("the older folder moves in");
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(root.as_path());
    let unchanged: bool = with_birth_times(BirthTimes::Hidden, || {
        return unchanged_since(
            worktree.as_path(),
            moved.join("draft.secret").as_path(),
            AddMoment::ordinary(moment.0, moment.1, admin.as_path()),
        );
    });
    assert!(unchanged, "without birth times the folder rule stays");
}

/// What:
///  A file copied into a worktree with the clone request after the registration folder is unchanged,
///  even when its folder gains a name after the record.
/// Why:
///  A reflink or the byte fallback creates a new inode after the registration folder,
///  keeps the source's older modification time,
///  and so satisfies the ordinary add's proof.
#[test]
fn a_file_copied_with_the_clone_request_after_the_registration_folder_is_unchanged() {
    let scene: CopyScene = copy_scene("unchanged-ordinary-clone-request");
    let copied: PathBuf = scene.worktree.join("local/draft.secret");
    copy_file_exclusive_with(scene.source.as_path(), copied.as_path(), try_clone)
        .expect("the clone request or byte copy fills the file");
    let add: AddMoment = add_moment_after_record(&scene);
    std::thread::sleep(Duration::from_millis(20));
    write(
        scene.worktree.join("local/sibling.txt").as_path(),
        "a later sibling\n",
    );
    assert!(
        unchanged_since(scene.worktree.as_path(), copied.as_path(), add),
        "the copied file was born after the registration folder and changed before the record"
    );
}

/// What:
///  A file copied by the plain byte path after the registration folder is unchanged,
///  even when its folder gains a name after the record.
/// Why:
///  The byte copy creates a new inode after the registration folder and keeps the source's older time.
#[test]
fn a_file_copied_on_the_plain_byte_path_after_the_registration_folder_is_unchanged() {
    let scene: CopyScene = copy_scene("unchanged-ordinary-byte-copy");
    let copied: PathBuf = scene.worktree.join("local/draft.secret");
    copy_file_exclusive_with(scene.source.as_path(), copied.as_path(), no_clone)
        .expect("the byte copy fills the file");
    let add: AddMoment = add_moment_after_record(&scene);
    std::thread::sleep(Duration::from_millis(20));
    write(
        scene.worktree.join("local/sibling.txt").as_path(),
        "a later sibling\n",
    );
    assert!(
        unchanged_since(scene.worktree.as_path(), copied.as_path(), add),
        "the byte-copied file was born after the registration folder and changed before the record"
    );
}

/// What:
///  A file hard-linked from a stage made after the registration folder is unchanged,
///  even when its folder gains a name after the record.
/// Why:
///  The link shares the staged inode,
///  born after the registration folder,
///  and carries the source's older modification time into the worktree.
#[test]
fn a_file_hard_linked_from_a_stage_after_the_registration_folder_is_unchanged() {
    let scene: CopyScene = copy_scene("unchanged-ordinary-hard-link");
    let stage: PathBuf = scene.root.join("staged.secret");
    copy_file_exclusive_with(scene.source.as_path(), stage.as_path(), no_clone)
        .expect("the stage copy fills the file");
    let copied: PathBuf = scene.worktree.join("local/draft.secret");
    std::fs::hard_link(stage.as_path(), copied.as_path())
        .expect("the staged file is linked into place");
    let add: AddMoment = add_moment_after_record(&scene);
    std::thread::sleep(Duration::from_millis(20));
    write(
        scene.worktree.join("local/sibling.txt").as_path(),
        "a later sibling\n",
    );
    assert!(
        unchanged_since(scene.worktree.as_path(), copied.as_path(), add),
        "the linked file shares an inode born after the registration folder"
    );
}

/// What:
///  A build folder filled after the registration folder and moved into the worktree whole leaves its file unchanged.
/// Why:
///  The service's prewarm copies the source build file into a staging folder,
///  giving it a new inode after the registration folder and the source's older time,
///  and the rename moves the whole folder into place before the add's record.
#[test]
fn a_build_folder_moved_in_whole_after_the_registration_folder_is_unchanged() {
    let scene: CopyScene = copy_scene("unchanged-ordinary-prewarm-folder");
    let staging: PathBuf = scene.root.join("target-staging");
    let staged_file: PathBuf = staging.join("debug/artifact.rlib");
    std::fs::create_dir_all(staged_file.parent().expect("a parent folder"))
        .expect("the staging folder");
    copy_file_exclusive_with(scene.source.as_path(), staged_file.as_path(), no_clone)
        .expect("the build file is copied into the staging folder");
    let target: PathBuf = scene.worktree.join("target");
    std::fs::rename(staging.as_path(), target.as_path())
        .expect("the folder moves into place whole");
    let add: AddMoment = add_moment_after_record(&scene);
    assert!(
        unchanged_since(
            scene.worktree.as_path(),
            target.join("debug/artifact.rlib").as_path(),
            add
        ),
        "the moved folder's file was born after the registration folder and changed before the record"
    );
}

/// What:
///  A btrfs snapshot add's file born before the registration folder is unchanged.
/// Why:
///  A snapshot swaps its source's tree into the worktree whole,
///  so its files keep the source's birth times before the registration folder;
///  the snapshot route's moment judges them by their change times against its record instead.
#[test]
fn a_btrfs_snapshot_file_born_before_the_registration_folder_is_unchanged() {
    let root: PathBuf = fixture("unchanged-btrfs-snapshot-file");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    let snapshot_file: PathBuf = worktree.join("local/draft.secret");
    write(snapshot_file.as_path(), "the text the snapshot carried\n");
    std::thread::sleep(PAST_THE_NEXT_SECOND);
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(root.as_path());
    let add: AddMoment = AddMoment::btrfs_snapshot(moment.0, moment.1);
    assert!(
        unchanged_since(worktree.as_path(), snapshot_file.as_path(), add),
        "a btrfs snapshot's old-born file is judged by its folders against the snapshot route's record"
    );
}

/// How long before now a control places the add's start,
/// after the source file's modification time and before the registration folder's birth.
const START_AGE: Duration = Duration::from_secs(30);

/// A moment as seconds and nanoseconds since the epoch.
fn time_parts(moment: SystemTime) -> (i64, u32) {
    let since: Duration = moment.duration_since(UNIX_EPOCH).expect("after the epoch");
    return (
        i64::try_from(since.as_secs()).expect("the seconds fit"),
        since.subsec_nanos(),
    );
}

/// The moment an ordinary add with a start wrote its record in `scene`.
fn add_moment_with_start(scene: &CopyScene) -> AddMoment {
    // The record is written past the clock tick the copy's own change time may share,
    // so the copy stays strictly before the moment.
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(scene.root.as_path());
    let started: SystemTime = SystemTime::now() - START_AGE;
    return AddMoment::ordinary(moment.0, moment.1, scene.admin.as_path())
        .with_started(Some(time_parts(started)));
}

/// What:
///  Files copied by the clone request and by the byte path are unchanged with the add's start.
/// Why:
///  Both keep the source's older modification time,
///  so both stand before the start the record carries.
#[test]
fn copied_files_with_an_add_start_are_unchanged_on_the_clone_and_byte_paths() {
    for (label, clone) in [
        (
            "unchanged-start-clone",
            try_clone as fn(&std::fs::File, &std::fs::File) -> bool,
        ),
        (
            "unchanged-start-byte",
            no_clone as fn(&std::fs::File, &std::fs::File) -> bool,
        ),
    ] {
        let scene: CopyScene = copy_scene(label);
        let copied: PathBuf = scene.worktree.join("local/draft.secret");
        copy_file_exclusive_with(scene.source.as_path(), copied.as_path(), clone)
            .expect("the clone request or byte copy fills the file");
        let add: AddMoment = add_moment_with_start(&scene);
        std::thread::sleep(Duration::from_millis(20));
        write(
            scene.worktree.join("local/sibling.txt").as_path(),
            "a later sibling\n",
        );
        assert!(
            unchanged_since(scene.worktree.as_path(), copied.as_path(), add),
            "{label}: the copied file's source time stands before the add's start"
        );
    }
}

/// What:
///  A note written during the copy keeps the worktree with the add's start,
///  even when no folder above it changed after the record.
/// Why:
///  Its modification time is not older than the add's start,
///  unlike a copied source file's older time.
#[test]
fn a_note_written_during_the_copy_with_an_add_start_keeps_the_worktree() {
    let root: PathBuf = fixture("unchanged-note-during-copy-start");
    let started: SystemTime = SystemTime::now();
    std::thread::sleep(Duration::from_millis(20));
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration folder");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.join("local").as_path()).expect("the local folder");
    let note: PathBuf = worktree.join("local/note.secret");
    write(note.as_path(), "written during the copy\n");
    std::thread::sleep(Duration::from_millis(20));
    let moment: (i64, u32) = record_written_now(root.as_path());
    let add: AddMoment = AddMoment::ordinary(moment.0, moment.1, admin.as_path())
        .with_started(Some(time_parts(started)));
    assert!(
        !unchanged_since(worktree.as_path(), note.as_path(), add),
        "a note written after the add began keeps the worktree"
    );
}

/// One path below the scene's worktree.
fn worktree_join(
    scene: &Scene,
    relative: &str,
) -> PathBuf {
    return scene.worktree.join(relative);
}
