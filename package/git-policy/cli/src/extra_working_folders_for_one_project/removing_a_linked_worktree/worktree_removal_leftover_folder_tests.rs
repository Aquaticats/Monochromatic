//! Controls of the leftover folder a failed removal left:
//!  the service removes a folder whose files are ignored by main's rules or equal to main,
//!  keeps one holding a file of its own with every file untouched,
//!  and keeps the folder for every guard the owner named.

use super::*;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::leftover_work_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_notices::leftover_removed_notices;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository_without_automatic_maintenance;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::an_empty_process_table;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// What:
///  A repository on main whose tree holds ignore rules,
///  tracked files and a symlink,
///  with a separate folder beside it standing as the leftover of a failed removal.
/// Why:
///  The comparison reads main's bytes and ignore rules from the repository and judges the leftover folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Leftover = { root: string; repo: string; common: string; folder: string; proc: string };
/// ```
struct Leftover {
    /// The fixture root.
    root: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The folder left behind by a failed removal.
    folder: PathBuf,
    /// An empty process table.
    proc: PathBuf,
}

/// What:
///  A fixture repository with a `main` holding files and ignore rules,
///  and a leftover folder beside it.
/// Why:
///  Each control builds its own folder so no two tests share one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLeftover(name: string): Leftover
/// ```
fn a_leftover(name: &str) -> Leftover {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository_without_automatic_maintenance(root.as_path(), "repo");
    std::fs::write(
        repo.join(".gitignore"),
        b"build/\n*.log\n**/.gitignore\n!/.gitignore\n",
    )
    .expect("main's ignore rules");
    std::fs::create_dir_all(repo.join("sub")).expect("a directory in main");
    std::fs::write(repo.join("tracked.txt"), b"main bytes\n").expect("a tracked file");
    std::fs::write(repo.join("tracked.log"), b"logged main bytes\n")
        .expect("a tracked file its own ignore rule covers");
    std::fs::write(repo.join("sub/deep.txt"), b"deep bytes\n")
        .expect("a tracked file below a directory");
    std::os::unix::fs::symlink("tracked.txt", repo.join("link")).expect("a symlink in main");
    git(
        repo.as_path(),
        &["add", ".gitignore", "tracked.txt", "sub/deep.txt", "link"],
    );
    git(repo.as_path(), &["add", "--force", "tracked.log"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=tree",
            "--",
            ".gitignore",
            "tracked.txt",
            "tracked.log",
            "sub/deep.txt",
            "link",
        ],
    );
    let folder: PathBuf = root.join("leftover");
    std::fs::create_dir_all(folder.join("build")).expect("an ignored build directory");
    std::fs::write(folder.join("build/output"), b"build bytes\n").expect("an ignored file");
    std::fs::write(folder.join("one.log"), b"a log\n").expect("an ignored log");
    std::fs::create_dir_all(folder.join("sub")).expect("the tracked directory");
    std::fs::write(folder.join("sub/deep.txt"), b"deep bytes\n").expect("a file equal to main");
    std::fs::write(folder.join("tracked.txt"), b"main bytes\n").expect("a file equal to main");
    std::fs::write(folder.join("tracked.log"), b"logged main bytes\n")
        .expect("a file equal to main that an ignore rule also covers");
    std::fs::write(
        folder.join(".gitignore"),
        b"build/\n*.log\n**/.gitignore\n!/.gitignore\n",
    )
    .expect("main's ignore rules in the leftover");
    std::os::unix::fs::symlink("tracked.txt", folder.join("link"))
        .expect("a symlink equal to main");
    let common: PathBuf = repo.join(".git");
    return Leftover {
        root: root.clone(),
        common,
        folder,
        proc: an_empty_process_table(root.as_path()),
    };
}

/// What:
///  The work item that names a leftover folder for the service.
/// Why:
///  A control hands the service the same record the wrapper command would queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theItemOf(left: Leftover): WorkItem
/// ```
fn the_item_of(left: &Leftover) -> WorkItem {
    return leftover_work_item(
        left.common.as_path(),
        left.folder.display().to_string().as_str(),
    )
    .expect("the leftover folder has an identity");
}

/// What:
///  Run the service's handler on one leftover folder with the fixture's Git.
/// Why:
///  The handler is the one path every service round takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = deleteSubvolumeOfWith(gitContext(), theItemOf(left), left.proc);
/// ```
fn delete_the_leftover(left: &Leftover) -> Verdict {
    let item: WorkItem = the_item_of(left);
    return delete_subvolume_of_with(Some(&git_context()), &item, left.proc.as_path());
}

/// What:
///  Every path below `folder` with its file bytes or link target.
/// Why:
///  A control compares the whole tree before and after a kept answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyEntry(folder: string): [string, Buffer][]
/// ```
fn every_entry(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for found in std::fs::read_dir(directory.as_path()).expect("a fixture directory") {
            let entry: std::fs::DirEntry = found.expect("a fixture entry");
            let path: PathBuf = entry.path();
            let metadata: std::fs::Metadata =
                std::fs::symlink_metadata(path.as_path()).expect("fixture metadata");
            if metadata.is_dir() {
                stack.push(path);
                continue;
            }
            let relative: String = path
                .strip_prefix(folder)
                .expect("a path below the folder")
                .display()
                .to_string();
            let bytes: Vec<u8> = if metadata.file_type().is_symlink() {
                std::fs::read_link(path.as_path())
                    .expect("a link target")
                    .as_os_str()
                    .as_bytes()
                    .to_vec()
            } else {
                std::fs::read(path.as_path()).expect("a file's bytes")
            };
            entries.push((relative, bytes));
        }
    }
    entries.sort();
    return entries;
}

/// What:
///  A removable leftover folder is removed by the service,
///  and a notice for the next command says it was removed.
/// Why:
///  This is the owner's removable kind:
///  every file is ignored by main's rules or equal to main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(deleteTheLeftover(left)).toEqual({ kind: 'done' });
/// expect(existsSync(left.folder)).toBe(false);
/// ```
#[test]
fn a_removable_leftover_folder_is_removed_and_says_so() {
    let left: Leftover = a_leftover("leftover-removable-kind");
    let verdict: Verdict = delete_the_leftover(&left);
    assert_eq!(
        verdict,
        Verdict::Done,
        "the service removes a leftover folder with no file of its own: {verdict:?}"
    );
    assert!(
        !left.folder.exists(),
        "the leftover folder is gone after its removal"
    );
    let notices: Vec<String> = shown_notices(leftover_removed_notices(left.common.as_path()));
    assert_eq!(notices.len(), 1, "one removal is one notice: {notices:?}");
    assert!(
        notices[0].contains(left.folder.display().to_string().as_str()),
        "the notice names the folder removed: {notices:?}"
    );
    let again: Vec<String> = shown_notices(leftover_removed_notices(left.common.as_path()));
    assert!(again.is_empty(), "the notice is shown once: {again:?}");
    let _ = left.root;
}

/// What:
///  A folder holding a file neither ignored by main's rules nor equal to main is kept with every file untouched.
/// Why:
///  This is the owner's kept kind,
///  and no byte or name of it may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(left.folder, 'own.txt'), 'mine\n'); const verdict = deleteTheLeftover(left); expect(verdict.kind).toBe('skipped'); expect(everyEntry(left.folder)).toEqual(before);
/// ```
#[test]
fn a_kept_leftover_folder_keeps_every_file_untouched() {
    let left: Leftover = a_leftover("leftover-kept-kind");
    std::fs::write(left.folder.join("own.txt"), b"mine\n").expect("a file of the person's own");
    let before: Vec<(String, Vec<u8>)> = every_entry(left.folder.as_path());
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a file neither ignored nor equal to main keeps the folder: {verdict:?}"
    );
    assert!(left.folder.is_dir(), "the kept folder still stands");
    assert_eq!(
        every_entry(left.folder.as_path()),
        before,
        "every file the kept folder held is untouched after the comparison"
    );
}

/// What:
///  An extra ignore file inside the leftover folder that main's rules ignore does not hide a file from main's rules.
/// Why:
///  Ignore rules are main's alone,
///  and an ignore file inside the leftover folder must never judge its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(left.folder, 'sub/.gitignore'), 'secret.txt\n'); writeFileSync(join(left.folder, 'sub/secret.txt'), 'mine\n'); expect(deleteTheLeftover(left).kind).toBe('skipped');
/// ```
#[test]
fn ignore_files_inside_the_leftover_folder_are_never_the_rules() {
    let left: Leftover = a_leftover("leftover-own-ignore-rules");
    std::fs::write(left.folder.join("sub/.gitignore"), b"secret.txt\n")
        .expect("an ignore file inside the leftover folder");
    std::fs::write(left.folder.join("sub/secret.txt"), b"mine\n")
        .expect("a file main ignores only by its own rule");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "main's rules do not ignore sub/secret.txt, so the folder stays: {verdict:?}"
    );
    assert!(
        left.folder.join("sub/secret.txt").is_file(),
        "the file was not removed by an ignore rule from inside the leftover folder"
    );
}

/// What:
///  A symlink whose target differs from main's is a file neither ignored nor equal to main.
/// Why:
///  A symlink is compared by its target and never followed,
///  so a changed target keeps the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(join(left.folder, 'link')); symlinkSync('build/output', join(left.folder, 'link')); expect(deleteTheLeftover(left).kind).toBe('skipped');
/// ```
#[test]
fn a_symlink_is_compared_by_target_and_never_followed() {
    let left: Leftover = a_leftover("leftover-symlink-target");
    std::fs::remove_file(left.folder.join("link")).expect("the old link");
    std::os::unix::fs::symlink("build/output", left.folder.join("link"))
        .expect("a link to an ignored file");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a link whose target differs from main's keeps the folder: {verdict:?}"
    );
    assert!(
        std::fs::symlink_metadata(left.folder.join("link")).is_ok(),
        "the link stands untouched"
    );
}

/// What:
///  A nested repository inside the leftover folder keeps the whole folder.
/// Why:
///  No removal may take a repository inside the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(left.folder, 'build/nested/.git'), { recursive: true }); expect(deleteTheLeftover(left).kind).toBe('skipped');
/// ```
#[test]
fn a_nested_repository_keeps_the_whole_folder() {
    let left: Leftover = a_leftover("leftover-nested-repository");
    std::fs::create_dir_all(left.folder.join("build/nested/.git"))
        .expect("a nested repository pointer");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a nested repository keeps the whole folder: {verdict:?}"
    );
    assert!(
        left.folder.join("build/output").is_file(),
        "every file of the folder stays when the folder is kept"
    );
}

/// What:
///  A directory the look cannot read keeps the whole folder,
///  because a volume may stand behind it.
/// Why:
///  A boundary look that could not cover the whole tree must never be read as finding no boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(left.folder, 'build/unreadable')); chmodSync(..., 0); expect(deleteTheLeftover(left).kind).toBe('skipped'); chmodSync(..., 0o755);
/// ```
#[test]
fn a_tree_the_volume_look_cannot_read_keeps_the_whole_folder() {
    use std::os::unix::fs::PermissionsExt;
    let left: Leftover = a_leftover("leftover-unreadable-look");
    let unreadable: PathBuf = left.folder.join("build/unreadable");
    std::fs::create_dir_all(unreadable.as_path()).expect("a directory the look cannot read");
    std::fs::set_permissions(unreadable.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("no permission to read it");
    let verdict: Verdict = delete_the_leftover(&left);
    let _restore: Result<(), std::io::Error> =
        std::fs::set_permissions(unreadable.as_path(), std::fs::Permissions::from_mode(0o755));
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a tree the volume look cannot read keeps the folder: {verdict:?}"
    );
    assert!(
        left.folder.join("build/output").is_file(),
        "its files stand"
    );
}

/// What:
///  A process still working inside the leftover folder keeps it.
/// Why:
///  Removing a folder a program is working in pulls its files from under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(left.proc, '4242')); symlinkSync(left.folder, join(left.proc, '4242/cwd')); expect(deleteTheLeftover(left).kind).toBe('skipped');
/// ```
#[test]
fn a_process_working_inside_keeps_the_folder() {
    let left: Leftover = a_leftover("leftover-process-inside");
    let process: PathBuf = left.proc.join("4242");
    std::fs::create_dir_all(process.as_path()).expect("a stand-in process");
    std::os::unix::fs::symlink(left.folder.as_path(), process.join("cwd"))
        .expect("its working folder");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a process working in the folder keeps it: {verdict:?}"
    );
    assert!(
        left.folder.is_dir(),
        "the folder stands while a process works in it"
    );
}

/// What:
///  A file that changes between the first comparison and the removal keeps the folder with its new bytes.
/// Why:
///  The second comparison sees the change and does not remove what changed after the look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hooks.set('leftover-folder-checked', () => writeFileSync(join(left.folder, 'own.txt'), 'late\n')); expect(deleteTheLeftover(left).kind).toBe('skipped'); expect(readFileSync(...)).toEqual('late\n'); hooks.clear();
/// ```
#[test]
fn a_file_that_changes_between_the_look_and_the_removal_is_not_lost() {
    let left: Leftover = a_leftover("leftover-changed-between-looks");
    let folder: PathBuf = left.folder.clone();
    hooks::set(
        LEFTOVER_FOLDER_CHECKED,
        Rc::new(move || {
            std::fs::write(folder.join("own.txt"), b"late\n").expect("a late file");
        }),
    );
    let verdict: Verdict = delete_the_leftover(&left);
    hooks::clear();
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a file written between the look and removal keeps the folder: {verdict:?}"
    );
    assert_eq!(
        std::fs::read(left.folder.join("own.txt")).expect("the late file"),
        b"late\n",
        "the file written between the look and removal is not lost"
    );
}

/// What:
///  A folder a person made at the same path after the record was written is not the recorded leftover.
/// Why:
///  A record proves only the folder whose identity it carries,
///  never another folder at the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = theItemOf(left); rmSync(left.folder, { recursive: true }); writeFileSync(left.folder, 'mine\n'); expect(deleteSubvolumeOfWith(..., item, ...).kind).toBe('skipped');
/// ```
#[test]
fn a_replaced_folder_is_not_the_recorded_leftover() {
    let left: Leftover = a_leftover("leftover-replaced-folder");
    let item: WorkItem = the_item_of(&left);
    std::fs::remove_dir_all(left.folder.as_path()).expect("the old folder goes");
    std::fs::create_dir_all(left.folder.as_path()).expect("a person's folder at the same path");
    std::fs::write(left.folder.join("tracked.txt"), b"main bytes\n")
        .expect("a file equal to main in the person's folder");
    let verdict: Verdict =
        delete_subvolume_of_with(Some(&git_context()), &item, left.proc.as_path());
    assert!(
        matches!(verdict, Verdict::Skipped(_) | Verdict::Done),
        "another folder at the path is never the recorded leftover: {verdict:?}"
    );
    assert_eq!(
        std::fs::read(left.folder.join("tracked.txt")).expect("the person's file"),
        b"main bytes\n",
        "the person's folder is untouched"
    );
}

/// What:
///  A folder the repository still registers is not a leftover even when its own pointer went missing.
/// Why:
///  A registration names the folder as a worktree of this repository,
///  whatever a failed removal left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(common, 'worktrees/again')); writeFileSync(join(common,'worktrees/again/gitdir'), `${folder}/.git\n`); expect(deleteTheLeftover(left).kind).toBe('skipped'); expect(existsSync(folder)).toBe(true);
/// ```
#[test]
fn a_registered_worktree_is_not_a_leftover() {
    let left: Leftover = a_leftover("leftover-registered-again");
    let admin: PathBuf = left.common.join("worktrees/again");
    std::fs::create_dir_all(admin.as_path()).expect("the registration");
    std::fs::write(
        admin.join("gitdir"),
        format!("{}/.git\n", left.folder.display()),
    )
    .expect("the registration's back-link");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a registered worktree is not a leftover: {verdict:?}"
    );
    assert!(
        left.folder.join("tracked.txt").is_file(),
        "the registered folder is untouched"
    );
}

/// What:
///  A folder a killed removal emptied halfway is still removed when the next service round compares it.
/// Why:
///  The remaining files are still ignored by main's rules or equal to main,
///  so removal finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(join(left.folder, 'one.log')); rmSync(join(left.folder, 'build/output')); expect(deleteTheLeftover(left)).toEqual({ kind: 'done' }); expect(existsSync(left.folder)).toBe(false);
/// ```
#[test]
fn a_half_removed_leftover_folder_is_finished() {
    let left: Leftover = a_leftover("leftover-half-removed");
    std::fs::remove_file(left.folder.join("one.log")).expect("one entry a kill already removed");
    std::fs::remove_file(left.folder.join("build/output"))
        .expect("another entry a kill already removed");
    let verdict: Verdict = delete_the_leftover(&left);
    assert_eq!(
        verdict,
        Verdict::Done,
        "a half-removed folder is finished when the remaining files still pass: {verdict:?}"
    );
    assert!(
        !left.folder.exists(),
        "the folder is gone after the later service round"
    );
}

/// What:
///  A folder the repository registers again is not a leftover.
/// Why:
///  A pointer proves the repository still serves a worktree there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(left.folder, '.git'), 'gitdir: elsewhere\n'); expect(deleteTheLeftover(left).kind).toBe('skipped');
/// ```
#[test]
fn a_folder_with_a_pointer_is_not_a_leftover() {
    let left: Leftover = a_leftover("leftover-pointer-returns");
    std::fs::write(left.folder.join(".git"), b"gitdir: /nowhere\n")
        .expect("a pointer in the folder");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a folder with a pointer is not a leftover: {verdict:?}"
    );
    assert!(left.folder.join("tracked.txt").is_file(), "its files stand");
}

/// What:
///  A file main holds and an ignore rule also covers is compared with main.
///  An edit to it keeps the folder,
///  and the unedited file does not.
/// Why:
///  Git's ignore rules say nothing about a tracked file;
///  passing it over as ignored would remove an edit unseen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unedited = aLeftover('tracked-ignored-unedited'); expect(deleteTheLeftover(unedited)).toEqual({ kind: 'done' });
/// const edited = aLeftover('tracked-ignored-edited'); writeFileSync(join(edited.folder,'tracked.log'), 'edited\n'); expect(deleteTheLeftover(edited).kind).toBe('skipped');
/// ```
#[test]
fn a_tracked_file_covered_by_an_ignore_rule_is_compared_with_main() {
    let unedited: Leftover = a_leftover("leftover-tracked-ignored-unedited");
    let unedited_verdict: Verdict = delete_the_leftover(&unedited);
    assert_eq!(
        unedited_verdict,
        Verdict::Done,
        "the unedited tracked file equals main, so the folder is removed: {unedited_verdict:?}"
    );
    let edited: Leftover = a_leftover("leftover-tracked-ignored-edited");
    std::fs::write(edited.folder.join("tracked.log"), b"edited bytes\n")
        .expect("an edit to a tracked file an ignore rule covers");
    let edited_verdict: Verdict = delete_the_leftover(&edited);
    assert!(
        matches!(edited_verdict, Verdict::Skipped(_)),
        "the edit to the tracked file keeps the folder: {edited_verdict:?}"
    );
    assert_eq!(
        std::fs::read(edited.folder.join("tracked.log")).expect("the edited tracked file"),
        b"edited bytes\n",
        "the edit is not lost"
    );
}

/// What:
///  A kept folder's proof records main's commit and the entry that kept it.
/// Why:
///  A later command asks that entry and that commit whether another look is owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(left.folder, 'own.txt'), 'mine\n'); deleteTheLeftover(left); const proof = readProofs(left.common)[0]; expect(proof.blocker.relative).toEqual('own.txt'); expect(proof.main).toBe(gitText(left.repo, ['rev-parse', 'refs/heads/main']));
/// ```
#[test]
fn a_kept_folder_records_main_and_the_entry_that_kept_it() {
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::read_proofs;
    let left: Leftover = a_leftover("leftover-proof-records-blocker");
    std::fs::write(left.folder.join("own.txt"), b"mine\n").expect("a file of the person's own");
    let verdict: Verdict = delete_the_leftover(&left);
    assert!(matches!(verdict, Verdict::Skipped(_)));
    let proofs = read_proofs(left.common.as_path());
    assert_eq!(proofs.len(), 1, "one folder has one proof: {proofs:?}");
    let main: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
        left.common.parent().expect("the main checkout"),
        &["rev-parse", "refs/heads/main"],
    );
    assert_eq!(
        proofs[0].main.as_deref(),
        Some(main.as_str()),
        "the proof records main's commit"
    );
    let blocker = proofs[0]
        .blocker
        .as_ref()
        .expect("the entry that kept the folder");
    assert_eq!(
        blocker.relative, b"own.txt",
        "the proof records the entry that kept it"
    );
}

/// What:
///  A folder replaced after the second look is not removed as the compared folder.
/// Why:
///  The removal takes the object the comparison read,
///  never a folder that took its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hooks.set('leftover-folder-compared', () => { rmSync(left.folder,{recursive:true}); mkdirSync(left.folder); writeFileSync(join(left.folder,'tracked.txt'),'main bytes\n'); }); expect(deleteTheLeftover(left).kind).toBe('skipped'); expect(readFileSync(join(left.folder,'tracked.txt'))).toEqual('main bytes\n');
/// ```
#[test]
fn a_folder_replaced_after_the_second_look_is_not_removed() {
    let left: Leftover = a_leftover("leftover-replaced-after-look");
    let folder: PathBuf = left.folder.clone();
    hooks::set(
        LEFTOVER_FOLDER_COMPARED,
        Rc::new(move || {
            std::fs::remove_dir_all(folder.as_path()).expect("the compared folder goes");
            std::fs::create_dir_all(folder.as_path()).expect("another folder takes the path");
            std::fs::write(folder.join("one.log"), b"a log\n").expect("a removable file");
            std::fs::write(folder.join("tracked.txt"), b"main bytes\n")
                .expect("a removable file equal to main");
        }),
    );
    let verdict: Verdict = delete_the_leftover(&left);
    hooks::clear();
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "the replacement folder is kept: {verdict:?}"
    );
    assert_eq!(
        std::fs::read(left.folder.join("tracked.txt")).expect("the replacement folder's file"),
        b"main bytes\n",
        "the folder that took the path after the comparison is untouched"
    );
}

/// What:
///  A service that cannot see every program leaves the leftover folder and writes no proof,
///  in another user namespace,
///  with a table it cannot list,
///  and with a table lost before the first look or between the two.
/// Why:
///  Each of these answered that nothing works there,
///  or settled the record as done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(deleteTheLeftover(inAContainer).kind).toBe('leftForAServiceThatSees');
/// ```
fn assert_left_queued(
    left: &Leftover,
    verdict: &Verdict,
) {
    assert!(
        matches!(verdict, Verdict::LeftForAServiceThatSees(_)),
        "the record stays for a service that can see: {verdict:?}"
    );
    assert!(
        left.folder.join("tracked.txt").is_file(),
        "the folder stands"
    );
    let proofs = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::read_proofs(left.common.as_path());
    assert!(
        proofs.is_empty(),
        "no proof settles a look nobody made: {proofs:?}"
    );
}

#[test]
fn a_service_in_another_user_namespace_leaves_the_leftover_folder_queued() {
    let left: Leftover = a_leftover("leftover-another-namespace");
    let link: PathBuf = left.proc.join("self").join("ns").join("user");
    std::fs::remove_file(link.as_path()).expect("the first namespace's link goes");
    std::os::unix::fs::symlink("user:[4026532392]", link.as_path()).expect("another namespace");
    let verdict: Verdict = delete_the_leftover(&left);
    assert_left_queued(&left, &verdict);
}

#[test]
fn a_table_that_cannot_be_listed_leaves_the_leftover_folder_queued() {
    use std::os::unix::fs::PermissionsExt;
    let left: Leftover = a_leftover("leftover-unlistable-table");
    std::fs::set_permissions(left.proc.as_path(), std::fs::Permissions::from_mode(0o300))
        .expect("the table takes the mode");
    let verdict: Verdict = delete_the_leftover(&left);
    std::fs::set_permissions(left.proc.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the table takes its mode back");
    assert_left_queued(&left, &verdict);
}

#[test]
fn a_table_lost_before_the_first_look_leaves_the_leftover_folder_queued() {
    let left: Leftover = a_leftover("leftover-table-lost-first");
    let sight = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::sight_of_a_fixture_table(left.proc.as_path());
    std::fs::remove_dir_all(left.proc.as_path()).expect("the table goes after the question");
    let verdict: Verdict =
        super::delete_the_leftover_folder_with(Some(&git_context()), &the_item_of(&left), &sight);
    assert_left_queued(&left, &verdict);
}

#[test]
fn a_table_lost_before_the_second_look_leaves_the_leftover_folder_queued() {
    let left: Leftover = a_leftover("leftover-table-lost-second");
    let table: PathBuf = left.proc.clone();
    hooks::set(
        LEFTOVER_FOLDER_CHECKED,
        Rc::new(move || {
            std::fs::remove_dir_all(table.as_path()).expect("the table goes between the looks");
        }),
    );
    let verdict: Verdict = delete_the_leftover(&left);
    hooks::clear();
    assert_left_queued(&left, &verdict);
}

#[test]
fn a_leftover_that_cannot_be_deleted_is_looked_at_again_once_what_kept_it_changes() {
    let left: Leftover = a_leftover("leftover-cannot-be-deleted");
    // The folder that holds the leftover refuses the last `rmdir`; it is outside the folder being deleted, so it keeps
    // its mode.
    std::fs::set_permissions(
        left.root.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o555),
    )
    .expect("a parent without the write bit");
    let verdict: Verdict = delete_the_leftover(&left);
    let proofs = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::read_proofs(left.common.as_path());
    let waits = proofs.len() == 1
        && !crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::blocker_changed(&proofs[0]);
    std::fs::set_permissions(
        left.root.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("writable again");
    assert!(matches!(verdict, Verdict::Retry(_)), "{verdict:?}");
    assert!(
        waits,
        "no command queues it while nothing changed: {proofs:?}"
    );
    assert!(
        proofs[0].main.is_some(),
        "the look is kept with main's commit"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_requeue::requeue_leftovers_for_a_command(
            &git_context(),
            left.common.as_path(),
        ),
        "a command queues it once the folder that refused has changed"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(left.root.as_path());
}
