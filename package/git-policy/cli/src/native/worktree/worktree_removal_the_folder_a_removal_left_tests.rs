//! Controls of the last look a removal takes at the name it removed:
//! a writer of this program that puts the folder back after the destroy,
//! the removal that takes it again,
//! a folder no record of this program accounts for,
//! which stands and is said to be kept,
//! and the records the words name a writer by.

use super::*;
use crate::test_support::{
    age,
    fixture,
    git,
    git_context,
    remove,
    repository,
};
use crate::worktree_command_facts::RemovePlan;
use crate::worktree_removal_holds_the_worktree::Held;
use crate::worktree_remove_operations::RemoveOperations;
use crate::worktree_remove_outcome::RemoveOutcome;
use crate::worktree_remove_request_and_last_look::RemoveRequest;
use crate::worktree_remove_when_every_condition_holds::remove_with;
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A stand-in for the kernel of one removal,
///  with one action that runs after the destroy removed the folder.
/// Why:
///  A program of this wrapper writing into a worktree after its add returned is what puts the
///  folder back,
///  and a control cannot time a real writer against a real destroy;
///  this action stands where that write lands,
///  so the folder comes back at every run of the
///  control instead of twice in eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stand = { subvolumes: [worktree], afterDestroy: () => writer() };
/// ```
struct Stand {
    /// The directories the stand-in calls subvolume roots.
    subvolumes: Vec<PathBuf>,
    /// Runs once,
    /// after the destroy removed the directory.
    after_destroy: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl RemoveOperations for Stand {
    fn is_subvolume_root(
        &self,
        path: &Path,
    ) -> bool {
        return self.subvolumes.iter().any(|known: &PathBuf| {
            return known == path;
        });
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn check_clean(
        &self,
        request: &RemoveRequest<'_>,
        admin: &Path,
        _common_dir: &Path,
    ) -> Result<(), String> {
        let own_common_dir: &Path = admin.parent().and_then(Path::parent).ok_or_else(|| {
            return String::from("no common directory");
        })?;
        // The proof's source is not this control's subject: the store is what matters here.
        return match crate::worktree_clean::check_clean(
            request.context,
            request.plan.target.as_path(),
            admin,
            own_common_dir,
        ) {
            Ok(_clean) => Ok(()),
            Err(refusal) => Err(refusal.reason),
        };
    }

    fn destroy(
        &self,
        held: &Held,
    ) -> Result<(), String> {
        std::fs::remove_dir_all(
            crate::fs_beneath::handle_path(&held.parent).join(held.name.as_os_str()),
        )
        .map_err(|error: std::io::Error| {
            return error.to_string();
        })?;
        // The write that puts the folder back lands here, in the moment the destroy returned.
        if let Some(action) = self.after_destroy.borrow_mut().take() {
            action();
        }
        return Ok(());
    }
}

/// A repository with one tracked file.
fn repository_with_file(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    return repo;
}

/// A linked worktree at `directory`,
/// provably clean,
/// and its real path.
fn clean_worktree(
    repo: &Path,
    directory: &Path,
    branch: &str,
) -> PathBuf {
    git(
        repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            directory.to_str().expect("UTF-8"),
        ],
    );
    let canonical: PathBuf = std::fs::canonicalize(directory).expect("canonical");
    age(canonical.join("tracked.txt").as_path());
    git(canonical.as_path(), &["update-index", "--refresh"]);
    return canonical;
}

/// A plan that names `target` by `operand`,
/// forced,
/// so the proof of cleanliness does not decide the control.
fn forced_plan_named(
    target: &Path,
    operand: &str,
) -> RemovePlan {
    return RemovePlan {
        target: target.to_path_buf(),
        operand: OsString::from(operand),
        force: true,
    };
}

/// Run the removal of `plan` in the repository `repo` on the stand-in.
fn run(
    stand: &Stand,
    repo: &Path,
    plan: &RemovePlan,
) -> RemoveOutcome {
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    return remove_with(
        stand,
        &RemoveRequest {
            context: &git_context(),
            plan,
            common_dir: common_dir.as_path(),
            last_look: None,
        },
    );
}

/// What:
///  The tree a writer of this program leaves when it writes into a worktree whose own directories
///  are made again:
///  `node_modules/.pnpm-store/v11/files`,
///  the shape the report of 2026-11-13 left behind.
/// Why:
///  A real install writes this with its own directories made for it,
///  so this is what a control has
///  to leave at the name to stand where that write lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const write = (folder: string) => { fs.mkdirSync(join(folder, 'node_modules/.pnpm-store/v11/files'), { recursive: true }); fs.writeFileSync(join(folder, 'node_modules/.pnpm-store/v11/files/blob'), 'bytes'); };
/// ```
fn a_writer_puts_the_folder_back(folder: &Path) {
    let store: PathBuf = folder.join("node_modules/.pnpm-store/v11/files");
    std::fs::create_dir_all(store.as_path()).expect("the directories a writer makes for itself");
    std::fs::write(store.join("blob"), b"the bytes an install was writing\n").expect("a file");
}

/// What:
///  The journal a copy of a worktree's ignored state writes before it touches the destination,
///  naming the ignored roots it is copying there.
/// Why:
///  That journal is the one record of this program that says which names a copy writes at the top of
///  the worktree,
///  and a control that needs a folder shown to be a writer's own leftovers stands where the copy
///  itself stands:
///  the copy writes its journal before its first entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journal = createJournalFor({ commonDir, destinationRoot, snapshot: { selectedRoots: ['node_modules'], ... }, owner });
/// ```
fn a_copy_leaves_its_journal(
    common_dir: &Path,
    destination_root: &Path,
    selected_roots: &[&[u8]],
) {
    let container: PathBuf = destination_root
        .parent()
        .expect("the freed name stands in a folder")
        .join(".cli-git-worktree-copy-0000000000a1");
    let snapshot: crate::worktree_copy_stage_snapshot::StagedSnapshot =
        crate::worktree_copy_stage_snapshot::StagedSnapshot {
            entries: Vec::new(),
            selected_roots: selected_roots
                .iter()
                .map(|root: &&[u8]| {
                    return root.to_vec();
                })
                .collect(),
            source_root: destination_root
                .parent()
                .expect("the freed name stands in a folder")
                .to_path_buf(),
            stage_container: container.clone(),
            stage_root: container.join("payload"),
            unreadable: Vec::new(),
            uncopiable: Vec::new(),
            unsettled: Vec::new(),
            other_file_system: Vec::new(),
            mount_table_unreadable: Vec::new(),
        };
    let owner: crate::worktree_copy_owner::CopyOwner =
        crate::worktree_copy_owner::current_copy_owner().expect("this process names itself");
    crate::worktree_copy_journal::create_journal_for(
        common_dir,
        destination_root,
        &snapshot,
        &owner,
    )
    .expect("the journal a running copy writes");
}

/// What:
///  The records of a repository,
///  read as the removal reads them.
/// Why:
///  A control asks the same seam the removal asks,
///  so what it proves is what a removal meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = { kind: 'present', commonDir };
/// ```
fn the_records(common_dir: &Path) -> TheRecordsPresent<'_> {
    return TheRecordsPresent {
        common_dir,
    };
}

/// What:
///  A removal whose destroy is followed by a writer that makes the folder again ends with the
///  folder gone,
///  and with nothing the writer left.
/// Why:
///  This is the promise of issue 6298:
///  a removal that reports success reports a folder that is gone.
///  The writer stands where the real one lands,
///  after the destroy,
///  so the folder comes back at every
///  run of this control instead of twice in eight.
#[test]
fn a_folder_a_writer_puts_back_after_the_destroy_is_taken_again_and_the_removal_finishes() {
    let root: PathBuf = fixture("folder-left-writer");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    // The copy's journal names `node_modules` as a root it copies, which is what shows the folder the
    //  writer puts back to be this program's own leftovers rather than somebody else's.
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    a_copy_leaves_its_journal(common_dir.as_path(), worktree.as_path(), &[b"node_modules"]);
    let written: PathBuf = worktree.clone();
    let stand: Stand = Stand {
        subvolumes: vec![worktree.clone()],
        after_destroy: RefCell::new(Some(Box::new(move || {
            a_writer_puts_the_folder_back(written.as_path());
        }))),
    };
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &forced_plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        matches!(
            outcome,
            RemoveOutcome::Removed | RemoveOutcome::DestroyedInPlace
        ),
        "the removal reports success, so the folder must be gone: {outcome:?}"
    );
    assert!(
        !worktree.exists(),
        "nothing the writer left stands at the name the removal freed"
    );
    remove(root.as_path());
}

/// What:
///  A link that stands at the name after a removal makes the removal answer `Incomplete`,
///  with the folder,
///  what stands there,
///  and the command that ends it.
/// Why:
///  A link is no folder of this program's own writer,
///  so the look keeps it and says so;
///  a removal that reported success here would leave a person looking for a worktree that is gone
///  beside something the registration no longer names.
#[test]
fn something_this_program_did_not_write_that_stays_makes_the_removal_answer_with_the_line_that_names_it()
 {
    let root: PathBuf = fixture("folder-left-report");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    // A link at the name is nobody's leftovers of this program, so it stays and the words have to say
    // that it was kept.
    let target: PathBuf = worktree.clone();
    let stand: Stand = Stand {
        subvolumes: vec![worktree.clone()],
        after_destroy: RefCell::new(Some(Box::new(move || {
            std::os::unix::fs::symlink(target.join("elsewhere"), target.as_path())
                .expect("a link at the name the removal freed");
        }))),
    };
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &forced_plan_named(worktree.as_path(), "../wt"),
    );
    let report: String = match outcome {
        RemoveOutcome::Incomplete(report) => report,
        other => panic!("a folder that stays is not a finished removal: {other:?}"),
    };
    assert!(
        report.contains(worktree.to_str().expect("UTF-8")),
        "the line names the folder: {report}"
    );
    assert!(
        report.contains("rm --recursive --"),
        "the line names the command that ends it: {report}"
    );
    assert!(
        report.contains("git worktree remove` cannot take this folder"),
        "the line says the removal cannot take it again: {report}"
    );
    assert!(
        report.contains("this command kept it and the name stays taken"),
        "the line says the thing was kept: {report}"
    );
    let _removed = std::fs::remove_file(worktree.as_path());
    remove(root.as_path());
}

/// What:
///  The line names the folder,
///  what the folder holds,
///  the record of the writer this program keeps,
///  what met the removal when it tried again,
///  and the command that ends the state.
/// Why:
///  A person told only that "something" is writing into a folder cannot decide whether to wait or
///  to end it,
///  and a folder of thousands of entries has to stay one line;
///  this is the whole of the line the promise of issue 6298 asks for,
///  read from the words alone.
#[test]
fn the_words_name_the_folder_what_it_holds_the_writer_the_meeting_and_the_command() {
    let folder: PathBuf = PathBuf::from("/home/someone/worktrees/one");
    let record: PathBuf =
        PathBuf::from("/repo/.git/monochromatic-git-policy-cli/work/pending/relink-abc");
    let names: Vec<String> = vec![
        String::from("node_modules"),
        String::from(".git"),
        String::from("src"),
    ];
    let report: String = crate::worktree_remove_reports::a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        true,
        Some(AWriterOfOurs {
            record: record.clone(),
            what: "the package state of this worktree, which is still to be relinked",
            ends: "that command ends on its own",
            writes: None,
        }),
        &WhyItStayed::TheLookCouldNotTakeIt(String::from(
            "worktrees/one is not a directory this removal may remove",
        )),
    );
    assert!(
        report.contains(folder.to_str().expect("UTF-8")),
        "the line names the folder: {report}"
    );
    assert!(
        report.contains("node_modules, .git, src and more"),
        "the line names what the folder holds and says there is more: {report}"
    );
    assert!(
        report.contains("package state of this worktree"),
        "the line names what wrote there: {report}"
    );
    assert!(
        report.contains(record.to_str().expect("UTF-8")),
        "the line names the record of that write: {report}"
    );
    assert!(
        report.contains("Taking it again stopped at: worktrees/one is not a directory"),
        "the line says what met the removal: {report}"
    );
    assert!(
        report.contains("rm --recursive -- /home/someone/worktrees/one"),
        "the line names the command that ends it: {report}"
    );
    assert!(
        report.contains("git worktree remove` cannot take this folder"),
        "the line says the removal cannot take it again: {report}"
    );
    // A writer this program keeps no record of is said to be unknown, never guessed at.
    let unknown: String = crate::worktree_remove_reports::a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        false,
        None,
        &WhyItStayed::NotShownToBeOurs,
    );
    assert!(
        unknown.contains("no record of this program names it any more"),
        "the line says what it does not know: {unknown}"
    );
    assert!(
        unknown.contains(
            "Nothing in it was deleted, so this command kept it and the name stays taken."
        ),
        "the line says the folder was kept: {unknown}"
    );
    assert!(
        !unknown.contains("and more"),
        "a folder of three entries says there is no more: {unknown}"
    );
    // A record that names its worktree and not the names it writes says so, and the folder is kept too.
    let unnamed: String = crate::worktree_remove_reports::a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        false,
        Some(AWriterOfOurs {
            record: record.clone(),
            what: "the package state of this worktree, which is still to be relinked",
            ends: "that command ends on its own",
            writes: None,
        }),
        &WhyItStayed::NotShownToBeOurs,
    );
    assert!(
        unnamed.contains("the record does not say what names that writer writes there"),
        "the line says the record names no name: {unnamed}"
    );
    assert!(
        unnamed.contains("this command kept it and the name stays taken"),
        "the line says the folder was kept: {unnamed}"
    );
}

/// What:
///  The records of a repository name a relink still queued for a worktree,
///  and name nothing for a worktree the queue does not hold.
/// Why:
///  The relink is the writer the report of 2026-11-13 names:
///  its tool is `pnpm install` in the new
///  worktree,
///  and a write whose own directories are made again leaves
///  `node_modules/.pnpm-store/v11` behind.
///  The words are only worth reading if they name that record,
///  so the reader is proved against a
///  real queue.
#[test]
fn the_queue_names_the_relink_of_a_worktree_the_removal_is_about() {
    let root: PathBuf = fixture("folder-left-queue");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let work: PathBuf = common_dir.join(crate::work_item::WORK_DIRECTORY);
    let pending: PathBuf = work.join(crate::work_item::PENDING);
    crate::private_storage::create_private_directory_all(pending.as_path()).expect("the queue");
    let item: crate::work_item::WorkItem = crate::work_item::WorkItem {
        kind: crate::work_item::WorkKind::Relink,
        repository: worktree.clone(),
        git_dir: common_dir.clone(),
        branch_ref: String::from("relink"),
        oid: String::from("0123456789012345678901234567890123456789"),
        parent: String::from("{}"),
        created: String::from("2026-11-30T00:00:00-05:00"),
        tries: 0,
        transport: false,
    };
    let record: PathBuf = pending.join(item.id());
    crate::private_storage::write_private_file_unsynced(record.as_path(), item.encode().as_bytes())
        .expect("a queued relink");
    let records: TheRecordsPresent<'_> = TheRecordsPresent {
        common_dir: common_dir.as_path(),
    };
    let found: AWriterOfOurs = records
        .writer_for(worktree.as_path())
        .expect("the queue names the relink of this worktree");
    assert_eq!(found.record, record, "the words name the record itself");
    assert!(
        found.what.contains("package state"),
        "the words say what is written: {}",
        found.what
    );
    assert_eq!(
        records.writer_for(root.join("another").as_path()),
        None,
        "a worktree the queue does not hold has no writer named for it"
    );
    remove(root.as_path());
}

/// What:
///  A folder that stands at the name a removal Git performed freed,
///  holding a file whose bytes no record of this program names,
///  is kept,
///  and the one line says what stands there and that it was kept.
/// Why:
///  This is the reproduction of the second-pass read's M1:
///  after a removal that ended well the look took whatever stood at the name,
///  and a folder another session or a person made in the window after Git's exit
///  was deleted without a word.
///  A command whose whole reason to exist is that it never discards a person's data
///  may take only what its own records show that one of its own writers left.
///  Nothing here is a writer of this program:
///  the file's bytes are the person's,
///  and no journal and no queue item names them.
#[test]
fn a_file_no_record_of_this_program_names_is_kept_and_the_line_says_so() {
    let root: PathBuf = fixture("folder-left-a-persons-file");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    // What: the removal Git performs for this worktree, as the person's own command makes it.
    // Why:  the look belongs to a removal Git performed, and the name is only free once that has run.
    git(
        repo.as_path(),
        &["worktree", "remove", worktree.to_str().expect("UTF-8")],
    );
    assert!(!worktree.exists(), "Git removed the worktree");
    // What: the folder a person or another session put at the name in the window after Git's exit.
    // Why:  this is what the look finds, and no record of this program names anything in it.
    let put_back: PathBuf = worktree.join("notes");
    std::fs::create_dir_all(put_back.as_path()).expect("a folder at the freed name");
    std::fs::write(put_back.join("mine.txt"), b"bytes only I wrote\n").expect("a person's file");
    let records: TheRecordsPresent<'_> = the_records(common_dir.as_path());
    let report: Option<String> =
        crate::worktree_removal_the_folder_a_removal_left::the_folder_a_removal_left(
            worktree.as_path(),
            &records,
        );
    let line: String = report.expect("the name is not free, and the removal has to say so");
    assert!(
        put_back.join("mine.txt").is_file(),
        "the folder holds the person's bytes still: {line}"
    );
    assert!(
        line.contains(
            "nothing in it was deleted, so this command kept it and the name stays taken"
        ) || line.contains(
            "Nothing in it was deleted, so this command kept it and the name stays taken"
        ),
        "the line says the folder was kept: {line}"
    );
    assert!(
        line.contains("no record of this program names it any more"),
        "the line says no record of this program names it: {line}"
    );
    assert!(
        line.contains("holding notes"),
        "the line says what stands there: {line}"
    );
    remove(root.as_path());
}

/// What:
///  A folder whose names a queued record does not name is kept,
///  even though that record names a writer of this program for the worktree.
/// Why:
///  A record that names a program and not the names it writes says nothing about what stands
///  at the freed name,
///  and a command that deleted the folder on the record alone would still discard a person's file
///  that happened to lie beside a writer's own.
#[test]
fn a_record_that_names_no_name_keeps_what_it_cannot_account_for() {
    let root: PathBuf = fixture("folder-left-a-record-naming-no-name");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let work: PathBuf = common_dir.join(crate::work_item::WORK_DIRECTORY);
    let pending: PathBuf = work.join(crate::work_item::PENDING);
    crate::private_storage::create_private_directory_all(pending.as_path()).expect("the queue");
    // What: the relink record the add queues for this worktree, whose payload names tools and no path.
    // Why:  the queue says a writer may run there, and nothing in it says which names that writer writes.
    let item: crate::work_item::WorkItem = crate::work_item::WorkItem {
        kind: crate::work_item::WorkKind::Relink,
        repository: worktree.clone(),
        git_dir: common_dir.clone(),
        branch_ref: String::from("refs/monochromatic/relink"),
        oid: String::from("0123456789012345678901234567890123456789"),
        parent: String::from("{}"),
        created: String::from("2026-11-30T00:00:00-05:00"),
        tries: 0,
        transport: false,
    };
    crate::private_storage::write_private_file_unsynced(
        pending.join(item.id()).as_path(),
        item.encode().as_bytes(),
    )
    .expect("a queued relink");
    git(
        repo.as_path(),
        &["worktree", "remove", worktree.to_str().expect("UTF-8")],
    );
    let put_back: PathBuf = worktree.join("node_modules");
    std::fs::create_dir_all(put_back.as_path()).expect("a folder at the freed name");
    std::fs::write(put_back.join("blob"), b"bytes the record does not name\n").expect("a file");
    let records: TheRecordsPresent<'_> = the_records(common_dir.as_path());
    let report: Option<String> =
        crate::worktree_removal_the_folder_a_removal_left::the_folder_a_removal_left(
            worktree.as_path(),
            &records,
        );
    let line: String = report.expect("the name is not free, and the removal has to say so");
    assert!(
        put_back.join("blob").is_file(),
        "the folder stands with its bytes: {line}"
    );
    assert!(
        line.contains("the record does not say what names that writer writes there"),
        "the line says the record names no name: {line}"
    );
    assert!(
        line.contains(
            "Nothing in it was deleted, so this command kept it and the name stays taken"
        ),
        "the line says the folder was kept: {line}"
    );
    remove(root.as_path());
}

/// What:
///  A folder whose every name the copy's journal names is taken again,
///  and a folder that holds one name the journal does not name is kept whole.
/// Why:
///  What a record shows goes,
///  as it did before this change,
///  and the copy's journal is the record that names the most;
///  the kept folder is what stops a command from emptying a person's file out of a writer's own
///  folder,
///  which deleting only the recorded names would do.
#[test]
fn a_folder_the_record_names_is_taken_and_a_folder_it_does_not_is_kept() {
    let root: PathBuf = fixture("folder-left-recorded-names");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    a_copy_leaves_its_journal(
        common_dir.as_path(),
        worktree.as_path(),
        &[b"node_modules", b"packages/one/dist"],
    );
    git(
        repo.as_path(),
        &["worktree", "remove", worktree.to_str().expect("UTF-8")],
    );
    let recorded: PathBuf = worktree.join("node_modules/.pnpm-store/v11/files");
    std::fs::create_dir_all(recorded.as_path()).expect("the names the record holds");
    std::fs::write(recorded.join("blob"), b"bytes a copy was writing\n").expect("a file");
    let records: TheRecordsPresent<'_> = the_records(common_dir.as_path());
    // What: what the look answers for a folder holding only names the journal names.
    // Why:  nothing stands there afterwards, so the removal's promise is kept.
    let report: Option<String> =
        crate::worktree_removal_the_folder_a_removal_left::the_folder_a_removal_left(
            worktree.as_path(),
            &records,
        );
    assert_eq!(
        report, None,
        "the folder the record names is taken again, so the name is free"
    );
    assert!(!worktree.exists(), "nothing the copy left stands there");
    // What: the same record, with one name beside the writer's own that it does not name.
    // Why:  that name may be a person's, and the folder is then kept whole rather than emptied of
    //       everything but the writer's own paths.
    std::fs::create_dir_all(recorded.as_path()).expect("the names the record holds");
    std::fs::write(recorded.join("blob"), b"bytes a copy was writing\n").expect("a file");
    std::fs::write(worktree.join("mine.txt"), b"bytes only I wrote\n").expect("a person's file");
    let kept: Option<String> =
        crate::worktree_removal_the_folder_a_removal_left::the_folder_a_removal_left(
            worktree.as_path(),
            &records,
        );
    let line: String = kept.expect("one name the record does not hold keeps the folder");
    assert!(
        worktree.join("mine.txt").is_file(),
        "nothing of the folder was deleted: {line}"
    );
    assert!(
        line.contains("the record names what that writer writes there: node_modules, packages"),
        "the line names what the record says the writer writes: {line}"
    );
    remove(root.as_path());
}
