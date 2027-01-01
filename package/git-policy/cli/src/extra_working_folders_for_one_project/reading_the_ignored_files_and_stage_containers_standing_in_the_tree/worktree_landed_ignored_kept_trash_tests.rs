//! What:
//!  Controls for the files an add set aside into a kept trash because somebody wrote them during the fill.
//! Why:
//!  The trash folder is ignored,
//!  so Git's list of ignored entries names the whole `.claude/` directory
//!  and the landed sweep would call the worktree clean and delete the only copy of those files.
//!  A manifest entry the manifest counts as inherited is old trash the add took from its source,
//!  while the entries its written list names are a writer's files,
//!  and a manifest from before that record holds nobody's file,
//!  so only the writer's entries keep the worktree and are named.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plantTrash(worktree, ['d0', 'd1', 'd2'], 'w2');
//! const alone = ignoredEntriesAloneHere(git, worktree, admin, main, noSnapshot);
//! expect(alone.shown).toEqual([`.claude/cli-git-trash/${name}/d2`]);
//! ```

use super::{
    AloneHere,
    TheAddsSnapshot,
    ignored_entries_alone_here,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// A worktree that is no ZFS clone:
/// there is no snapshot to date its files against.
struct NoSnapshot;

impl TheAddsSnapshot for NoSnapshot {
    fn second(&self) -> Option<i64> {
        return None;
    }
}

/// A repository whose worktree ignores `.claude/` and holds one linked worktree.
struct Ignored {
    /// The checkout the merge runs in.
    main: PathBuf,
    /// The linked worktree holding the trash.
    worktree: PathBuf,
    /// Its administrative directory.
    admin: PathBuf,
}

/// Make the repository and worktree every control here asks about.
fn a_repository_with_a_kept_trash_worktree(name: &str) -> Ignored {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::write(main.join(".gitignore").as_path(), b".claude/\n").expect("the ignore rules");
    git(main.as_path(), &["add", "--", ".gitignore"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=ignored trash"],
    );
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
    let admin: PathBuf = std::fs::read_dir(main.join(".git/worktrees").as_path())
        .expect("the worktrees folder")
        .flatten()
        .map(|entry| return entry.path())
        .next()
        .expect("one registered worktree");
    return Ignored {
        main,
        worktree,
        admin,
    };
}

/// The identity of one planted trash entry,
/// read through an open descriptor as the manifest's reader compares it.
fn identity_of_path(path: &Path) -> ObjectId {
    let held: std::fs::File =
        std::fs::File::open(path).expect("the planted entry opens for its identity");
    return identity_of(&held).expect("the planted entry can be identified");
}

/// Plant a kept trash whose entries are all writer-or-old entries,
/// and answer its folder and the entry files' paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plant = (worktree: string, suffix: string) => { mkdirTrash(worktree, ['d0', 'd1', 'd2']); writeManifest(worktree, suffix); };
/// ```
fn plant_kept_trash(
    worktree: &Path,
    name: &str,
    suffix: &str,
) -> PathBuf {
    let trash: PathBuf = worktree.join(TRASH_PARENT).join(name);
    let mut entries: Vec<ObjectId> = Vec::new();
    for index in 0..3 {
        let entry: PathBuf = trash.join(entry_name(index));
        if index == 2 {
            std::fs::write(entry.as_path(), b"a writer's line\n").expect("a writer's file");
        } else {
            std::fs::create_dir_all(entry.join("payload").as_path()).expect("a set-aside folder");
            std::fs::write(entry.join("payload/taken"), b"set aside\n").expect("a set-aside file");
        }
        entries.push(identity_of_path(entry.as_path()));
    }
    let manifest_text: String = format!(
        "k{};{};{};{}{}",
        identity_of_path(trash.as_path()).encode(),
        entries[0].encode(),
        entries[1].encode(),
        entries[2].encode(),
        suffix
    );
    std::fs::write(
        trash.join(MANIFEST_FILE_NAME).as_path(),
        manifest_text.as_bytes(),
    )
    .expect("the trash's manifest");
    return trash;
}

/// What:
///  A writer's file in a kept trash is named by the ignored-file look,
///  the entries the manifest counts as leave-outs are not,
///  and after the person took the writer's file away the look answers empty.
/// Why:
///  The sweep keeps the worktree on the ignored-file look alone,
///  so this is the proof that would have saved the only copy and that lets the worktree go once it is gone.
#[test]
fn a_writer_file_in_a_kept_trash_is_named_and_its_leave_outs_are_not() {
    // What: the fixture repository with `.claude/` ignored and one linked worktree.
    // Why: the trash folder is ignored, which is what hides it from Git's list of ignored files.
    let ignored: Ignored = a_repository_with_a_kept_trash_worktree("ignored-kept-trash-writer");
    let root: PathBuf = ignored
        .main
        .parent()
        .expect("the fixture root")
        .to_path_buf();
    let name: String = "ab".repeat(20);
    let trash: PathBuf = plant_kept_trash(ignored.worktree.as_path(), name.as_str(), ";w2");
    let alone: AloneHere = ignored_entries_alone_here(
        &git_context(),
        ignored.worktree.as_path(),
        ignored.admin.as_path(),
        Some(ignored.main.as_path()),
        &NoSnapshot,
    )
    .expect("the ignored files can be asked of Git");
    assert_eq!(
        alone.count, 1,
        "only the writer's entry is alone here: {alone:?}"
    );
    assert!(
        alone.shown[0].ends_with(format!("{TRASH_PARENT}/{name}/{}", entry_name(2)).as_str()),
        "the shown name names the writer's file: {alone:?}"
    );
    assert!(
        !alone.list().contains(&entry_name(0)) && !alone.list().contains(&entry_name(1)),
        "the leave-out entries are not named: {alone:?}"
    );
    let writer_file: PathBuf = trash.join(entry_name(2));
    std::fs::remove_file(writer_file.as_path()).expect("the person took the file away");
    let after: AloneHere = ignored_entries_alone_here(
        &git_context(),
        ignored.worktree.as_path(),
        ignored.admin.as_path(),
        Some(ignored.main.as_path()),
        &NoSnapshot,
    )
    .expect("the ignored files can be asked of Git again");
    assert!(
        after.is_empty(),
        "the remaining leave-outs do not keep the worktree: {after:?}"
    );
    remove(root.as_path());
}

/// Plant a kept trash of three entries where the indices in `written` hold a writer's file
/// and the others are leave-out folders,
/// and answer the trash's folder.
/// Why:
///  The record names written entries by their index,
///  so a leave-out between two writers must not shift which entries are named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trash = plantTrashWithWrittenEntries(worktree, name, [0, 2]); // w0,2
/// ```
fn plant_trash_with_written_entries(
    worktree: &Path,
    name: &str,
    written: &[usize],
) -> PathBuf {
    let trash: PathBuf = worktree.join(TRASH_PARENT).join(name);
    std::fs::create_dir_all(trash.as_path()).expect("the trash folder");
    let mut entries: Vec<ObjectId> = Vec::new();
    for index in 0..3 {
        let entry: PathBuf = trash.join(entry_name(index));
        if written.contains(&index) {
            std::fs::write(entry.as_path(), b"a writer's line\n").expect("a writer's file");
        } else {
            std::fs::create_dir_all(entry.join("payload").as_path()).expect("a set-aside folder");
            std::fs::write(entry.join("payload/taken"), b"set aside\n").expect("a set-aside file");
        }
        entries.push(identity_of_path(entry.as_path()));
    }
    let listed: String = written
        .iter()
        .map(usize::to_string)
        .collect::<Vec<String>>()
        .join(",");
    let manifest_text: String = format!(
        "k{};{};{};{};w{}",
        identity_of_path(trash.as_path()).encode(),
        entries[0].encode(),
        entries[1].encode(),
        entries[2].encode(),
        listed
    );
    std::fs::write(
        trash.join(MANIFEST_FILE_NAME).as_path(),
        manifest_text.as_bytes(),
    )
    .expect("the trash's manifest");
    return trash;
}

/// What:
///  A manifest from before the written record holds nobody's file and names no entry.
/// Why:
///  0.6.1-alpha.150 never set a writer's file aside,
///  so every entry of its manifest is the add's own leave-out or old trash;
///  naming all of them kept every pre-update worktree forever.
#[test]
fn an_old_manifest_without_the_written_record_holds_nobody_s_file() {
    let ignored: Ignored =
        a_repository_with_a_kept_trash_worktree("ignored-kept-trash-old-manifest");
    let root: PathBuf = ignored
        .main
        .parent()
        .expect("the fixture root")
        .to_path_buf();
    let name: String = "cd".repeat(20);
    let trash: PathBuf = ignored.worktree.join(TRASH_PARENT).join(name.as_str());
    let inherited: PathBuf = trash.join(entry_name(0));
    let first_leave_out: PathBuf = trash.join(entry_name(1));
    let second_leave_out: PathBuf = trash.join(entry_name(2));
    std::fs::create_dir_all(inherited.join("payload").as_path()).expect("the inherited entry");
    std::fs::write(inherited.join("payload/taken"), b"old trash\n").expect("the inherited file");
    std::fs::create_dir_all(first_leave_out.join("payload").as_path())
        .expect("the first leave-out");
    std::fs::write(first_leave_out.join("payload/taken"), b"cache\n").expect("the cache file");
    std::fs::create_dir_all(second_leave_out.join("payload").as_path())
        .expect("the second leave-out");
    std::fs::write(second_leave_out.join("payload/taken"), b"cache\n").expect("the cache file");
    let manifest_text: String = format!(
        "k{};{};{};{};i1",
        identity_of_path(trash.as_path()).encode(),
        identity_of_path(inherited.as_path()).encode(),
        identity_of_path(first_leave_out.as_path()).encode(),
        identity_of_path(second_leave_out.as_path()).encode(),
    );
    std::fs::write(
        trash.join(MANIFEST_FILE_NAME).as_path(),
        manifest_text.as_bytes(),
    )
    .expect("the old manifest");
    let alone: AloneHere = ignored_entries_alone_here(
        &git_context(),
        ignored.worktree.as_path(),
        ignored.admin.as_path(),
        Some(ignored.main.as_path()),
        &NoSnapshot,
    )
    .expect("the ignored files can be asked of Git");
    assert!(alone.is_empty(), "an old manifest keeps nothing: {alone:?}");
    remove(root.as_path());
}

/// What:
///  Written,
///  left out,
///  written names exactly the two written entries.
/// Why:
///  A repeated add keeps its trash and counts leave-outs behind the writer's file,
///  so a count of the last entries would name the leave-out and miss the first writer.
#[test]
fn written_left_out_written_names_exactly_the_two_written_ones() {
    let ignored: Ignored =
        a_repository_with_a_kept_trash_worktree("ignored-kept-trash-written-index-out");
    let root: PathBuf = ignored
        .main
        .parent()
        .expect("the fixture root")
        .to_path_buf();
    let name: String = "ef".repeat(20);
    plant_trash_with_written_entries(ignored.worktree.as_path(), name.as_str(), &[0, 2]);
    let alone: AloneHere = ignored_entries_alone_here(
        &git_context(),
        ignored.worktree.as_path(),
        ignored.admin.as_path(),
        Some(ignored.main.as_path()),
        &NoSnapshot,
    )
    .expect("the ignored files can be asked of Git");
    assert_eq!(
        alone.count, 2,
        "exactly two written entries stand: {alone:?}"
    );
    assert!(
        alone.shown[0].ends_with(format!("{TRASH_PARENT}/{name}/{}", entry_name(0)).as_str())
            && alone.shown[1]
                .ends_with(format!("{TRASH_PARENT}/{name}/{}", entry_name(2)).as_str()),
        "the two written entries are named: {alone:?}"
    );
    assert!(
        !alone.list().contains(&entry_name(1)),
        "the leave-out entry is not named: {alone:?}"
    );
    remove(root.as_path());
}

/// What:
///  A trash folder whose manifest cannot be read names no entry and keeps nothing.
/// Why:
///  The sweep treated an unreadable trash as an ignored directory before the written record existed,
///  and a damaged or missing manifest still proves nothing;
///  the unaccounted-trash notice names the folder to the person,
///  not its look here.
#[test]
fn a_trash_folder_with_an_unreadable_manifest_keeps_nothing() {
    let ignored: Ignored =
        a_repository_with_a_kept_trash_worktree("ignored-kept-trash-unreadable-manifest");
    let root: PathBuf = ignored
        .main
        .parent()
        .expect("the fixture root")
        .to_path_buf();
    let name: String = "ac".repeat(20);
    let trash: PathBuf = plant_kept_trash(ignored.worktree.as_path(), name.as_str(), ";w2");
    std::fs::write(
        trash.join(MANIFEST_FILE_NAME).as_path(),
        b"a manifest this reader cannot decode\n",
    )
    .expect("the damaged manifest");
    let alone: AloneHere = ignored_entries_alone_here(
        &git_context(),
        ignored.worktree.as_path(),
        ignored.admin.as_path(),
        Some(ignored.main.as_path()),
        &NoSnapshot,
    )
    .expect("the ignored files can be asked of Git");
    assert!(
        alone.is_empty(),
        "an unreadable manifest keeps nothing: {alone:?}"
    );
    remove(root.as_path());
}
