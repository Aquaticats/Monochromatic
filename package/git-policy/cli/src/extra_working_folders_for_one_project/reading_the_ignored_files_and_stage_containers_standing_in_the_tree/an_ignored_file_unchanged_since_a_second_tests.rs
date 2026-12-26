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

use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_files::{
    AloneHere,
    TheAddsSnapshot,
    ignored_entries_alone_here,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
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
    let written: i64 = std::fs::symlink_metadata(worktree.join(DRAFT))
        .expect("the draft")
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
fn an_unchanged_file_the_compared_checkout_lacks_is_named() {
    let scene: Scene = scene("unchanged-last-copy", keep_the_folder_listed);
    std::fs::remove_file(scene.main.join(DRAFT)).expect("main drops its file");
    let found: AloneHere = alone(&scene);
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn an_unchanged_file_is_named_where_the_compared_checkout_has_another_kind() {
    let scene: Scene = scene("unchanged-other-kind", keep_the_folder_listed);
    let there: PathBuf = scene.main.join(DRAFT);
    std::fs::remove_file(there.as_path()).expect("main drops its file");
    std::os::unix::fs::symlink("elsewhere", there.as_path()).expect("a link in its place");
    let found: AloneHere = alone(&scene);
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

#[test]
fn a_file_of_a_folder_put_in_place_of_its_folder_is_named() {
    named_after("unchanged-folder-swapped", |worktree: &Path| {
        std::fs::rename(worktree.join("local"), worktree.join("aside")).expect("the folder moves");
        std::fs::rename(worktree.join("other"), worktree.join("local"))
            .expect("another folder takes its name");
    });
}

#[test]
fn a_file_in_a_folder_that_gained_a_later_name_is_named() {
    let scene: Scene = scene("unchanged-sibling-added", keep_the_folder_listed);
    write(
        worktree_join(&scene, "local/sibling.txt").as_path(),
        "a later sibling\n",
    );
    let found: AloneHere = alone(&scene);
    assert_eq!(found.shown, vec![String::from(DRAFT)], "{found:?}");
}

#[test]
fn a_file_of_an_older_folder_moved_into_place_and_touched_is_named() {
    let scene: Scene = scene(
        "unchanged-folder-moved-in-and-touched",
        |worktree: &Path| {
            keep_the_folder_listed(worktree);
            write(
                worktree.join("incoming/draft.secret").as_path(),
                "older moved file\n",
            );
            write(worktree.join("incoming/note.txt").as_path(), "a note\n");
        },
    );
    write(
        scene.main.join("local/nested/draft.secret").as_path(),
        "the compared checkout's file\n",
    );
    std::fs::rename(
        scene.worktree.join("incoming"),
        scene.worktree.join("local/nested"),
    )
    .expect("the older folder takes the ignored path");
    let swap: PathBuf = scene.worktree.join("local/nested/swap");
    write(swap.as_path(), "temporary\n");
    std::fs::remove_file(swap.as_path()).expect("the temporary name goes");
    let found: AloneHere = alone(&scene);
    assert_eq!(
        found.shown,
        vec![String::from("local/nested/draft.secret")],
        "{found:?}"
    );
}

/// One path below the scene's worktree.
fn worktree_join(
    scene: &Scene,
    relative: &str,
) -> PathBuf {
    return scene.worktree.join(relative);
}
