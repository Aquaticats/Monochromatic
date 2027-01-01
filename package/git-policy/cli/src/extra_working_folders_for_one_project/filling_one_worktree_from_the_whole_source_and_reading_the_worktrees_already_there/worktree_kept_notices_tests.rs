//! What:
//!  Controls of the record a removal leaves for a worktree it kept:
//!  the words the person reads,
//!  that they are read once,
//!  that nothing is removed before they are out,
//!  and that a second removal of one worktree reads the record that stands instead of writing over it.
//! Why:
//!   The worktree a service keeps stays in the repository with no command of the merge left to say so,
//!  so the record is the only statement a person gets,
//!  and a record read twice or never is either noise or silence.
//!  A removal of one worktree runs more than once
//!  (a later merge hands the same worktree over again),
//!  and a statement a person has not read yet is not something a second removal may replace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordKeptWorktree(commonDir, { worktree, branch, why }); const texts = shown(keptWorktreeNotices(commonDir)); expect(texts[0]).toContain(...)
//! ```

use super::{
    kept_notice_directory,
    kept_worktree_notices,
    record_kept_worktree,
    record_name,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_inode::the_same_object;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The words one command shows for the records this repository holds.
/// Why:
///   A record goes only once its words are written out,
/// so a control reads them through the step the person's terminal receives them by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = shownNotices(keptWorktreeNotices(commonDir));
/// ```
fn shown(common_dir: &Path) -> Vec<String> {
    return shown_notices(kept_worktree_notices(common_dir));
}

/// The branch every record of these controls names.
const BRANCH: &str = "refs/heads/topic";

/// The reason one record of these controls gives,
/// which is this program's own sentence for a worktree a lock keeps.
const A_LOCK_KEEPS_IT: &str = "it is locked, and a lock is a promise to keep it";

/// The reason that says something the one above does not,
/// copied from the refusal the source gives for a worktree nothing proves this program made
/// (`worktree_remove_hand_over_service_removal.rs`,
/// the `added_by_the_wrapper` refusal).
const NOTHING_PROVES_THIS_PROGRAM_MADE_IT: &str =
    "nothing records that this program made it, so the files Git ignores in it may be yours";

/// What:
///  The bytes of the record this program writes for `worktree`,
///  made by the writer in a fixture of its own.
/// Why:
///   A control that planted a record by hand would assert on a text it wrote itself,
///  and a record's grammar belongs to the program:
///  this is the text the writer makes for those three facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = theRecordTheProgramWrites('a-name', worktree, why); // Buffer
/// ```
fn the_record_the_program_writes(
    name: &str,
    worktree: &Path,
    why: &str,
) -> Vec<u8> {
    let root: PathBuf = fixture(name);
    record_kept_worktree(root.as_path(), worktree, BRANCH, why)
        .expect("the record of a worktree a removal kept");
    let written: PathBuf = kept_notice_directory(root.as_path()).join(record_name(worktree));
    let text: Vec<u8> = std::fs::read(written.as_path()).expect("the record's own bytes");
    remove(root.as_path());
    return text;
}

/// What:
///  Make the publish that runs next on this thread meet `seam` between its staging file and the publish.
/// Why:
///  The records' publish is exclusive,
///  so the one seam another writer's record can appear in is the one between the staging file and the publish
///  (`private_storage`'s `AFTER_THE_STAGING_FILE_IS_WRITTEN`),
///  which the next writer meets as the very `File exists` this program reports,
///  and the same seam is where a disk that is full ends a write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterTheStagingFileIsWritten = seam;
/// ```
fn arm_the_seam(seam: impl Fn() -> std::io::Result<()> + 'static) {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(seam));
    });
}

/// Take the seam above away again,
/// so no later write of this thread meets it.
fn take_the_seam_away() {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = None;
    });
}

/// What:
///  A kept worktree is named with its path,
///  its branch and its reason,
///  and a second command finds nothing.
/// Why:
///  The person has to be able to act on the line,
///  and a record that was shown once must not come back on every command.
#[test]
fn a_kept_worktree_is_named_once_with_its_path_its_branch_and_its_reason() {
    let root: PathBuf = fixture("kept-notice-once");
    let worktree: PathBuf = root.join("topic");
    record_kept_worktree(
        root.as_path(),
        worktree.as_path(),
        "refs/heads/topic",
        "another worktree this repository registers is inside it (`/x`)",
    )
    .expect("the record of a worktree a removal kept");
    let texts: Vec<String> = shown(root.as_path());
    assert_eq!(texts.len(), 1, "one record, one line: {texts:?}");
    assert!(
        texts[0].contains(worktree.display().to_string().as_str()),
        "the line names the worktree: {texts:?}"
    );
    assert!(
        texts[0].contains("refs/heads/topic"),
        "the line names the branch: {texts:?}"
    );
    assert!(
        texts[0].contains("another worktree this repository registers is inside it"),
        "the line names the reason: {texts:?}"
    );
    assert!(
        texts[0].contains("git worktree remove"),
        "the line names the command that removes it: {texts:?}"
    );
    assert!(shown(root.as_path()).is_empty(), "a record is shown once");
    assert!(
        !kept_notice_directory(root.as_path())
            .join("kept-nothing.txt")
            .exists(),
        "no other record was written"
    );
}

/// What:
///  A record whose words could not be written goes back to its own name,
///  and the next command shows it.
/// Why:
///  A record removed before its words reach the person is gone with nothing shown,
///  and a closed terminal is not a reason to lose the statement.
///  This is the writer the notice is handed directly;
///  the stream every command uses answers the same way from the thread that writes it,
///  which the control below shows.
#[test]
fn a_record_whose_words_could_not_be_written_stays_for_the_next_command() {
    let root: PathBuf = fixture("kept-notice-unsaid");
    let worktree: PathBuf = root.join("topic");
    record_kept_worktree(
        root.as_path(),
        worktree.as_path(),
        "refs/heads/topic",
        "it is locked, and a lock is a promise to keep it",
    )
    .expect("the record of a worktree a removal kept");
    let notices: Vec<Notice> = kept_worktree_notices(root.as_path());
    assert_eq!(notices.len(), 1, "one record to show");
    let refused: std::io::Result<()> = notices[0]
        .show(&mut crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::fixture_notice_sinks::AStreamThatRefusesEveryByte);
    assert!(
        refused.is_err(),
        "a standard error that refuses the words says so"
    );
    let again: Vec<String> = shown(root.as_path());
    assert_eq!(
        again.len(),
        1,
        "the record is found by the next command: {again:?}"
    );
    assert!(
        again[0].contains("it is locked"),
        "and it still says why: {again:?}"
    );
}

/// What:
///  A file in the notice directory that this program did not write is neither shown nor removed.
/// Why:
///   The directory is one a person can see,
///  and printing another program's text as this program's sentence would be worse than silence,
///  while deleting it would be taking something of theirs.
#[test]
fn a_file_that_is_no_record_of_this_program_is_left_where_it_is() {
    let root: PathBuf = fixture("kept-notice-foreign");
    let directory: PathBuf = kept_notice_directory(root.as_path());
    std::fs::create_dir_all(directory.as_path()).expect("the notice directory");
    let foreign: PathBuf = directory.join("kept-foreign.txt");
    std::fs::write(foreign.as_path(), b"a note of another program\n")
        .expect("a file this program did not write");
    assert!(
        shown(root.as_path()).is_empty(),
        "nothing of another program's is shown as this one's line"
    );
    assert!(
        foreign.is_file(),
        "and nothing of it is removed: {}",
        foreign.display()
    );
}

/// A kept-notice record that is a named pipe says nothing and holds no command,
/// at the bound:
/// opening a named pipe for reading waits for a writer that may never come,
/// and every command of the repository shows these records (issue 6415).
#[test]
fn a_kept_notice_that_is_a_named_pipe_is_answered_at_once() {
    let root: PathBuf = fixture("kept-notice-named-pipe");
    let directory: PathBuf = kept_notice_directory(root.as_path());
    std::fs::create_dir_all(directory.as_path()).expect("the kept-notice folder");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        directory.join("kept-0123456789abcdef.txt").as_path(),
        0o600,
    )
    .expect("a named pipe where a notice goes");
    let inside: PathBuf = root.clone();
    let answered =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return shown(inside.as_path());
        });
    let Some(texts) = answered else {
        panic!("a kept notice that is a named pipe held the command")
    };
    assert!(texts.is_empty(), "a pipe is no notice");
    remove(root.as_path());
}

/// What:
///  A kept worktree's record whose line the thread that writes standard error could not put in the
///  stream stays for the next command.
/// Why:
///   The record is removed only once its line is known written,
///  and the write itself answers before the line is written:
///  the thread's answer is what tells the two apart
///  (`waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/standard_error_off_the_calling_thread.rs`).
///  The kept worktree stands until a person decides about it,
///  so a line nobody could read is the whole of what that decision has.
#[test]
fn a_record_whose_line_the_stream_could_not_take_stays_for_the_next_command() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_record_whose_line_the_stream_could_not_take_stays_for_the_next_command",
        || {
            let root: PathBuf = fixture("kept-notice-line-not-taken");
            let worktree: PathBuf = root.join("topic");
            record_kept_worktree(
                root.as_path(),
                worktree.as_path(),
                "refs/heads/topic",
                "it is locked, and a lock is a promise to keep it",
            )
            .expect("the record of a worktree a removal kept");
            let notices: Vec<Notice> = kept_worktree_notices(root.as_path());
            assert_eq!(notices.len(), 1, "one record to show");
            let mut notes =
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::fixture_notice_sinks::standard_error_whose_writer_refuses_every_line();
            let refused: std::io::Result<()> = notices[0].show(&mut notes);
            assert!(
                refused.is_err(),
                "the thread that writes standard error says the line did not reach the person"
            );
            let again: Vec<String> = shown(root.as_path());
            assert_eq!(
                again.len(),
                1,
                "the record is found by the next command: {again:?}"
            );
            assert!(
                again[0].contains("it is locked"),
                "and it still says why: {again:?}"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  A removal of a worktree whose record already says what it would say finishes,
///  and the record that stands is the one a person has not read yet.
/// Why:
///  The same worktree is handed over on every merge whose branch landed,
///  and the service keeps it again with the same words:
///  one fact stated twice is one statement,
///  and a write over it would replace a record nobody has read
///  (issue 6686:
///  a removal stopped over the `File exists` an existing record answered the publish with).
#[test]
fn a_record_that_already_says_what_this_removal_would_say_is_left_as_it_is() {
    let root: PathBuf = fixture("kept-notice-same-words");
    let worktree: PathBuf = root.join("topic");
    record_kept_worktree(root.as_path(), worktree.as_path(), BRANCH, A_LOCK_KEEPS_IT)
        .expect("the record of a worktree a removal kept");
    let written: PathBuf =
        kept_notice_directory(root.as_path()).join(record_name(worktree.as_path()));
    // A second name of the record: the object that stands there now stays reachable, so a write over it makes a second
    //  object rather than handing the same number out again.
    let also_named: PathBuf = root.join("the-record-as-it-was");
    std::fs::hard_link(written.as_path(), also_named.as_path())
        .expect("a second name for the record");
    record_kept_worktree(root.as_path(), worktree.as_path(), BRANCH, A_LOCK_KEEPS_IT)
        .expect("the same three facts twice are one record already written");
    assert!(
        the_same_object(written.as_path(), also_named.as_path()),
        "the record that already said it was not written over: {}",
        written.display()
    );
    let texts: Vec<String> = shown(root.as_path());
    assert_eq!(texts.len(), 1, "one record, one line: {texts:?}");
    assert!(
        texts[0].contains(A_LOCK_KEEPS_IT),
        "and it says why: {texts:?}"
    );
    remove(root.as_path());
}

/// What:
///  A record that says something else is refused with both statements,
///  and the record that stands is untouched.
/// Why:
///  The words a person has not read yet are the whole of what a decision about that worktree rests on,
///  so a removal whose reason changed says both rather than replacing them,
///  and the caller's line names why nothing was written.
#[test]
fn a_record_that_says_something_else_is_refused_and_both_statements_are_named() {
    let root: PathBuf = fixture("kept-notice-other-words");
    let worktree: PathBuf = root.join("topic");
    record_kept_worktree(root.as_path(), worktree.as_path(), BRANCH, A_LOCK_KEEPS_IT)
        .expect("the record of a worktree a removal kept");
    let written: PathBuf =
        kept_notice_directory(root.as_path()).join(record_name(worktree.as_path()));
    let before: Vec<u8> = std::fs::read(written.as_path()).expect("the record's bytes");
    let refused: String = record_kept_worktree(
        root.as_path(),
        worktree.as_path(),
        BRANCH,
        NOTHING_PROVES_THIS_PROGRAM_MADE_IT,
    )
    .expect_err("a record that says something else is not written over");
    assert!(
        refused.contains(A_LOCK_KEEPS_IT),
        "the refusal names the record that stands: {refused}"
    );
    assert!(
        refused.contains(NOTHING_PROVES_THIS_PROGRAM_MADE_IT),
        "and the words this removal would have recorded: {refused}"
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("the record's bytes"),
        before,
        "the record that was there is unchanged"
    );
    remove(root.as_path());
}

/// What:
///  A record another writer published while this one was staging is read,
///  and the same words twice are one statement.
/// Why:
///  This is the failure the report of 2026-11-28 met:
///  a removal whose record already exists stopped with `File exists (os error 17)` and left the worktree in place,
///  although the statement it could not write was the one already standing there.
#[test]
fn a_record_another_writer_published_meanwhile_is_read_rather_than_fought_with() {
    let worktree: PathBuf = fixture("kept-notice-during-write").join("topic");
    let theirs: Vec<u8> = the_record_the_program_writes(
        "kept-notice-during-write-before",
        worktree.as_path(),
        A_LOCK_KEEPS_IT,
    );
    let landing: PathBuf = fixture("kept-notice-during-write-landing");
    let landed: PathBuf =
        kept_notice_directory(landing.as_path()).join(record_name(worktree.as_path()));
    let at: PathBuf = landed.clone();
    let found: Vec<u8> = theirs.clone();
    arm_the_seam(move || {
        std::fs::write(at.as_path(), found.as_slice())?;
        return Ok(());
    });
    let answered: Result<(), String> = record_kept_worktree(
        landing.as_path(),
        worktree.as_path(),
        BRANCH,
        A_LOCK_KEEPS_IT,
    );
    take_the_seam_away();
    answered.expect("a record that says what this one would say is the statement already made");
    assert_eq!(
        std::fs::read(landed.as_path()).expect("the record the other writer made"),
        theirs,
        "the words that stand are the other writer's own, written whole"
    );
    remove(landing.as_path());
}

/// What:
///  A record another writer published meanwhile with other words is refused,
///  and the refusal names both.
/// Why:
///  The two statements are about one worktree and say different things,
///  so neither may go unread:
///  the record that stands is left as it is and the caller reads why nothing was written.
#[test]
fn a_record_another_writer_published_meanwhile_with_other_words_is_refused_and_both_are_named() {
    let worktree: PathBuf = fixture("kept-notice-during-write-other").join("topic");
    let theirs: Vec<u8> = the_record_the_program_writes(
        "kept-notice-during-write-other-before",
        worktree.as_path(),
        NOTHING_PROVES_THIS_PROGRAM_MADE_IT,
    );
    let landing: PathBuf = fixture("kept-notice-during-write-other-landing");
    let landed: PathBuf =
        kept_notice_directory(landing.as_path()).join(record_name(worktree.as_path()));
    let at: PathBuf = landed.clone();
    let found: Vec<u8> = theirs.clone();
    arm_the_seam(move || {
        std::fs::write(at.as_path(), found.as_slice())?;
        return Ok(());
    });
    let answered: Result<(), String> = record_kept_worktree(
        landing.as_path(),
        worktree.as_path(),
        BRANCH,
        A_LOCK_KEEPS_IT,
    );
    take_the_seam_away();
    let refused: String =
        answered.expect_err("a record that says something else is not written over");
    assert!(
        refused.contains(NOTHING_PROVES_THIS_PROGRAM_MADE_IT),
        "the refusal names the record that stands: {refused}"
    );
    assert!(
        refused.contains(A_LOCK_KEEPS_IT),
        "and the words this removal would have recorded: {refused}"
    );
    assert_eq!(
        std::fs::read(landed.as_path()).expect("the record the other writer made"),
        theirs,
        "the record that stands is unchanged"
    );
    remove(landing.as_path());
}

/// What:
///  A file another program left at the record's name is neither written over nor removed,
///  and the refusal names it and the words this removal would have written.
/// Why:
///  The name is in a folder a person can see,
///  and a write that replaced whatever stood there would destroy a statement that is not this program's.
#[test]
fn a_file_that_is_no_record_of_this_program_is_not_written_over() {
    let root: PathBuf = fixture("kept-notice-foreign-at-the-name");
    let worktree: PathBuf = root.join("topic");
    let directory: PathBuf = kept_notice_directory(root.as_path());
    std::fs::create_dir_all(directory.as_path()).expect("the notice folder");
    let written: PathBuf = directory.join(record_name(worktree.as_path()));
    std::fs::write(written.as_path(), b"a note of another program\n")
        .expect("a file of another program's");
    let refused: String =
        record_kept_worktree(root.as_path(), worktree.as_path(), BRANCH, A_LOCK_KEEPS_IT)
            .expect_err("a file that is no record of this program's is not written over");
    assert!(
        refused.contains(written.display().to_string().as_str()),
        "the refusal names the file that stands there: {refused}"
    );
    assert!(
        refused.contains(A_LOCK_KEEPS_IT),
        "and the words this removal would have recorded: {refused}"
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("the file of another program's"),
        b"a note of another program\n",
        "and nothing of it is removed"
    );
    remove(root.as_path());
}

/// What:
///  A record's name that cannot be read as a record is left as it is,
///  and the refusal names it and the words this removal would have written.
/// Why:
///  Opening a named pipe for reading waits for a writer that may never come,
///  so the look a refused write makes has to answer at once (issue 6415),
///  and a name it cannot read is a name it does not write over.
#[test]
fn a_name_that_cannot_be_read_as_a_record_is_left_as_it_is() {
    let root: PathBuf = fixture("kept-notice-unreadable-at-the-name");
    let worktree: PathBuf = root.join("topic");
    let directory: PathBuf = kept_notice_directory(root.as_path());
    std::fs::create_dir_all(directory.as_path()).expect("the notice folder");
    let written: PathBuf = directory.join(record_name(worktree.as_path()));
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        written.as_path(),
        0o600,
    )
    .expect("a named pipe where a notice goes");
    let inside: PathBuf = worktree.clone();
    let refused: String =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return record_kept_worktree(root.as_path(), inside.as_path(), BRANCH, A_LOCK_KEEPS_IT);
        })
        .expect("a name that cannot be read answers at once")
        .expect_err("a name that cannot be read as a record is not written over");
    assert!(
        refused.contains(written.display().to_string().as_str()),
        "the refusal names what stands there: {refused}"
    );
    assert!(
        refused.contains(A_LOCK_KEEPS_IT),
        "and the words this removal would have recorded: {refused}"
    );
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(written.as_path()).is_err(),
        "the pipe is still a pipe, and nothing was written at its name"
    );
}

/// What:
///  A write that fails for a reason other than a name already taken says what the system said.
/// Why:
///  A full disk is the write that leaves no record at all,
///  and the words the system answers are what tells a caller that,
///  apart from a record that already stands at the name.
#[test]
fn a_write_that_fails_for_another_reason_says_what_the_system_said() {
    let root: PathBuf = fixture("kept-notice-write-refused");
    let worktree: PathBuf = root.join("topic");
    arm_the_seam(|| {
        return Err(std::io::Error::other("the disk filled"));
    });
    let answered: Result<(), String> =
        record_kept_worktree(root.as_path(), worktree.as_path(), BRANCH, A_LOCK_KEEPS_IT);
    take_the_seam_away();
    let refused: String = answered.expect_err("a write that failed is no record written");
    assert!(
        refused.contains("the disk filled"),
        "the refusal says what the system answered: {refused}"
    );
    assert!(
        !kept_notice_directory(root.as_path())
            .join(record_name(worktree.as_path()))
            .exists(),
        "and no record stands at the name"
    );
    remove(root.as_path());
}
