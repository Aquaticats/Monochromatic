//! Controls of the folder a removal recorded in `failed` left standing:
//! the state a landed worktree is in when the worktree's own `.git` file and its registration
//! both went while the folder stayed,
//! the one sentence a later command of another worktree says about it,
//! that the sentence is said once,
//! that nothing in the folder is deleted,
//! and that a folder a registration still serves,
//! or one that is gone,
//! is left exactly as it is.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
// What:     `use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;` imports the program's own way of making a
//           fixture directory for one control.
// Why:      The test folders library that used to hold this function is a package of its own since
//           the lift of 6c3bcdfad4, and a fixture made through the library's own function would land
//           in the build's target folder: the program's wrapper hands the run's statements over
//           first, so this is the one way a control of this program makes one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fixture } from '../testing/test_support';
// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// What:
///  The names a landed worktree's folder holds when a removal that did not finish left it:
///  the ignored state this repository's own copy writes there,
///  and one tracked file.
/// Why:
///  The state the folder is in decides what a person does with it,
///  and a control reads the same shape:
///  the names the real folder held on 2026-12-08,
///  which are `.cache`,
///  `.claude`,
///  `.idea`,
///  `.slopo.local.dir`,
///  `SECURITY.md`,
///  and the two `*.local.md` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A slice, so an entry added or removed edits no count beside it (`checking_the_source_tree_against_the_rules::no_constant_list_of_text_carries_a_hand_counted_length`).
/// const THE_NAMES_THE_FOLDER_HELD: readonly string[] = ['cache-ignored-folder', 'claude-ignored-folder', 'idea-ignored-folder', 'slopo-ignored-folder', 'tracked.md', 'first.local.md', 'second.local.md'];
/// ```
const THE_NAMES_THE_FOLDER_HELD: &[&str] = &[
    ".cache",
    ".claude",
    ".idea",
    ".slopo.local.dir",
    "SECURITY.md",
    "copilot-replies.local.md",
    "pr-sentinel-no-match-findall.local.md",
];

/// What:
///  One lonely repository,
///  the folder a landed worktree left,
///  and another worktree the command that reads it runs in.
/// Why:
///  The step's subject is a folder judged by its own record while the command that runs it
///  stands in a different worktree,
///  so both places are named here and each is told apart in the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Standing = { commonDir: string; left: string; otherWorktree: string; registration: string };
/// ```
struct Standing {
    /// The repository's common Git directory,
    /// which owns the work records and the registrations.
    common_dir: PathBuf,
    /// The folder the removal left.
    left: PathBuf,
    /// The worktree the later command runs in,
    /// whose own ignored state nothing here may compare the folder with.
    other_worktree: PathBuf,
    /// The registration the removal was keyed by,
    /// which is gone by the time the record is read.
    registration: PathBuf,
}

/// What:
///  The state a landed worktree's folder is in when a removal that did not finish left it,
///  with the record of that removal in `failed`:
///  the folder holding the names above,
///  no `.git` file in it,
///  and no registration of it in the repository.
/// Why:
///  This is what the wrapper found at
///  2026-12-08T17:03:16-05:00 under `.claude/worktrees/pi-git-policy-cli-mains-tip-builds-...`,
///  and the control has to be able to meet the same state on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderAFailedRemovalLeft(name: string): Standing;
/// ```
fn a_folder_a_failed_removal_left(name: &str) -> Standing {
    let root: PathBuf = fixture(name);
    let common_dir: PathBuf = root.join("common");
    let left: PathBuf = root
        .join(".claude")
        .join("worktrees")
        .join("a-worktree-whose-branch-landed");
    let other_worktree: PathBuf = root.join("the-worktree-the-command-runs-in");
    let registration: PathBuf = common_dir
        .join("worktrees")
        .join("a-registration-that-went");
    for folder in [common_dir.as_path(), other_worktree.as_path()] {
        std::fs::create_dir_all(folder).expect("a folder of the fixture");
    }
    std::fs::create_dir_all(left.as_path()).expect("the folder the removal left");
    for one in THE_NAMES_THE_FOLDER_HELD {
        let inside: PathBuf = left.join(one);
        // A name with a dot and no extension is the copy of an ignored directory, which holds one file of its own.
        if one.starts_with('.') {
            std::fs::create_dir_all(inside.as_path()).expect("an ignored directory");
            std::fs::write(
                inside.join("build-output"),
                b"the copy of an ignored folder\n",
            )
            .expect("an ignored file");
            continue;
        }
        std::fs::write(inside.as_path(), b"what stood there\n").expect("a file of the folder");
    }
    return Standing {
        common_dir,
        left,
        other_worktree,
        registration,
    };
}

/// What:
///  The id the record of one removal is written under,
///  which is the removal's own name and its file name.
/// Why:
///  A control that looks for the record has to ask the record for its own name rather than make one up,
///  so the state is the state the program writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordOfTheRemoval(standing: Standing): { item: WorkItem; path: string };
/// ```
fn the_record_of_the_removal(standing: &Standing) -> (WorkItem, PathBuf) {
    let item: WorkItem = worktree_removal_item(
        standing.common_dir.as_path(),
        standing.left.as_path(),
        standing.registration.as_path(),
    );
    let failed: PathBuf = state_directory(
        work_directory(standing.common_dir.as_path()).as_path(),
        FAILED,
    );
    std::fs::create_dir_all(failed.as_path()).expect("the failed state folder");
    let record: PathBuf = failed.join(item.id().as_str());
    write_private_file_unsynced(record.as_path(), item.encode().as_bytes())
        .expect("the record of the removal");
    return (item, record);
}

/// What:
///  One command's pass over the records,
///  with the lines it wrote collected,
///  which is what a command whose stream takes every line answers.
/// Why:
///  The step writes each line through the command's own stream and takes the record only then,
///  so a control hands it a writer that keeps the line and answers that it reached the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommandThatSaysItsLines(commonDir: string): { answered: TheStepsAnswer; said: string[] };
/// ```
fn a_command_that_says_its_lines(common_dir: &Path) -> (TheStepsAnswer, Vec<String>) {
    let mut said: Vec<String> = Vec::new();
    let answered: TheStepsAnswer =
        the_folders_a_failed_removal_left(common_dir, &mut |line: &str| {
            said.push(line.to_owned());
            return true;
        });
    return (answered, said);
}

/// What:
///  One later command of another worktree reads the records,
///  and says one sentence naming the folder,
///  what stands in it,
///  the reason the repository gives,
///  and the command that takes it.
/// Why:
///  This is the outcome the round is about:
///  a folder a landed worktree's removal left is named once instead of standing in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theFoldersAFailedRemovalLeft(standing.commonDir); expect(said).toHaveLength(1);
/// ```
#[test]
fn a_later_command_names_the_folder_a_failed_removal_left_once() {
    let standing: Standing = a_folder_a_failed_removal_left("a-failed-removal-names-its-folder");
    let (_item, record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    let (answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert_eq!(
        said.len(),
        1,
        "one record is one sentence; the command said {said:?}"
    );
    assert_eq!(
        answered.taken, 1,
        "one record is taken with its sentence; the step took {}",
        answered.taken
    );
    let line: &str = said[0].as_str();
    assert!(
        line.contains(standing.left.display().to_string().as_str()),
        "the sentence names the folder it is about: {line}"
    );
    assert!(
        !line.contains(standing.other_worktree.display().to_string().as_str()),
        "the sentence is about the folder and never about the worktree the command runs in: {line}"
    );
    // The names at the top are what tells a copy of this repository's ignored state from something a person wrote.
    let named: usize = THE_NAMES_THE_FOLDER_HELD
        .iter()
        .filter(|one: &&&str| {
            return line.contains(**one);
        })
        .count();
    assert!(
        named > 0,
        "the sentence names what stands in the folder ({named} of its names): {line}"
    );
    assert!(
        line.contains("rm --recursive"),
        "the sentence names the command that takes a folder this repository does not register: {line}"
    );
    assert!(
        line.contains("does not serve a worktree there any more"),
        "the sentence says in plain words why the removal could not finish: {line}"
    );
    assert!(
        !record.exists(),
        "the record goes with the sentence, so no later command repeats it"
    );
    // Nothing this command cannot prove it wrote is deleted: every name is where it was.
    for one in THE_NAMES_THE_FOLDER_HELD {
        assert!(
            standing.left.join(one).exists(),
            "{one} was deleted by a command that could not prove the folder was its own"
        );
    }
}

/// What:
///  A second command of a repository whose one sentence was said says nothing.
/// Why:
///  A line at every command is one of the states this round must not leave behind:
///  the person reads it once and the repository goes quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theFoldersAFailedRemovalLeft(commonDir)).toHaveLength(0);
/// ```
#[test]
fn the_command_after_the_one_that_said_it_says_nothing() {
    let standing: Standing = a_folder_a_failed_removal_left("a-failed-removal-says-it-once");
    let (_item, _record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    let (first_answer, first): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert_eq!(first.len(), 1, "the first command says it: {first:?}");
    assert_eq!(first_answer.taken, 1, "and takes the one record it said");
    let (_second_answer, second): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert!(
        second.is_empty(),
        "the second command says nothing about a record the first took: {second:?}"
    );
}

/// What:
///  A folder the repository still registers is left to the queue and the service,
///  and its record stands.
/// Why:
///  A worktree that is still there is one a removal may still finish,
///  and this step says nothing about a worktree something else is going to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the fixture's left folder gets a `.git` naming a registration this repository holds
/// expect(theFoldersAFailedRemovalLeft(commonDir)).toHaveLength(0);
/// ```
#[test]
fn a_folder_a_registration_serves_is_left_alone() {
    let standing: Standing = a_folder_a_failed_removal_left("a-failed-removal-serves-a-worktree");
    let (_item, record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    let admin: PathBuf = standing
        .common_dir
        .join("worktrees")
        .join("still-registered");
    std::fs::create_dir_all(admin.as_path()).expect("a registration");
    // Git's own two files: the worktree's `.git` names the registration, and the registration's `gitdir` names that `.git`
    //  file back, which is what `registered_worktree` proves before it answers a registration.
    std::fs::write(
        standing.left.join(".git").as_path(),
        format!("gitdir: {}\n", admin.display()),
    )
    .expect("the worktree's pointer");
    std::fs::write(
        admin.join("gitdir").as_path(),
        format!("{}/.git\n", standing.left.display()),
    )
    .expect("the registration's back-link");
    let (_answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert!(
        said.is_empty(),
        "a worktree this repository still serves is the queue's and the service's: {said:?}"
    );
    assert!(
        record.exists(),
        "the record of a worktree that is still registered stands for the removal that reads it"
    );
}

/// What:
///  A record whose folder is gone is a removal that finished,
///  and nothing is said about a folder that is not there.
/// Why:
///  The sentence names a folder,
///  and a sentence about a path with nothing at it would send a person to a `rm` that has nothing to take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(standing.left, { recursive: true }); expect(theFoldersAFailedRemovalLeft(commonDir)).toHaveLength(0);
/// ```
#[test]
fn a_record_whose_folder_is_gone_says_nothing() {
    let standing: Standing = a_folder_a_failed_removal_left("a-failed-removal-whose-folder-went");
    let (_item, _record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    std::fs::remove_dir_all(standing.left.as_path())
        .expect("the folder goes, as a removal takes it");
    let (_answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert!(
        said.is_empty(),
        "nothing stands at the path, so there is no folder to name: {said:?}"
    );
}

/// What:
///  A record of a renamed subvolume is another step's leaving and is not read here.
/// Why:
///  That folder is a `cli-git-deleting-<id>` name a queue record still owes a delete for,
///  and the step that queues it again must not read it as a worktree's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a record whose reference is not the worktree removal's
/// expect(theFoldersAFailedRemovalLeft(commonDir)).toHaveLength(0);
/// ```
#[test]
fn a_leaving_of_a_renamed_subvolume_is_another_steps() {
    let standing: Standing =
        a_folder_a_failed_removal_left("a-failed-removal-of-a-renamed-subvolume");
    let (item, record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    let renamed: WorkItem = WorkItem {
        branch_ref: String::from("refs/worktree/cli-git-service/delete"),
        ..item.clone()
    };
    // A publish is exclusive, so the record the fixture wrote goes before the other one is published at its name.
    std::fs::remove_file(record.as_path()).expect("the record of the whole-worktree removal goes");
    write_private_file_unsynced(record.as_path(), renamed.encode().as_bytes())
        .expect("the record of a renamed subvolume");
    let (_answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert!(
        said.is_empty(),
        "a renamed subvolume's leaving is read by the step that queues its delete: {said:?}"
    );
}

/// What:
///  A stream that took no line leaves the record for the next command,
///  and the step says it took nothing.
/// Why:
///  A command's standard error can be a pipe whose reader stopped,
///  a closed terminal,
///  or the null device;
///  a sentence that did not reach a reader must not take the only record that names the folder,
///  or the person's one statement is gone with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = theFoldersAFailedRemovalLeft(commonDir, () => false);
/// expect(answered.taken).toBe(0); expect(recordExists).toBe(true);
/// ```
#[test]
fn a_stream_that_took_no_line_keeps_the_record() {
    let standing: Standing = a_folder_a_failed_removal_left("a-stream-that-took-no-line");
    let (_item, record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    let mut said: Vec<String> = Vec::new();
    let answered: TheStepsAnswer =
        the_folders_a_failed_removal_left(standing.common_dir.as_path(), &mut |line: &str| {
            said.push(line.to_owned());
            return false;
        });
    assert_eq!(
        answered.taken, 0,
        "a line the stream did not take is no sentence said, so no record is taken"
    );
    assert!(
        record.exists(),
        "the record stands for the next command that can say it"
    );
    assert_eq!(said.len(), 1, "the line was made and handed to the stream");
}

/// What:
///  A pointer file that stands keeps the record and says nothing,
///  because the repository may still serve that worktree and this command cannot decide.
/// Why:
///  `registered_worktree` answers a permission,
///  an input-output error or a full descriptor table
///  with the same words as a registration that is not there (`worktree_registration_proof.rs`,
///  `RegistrationRefusal::Undecided`),
///  and a step that read those words as "gone" would name a folder
///  of a worktree the repository still holds and take the record the service still needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(where.left, '.git'), `gitdir: ${where.registration}\n`);
/// expect(theFoldersAFailedRemovalLeft(where.commonDir, alwaysTrue)).toEqual({ read: 1, taken: 0 });
/// ```
#[test]
fn a_pointer_that_stands_keeps_the_record_and_says_nothing() {
    let standing: Standing = a_folder_a_failed_removal_left("a-pointer-that-stands");
    let (_item, record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    std::fs::write(
        standing.left.join(".git").as_path(),
        format!("gitdir: {}\n", standing.registration.display()),
    )
    .expect("the pointer the step reads first");
    let (answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert!(
        said.is_empty(),
        "nothing is said about a folder this command cannot prove the repository no longer serves: {said:?}"
    );
    assert_eq!(
        answered.taken, 0,
        "and its record is left for the command that can decide about it"
    );
    assert!(
        record.exists(),
        "the record of a worktree whose pointer stands is still there"
    );
}

/// What:
///  A folder of other kinds' records costs the one read of this step's own.
/// Why:
///  `failed` holds every kind of work this repository queues,
///  and a speaking command runs this step;
///  the record's name begins with its kind's name,
///  so the step opens the removal's records and no other,
///  which is what the file names allow (the name separates a removal from a relink,
///  a push,
///  a review,
///  a trash,
///  a landed sweep and a maintenance item,
///  and only the reference inside a `subvolume-delete-`
///  record separates a whole-worktree removal from a renamed subvolume's leaving).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const kind of ['relink', 'push', 'review', 'trash', 'landed-sweep', 'maintenance']) writeOneRecord(kind);
/// const answered = theFoldersAFailedRemovalLeft(where.commonDir, alwaysTrue);
/// expect(answered.read).toBe(1); expect(answered.taken).toBe(1);
/// ```
#[test]
fn a_folder_of_other_kinds_records_costs_one_read() {
    let standing: Standing = a_folder_a_failed_removal_left("a-folder-of-other-kinds");
    let (_item, _record): (WorkItem, PathBuf) = the_record_of_the_removal(&standing);
    let failed: PathBuf = state_directory(
        work_directory(standing.common_dir.as_path()).as_path(),
        FAILED,
    );
    // One record of each other kind the queue holds on this machine, each published at its own kind's name.
    let others: [&str; 6] = [
        "relink",
        "push",
        "review",
        "trash",
        "landed-sweep",
        "maintenance",
    ];
    for (index, kind) in others.iter().enumerate() {
        let other: PathBuf = failed.join(format!("{kind}-{index}-one-of-another-kind"));
        write_private_file_unsynced(
            other.as_path(),
            format!("{{\"v\":1,\"kind\":\"{kind}\"}}\n").as_bytes(),
        )
        .expect("a record of another kind");
    }
    let (answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(standing.common_dir.as_path());
    assert_eq!(
        answered.read,
        1,
        "the step opens the one removal's record and none of the {} others",
        others.len()
    );
    assert_eq!(
        answered.taken, 1,
        "and it takes that one, whose folder stands and whose registration is gone"
    );
    assert_eq!(said.len(), 1, "with its one sentence");
    let mut records_left: usize = 0;
    for entry in std::fs::read_dir(failed.as_path())
        .expect("the failed state folder")
        .flatten()
    {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        for kind in others {
            if name.starts_with(format!("{kind}-").as_str()) {
                records_left = records_left.saturating_add(1);
                break;
            }
        }
    }
    assert_eq!(
        records_left,
        others.len(),
        "every other kind's record stands where it was"
    );
}

/// What:
///  The sentence about a plain folder a failed removal left names the folder and its own reason,
///  without calling every failure an entry that could not be deleted or saying nothing in it belongs to the worktree.
/// Why:
///  A failure can be any reason the service gave,
///  and the folder at the hidden name may hold the worktree's files or another person's replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theFoldersAFailedRemovalLeft(common).said[0];
/// expect(line).toContain(reason); expect(line).not.toContain('an entry in it could not be deleted');
/// expect(line).not.toContain('Nothing else in it belongs to the worktree');
/// ```
#[test]
fn a_plain_folders_failed_record_names_its_own_reason_and_claims_no_entry_failed() {
    let root: PathBuf = fixture("a-plain-failed-removal-words");
    let common_dir: PathBuf = root.join("common");
    let parent_path: PathBuf = root.join("worktrees");
    std::fs::create_dir_all(common_dir.as_path()).expect("common");
    std::fs::create_dir_all(parent_path.as_path()).expect("the worktrees folder");
    let item: WorkItem = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::plain_folder_item(
        common_dir.as_path(),
        parent_path.as_path(),
        &crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId {
            device: 1,
            inode: 2,
            birth: Some((1, 2)),
        },
    )
    .expect("a plain folder item");
    let target: PathBuf = PathBuf::from(item.parent.as_str());
    std::fs::create_dir_all(target.as_path()).expect("the hidden folder the removal left");
    let kept: PathBuf = target.join("kept.txt");
    std::fs::write(kept.as_path(), b"the worktree's file\n").expect("a file of the folder");
    let reason: &str = "the folder is not the one the record names";
    let failed: PathBuf = state_directory(work_directory(common_dir.as_path()).as_path(), FAILED)
        .join(item.id().as_str());
    std::fs::create_dir_all(failed.parent().expect("the failed state folder"))
        .expect("the failed state folder");
    write_private_file_unsynced(
        failed.as_path(),
        item.encode_failed(reason, "2026-12-29T00:00:00.000Z")
            .as_bytes(),
    )
    .expect("the failed record of the plain folder");
    let (answered, said): (TheStepsAnswer, Vec<String>) =
        a_command_that_says_its_lines(common_dir.as_path());
    assert_eq!(
        answered.taken, 1,
        "the failed record is taken with its sentence"
    );
    assert_eq!(said.len(), 1, "one sentence is said about it: {said:?}");
    let line: &str = said[0].as_str();
    assert!(
        line.contains(target.display().to_string().as_str()),
        "the sentence names the folder: {line}"
    );
    assert!(
        line.contains(reason),
        "the sentence carries the failure's own reason: {line}"
    );
    assert!(
        line.contains("deletion failed"),
        "the sentence says the deletion failed: {line}"
    );
    assert!(
        !line.contains("an entry in it could not be deleted"),
        "the sentence does not name an entry failure for every reason: {line}"
    );
    assert!(
        !line.contains("Nothing else in it belongs to the worktree"),
        "the sentence does not say the folder holds another person's files: {line}"
    );
    assert!(kept.is_file(), "nothing in the folder was deleted");
    remove(root.as_path());
}
