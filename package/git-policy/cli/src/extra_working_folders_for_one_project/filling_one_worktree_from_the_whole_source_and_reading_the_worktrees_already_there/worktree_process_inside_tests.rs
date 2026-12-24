//! What:
//!  Controls for the read that says whether a process works inside a folder.
//! Why:
//!   A worktree a person is working in must never be the one an automatic removal takes,
//!  and the answer comes from the process table,
//!  which a control can write itself instead of waiting for a real process.
//!  A process that hides its working folder keeps nothing by itself,
//!  and a path its readable command line names in the worktree is evidence that it works there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(processWorkingInside(worktree, table)).toBe(pid);
//! ```

use super::{
    a_command_line_word_names_path_in,
    a_readable_path_inside,
    command_line_names_path_in,
    holds_a_file_open_inside,
    path_from_word_starts_with,
    process_working_inside as process_working_inside_result,
    process_working_inside_from,
    working_folder_of,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingFolder;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingProcess;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingProcesses;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_programs_a_message_names::SHARED_PROGRAMS_NAMED;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// What:
///  The answer for a readable process table,
///  unwrapped to the processes it found.
/// Why:
///  Most controls write a table that can be listed and ask which process keeps the worktree;
///  the controls of a table that cannot be listed call the result-returning function directly.
fn process_working_inside(
    root: &Path,
    git_dir: &Path,
    proc_root: &Path,
) -> Option<WorkingProcesses> {
    return process_working_inside_result(root, git_dir, proc_root)
        .expect("the process table can be listed");
}

/// What:
///  A folder to stand in for one worktree,
///  and its own Git directory inside it.
/// Why:
///  Every control compares paths against one real directory,
///  so its entries and its Git directory are real paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [worktree, gitDir] = aWorktreeAndItsGitDir('one');
/// ```
fn a_worktree_and_its_git_dir(name: &str) -> (PathBuf, PathBuf) {
    let worktree: PathBuf = fixture(format!("process-inside-{name}").as_str());
    let git_dir: PathBuf = worktree.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's Git directory");
    return (worktree, git_dir);
}

/// What:
///  An injected process table with no entries yet.
/// Why:
///  A control writes the entries it needs into the table it owns,
///  never the machine's own table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = anEmptyProcessTable('one');
/// ```
fn an_empty_process_table(name: &str) -> PathBuf {
    let table: PathBuf = fixture(format!("process-table-{name}").as_str()).join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an injected process table");
    return table;
}

/// What:
///  An entry in an injected table whose working folder the kernel refuses to show.
/// Why:
///  A regular file at the `cwd` name cannot be read as a link,
///  and its error is not `NotFound`,
///  which is the shape a hidden process's entry has when its working folder is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = a_hidden_process_entry(table, 4242);
/// ```
fn a_hidden_process_entry(
    table: &Path,
    pid: u32,
) -> PathBuf {
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::write(entry.join("cwd").as_path(), b"refused").expect("a refused working folder");
    return entry;
}

/// What:
///  An entry in an injected table whose working folder is `working`,
///  which is readable.
/// Why:
///  A symlink is the kernel's own answer for a readable working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = a_process_entry_working_in(table, 4242, worktree);
/// ```
fn a_process_entry_working_in(
    table: &Path,
    pid: u32,
    working: &Path,
) -> PathBuf {
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::os::unix::fs::symlink(working, entry.join("cwd"))
        .expect("the working folder of the process");
    return entry;
}

/// What:
///  One process record a control writes itself,
///  with no program name.
/// Why:
///  The words name a process only by its number,
///  because no name or kind decides the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aProcess(4242, 'inside')
/// ```
fn a_process(
    pid: u32,
    folder: WorkingFolder,
) -> WorkingProcess {
    return WorkingProcess {
        pid,
        folder,
    };
}

/// What:
///  An answer a control writes itself for the processes it expects the read to have found.
/// Why:
///  Several controls compare the words for a whole answer with what they expect.
impl WorkingProcesses {
    /// What:
    ///  The answer for one process.
    /// Why:
    ///  Most controls write a table with one entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// WorkingProcesses.named(4242, 'inside')
    /// ```
    fn named(
        pid: u32,
        folder: WorkingFolder,
    ) -> WorkingProcesses {
        return WorkingProcesses::named_each(vec![a_process(pid, folder)]);
    }

    /// What:
    ///  The answer for the processes a control names itself.
    /// Why:
    ///  A control of the walk that gathers every process writes several,
    ///  and the answer keeps their order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// WorkingProcesses.namedEach([aProcess(1, 'inside'), aProcess(2, 'open-file')])
    /// ```
    fn named_each(processes: Vec<WorkingProcess>) -> WorkingProcesses {
        return WorkingProcesses {
            processes,
        };
    }
}

/// What:
///  The raw bytes of one command line word,
///  as the kernel writes them.
/// Why:
///  A command line is bytes split at NUL,
///  and a control writes the exact bytes the read must parse.
fn word_bytes(word: &str) -> Vec<u8> {
    return OsStr::new(word).as_bytes().to_vec();
}

/// Whether the reason names the process number `pid` as a whole number.
/// Why:
///  A reason lists numbers with commas or "and",
/// so a trailing space is not always there,
///  and `process 1` must not match inside `process 11`.
fn names_process(
    why: &str,
    pid: u32,
) -> bool {
    let needle: String = format!("process {pid}");
    let bytes: &[u8] = why.as_bytes();
    let mut start: usize = 0;
    while let Some(offset) = why[start..].find(needle.as_str()) {
        let after: usize = start + offset + needle.len();
        if after >= bytes.len() || !bytes[after].is_ascii_digit() {
            return true;
        }
        start = after;
    }
    return false;
}

#[test]
fn a_process_working_in_the_folder_is_named_by_its_id() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("inside");
    let table: PathBuf = an_empty_process_table("inside");
    let _entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, worktree.as_path());
    let found: WorkingProcesses =
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect("a readable process working in the worktree keeps it");
    assert_eq!(found, WorkingProcesses::named(4242, WorkingFolder::Inside));
}

#[test]
fn a_process_in_a_folder_below_the_worktree_counts() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("below");
    let below: PathBuf = worktree.join("a/folder");
    std::fs::create_dir_all(below.as_path()).expect("a folder below the worktree");
    let table: PathBuf = an_empty_process_table("below");
    let _entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, below.as_path());
    let found: WorkingProcesses =
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect("a process below the worktree keeps it");
    assert_eq!(found, WorkingProcesses::named(4242, WorkingFolder::Inside));
}

#[test]
fn a_process_working_elsewhere_does_not_count() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("elsewhere");
    let elsewhere: PathBuf = fixture("process-inside-elsewhere-folder");
    std::fs::create_dir_all(elsewhere.as_path()).expect("a folder elsewhere");
    let table: PathBuf = an_empty_process_table("elsewhere");
    let _entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, elsewhere.as_path());
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None
    );
}

#[test]
fn a_process_that_ended_while_it_was_read_does_not_count() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("ended");
    let table: PathBuf = an_empty_process_table("ended");
    std::fs::create_dir_all(table.join("4242").as_path()).expect("an entry with no cwd");
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None
    );
}

#[test]
fn a_hundred_hidden_processes_keep_nothing() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("hidden");
    let table: PathBuf = an_empty_process_table("hidden");
    for number in 0..100u32 {
        let _entry: PathBuf = a_hidden_process_entry(table.as_path(), 3000 + number);
    }
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None,
        "a hidden process keeps nothing by itself, however many there are"
    );
}

#[test]
fn a_hidden_process_whose_command_line_names_a_path_in_the_worktree_keeps_it() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("command-line");
    let named_file: PathBuf = worktree.join("src/lib.rs");
    let table: PathBuf = an_empty_process_table("command-line");
    let entry: PathBuf = a_hidden_process_entry(table.as_path(), 4242);
    let mut line: Vec<u8> = Vec::new();
    line.extend_from_slice(b"a-tool\\0--file=");
    line.extend_from_slice(OsStr::new(named_file.as_path()).as_bytes());
    line.push(0);
    std::fs::write(entry.join("cmdline").as_path(), line).expect("the readable command line");
    let found: WorkingProcesses =
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect("a path named by a hidden process's command line keeps it");
    assert_eq!(
        found,
        WorkingProcesses::named(4242, WorkingFolder::CommandLine)
    );
}

#[test]
fn a_hidden_process_whose_command_line_names_a_sibling_is_no_evidence() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("sibling");
    let sibling: PathBuf = fixture("process-inside-sibling-other");
    let table: PathBuf = an_empty_process_table("sibling");
    let entry: PathBuf = a_hidden_process_entry(table.as_path(), 4242);
    let mut line: Vec<u8> = Vec::new();
    line.extend_from_slice(OsStr::new(sibling.as_path()).as_bytes());
    line.push(0);
    std::fs::write(entry.join("cmdline").as_path(), line).expect("the readable command line");
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None
    );
    assert!(
        path_from_word_starts_with(
            word_bytes(sibling.to_string_lossy().as_ref()).as_slice(),
            worktree.as_path()
        ) == false
    );
}

#[test]
fn a_readable_root_or_program_inside_the_worktree_keeps_it() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("root-exe");
    let table: PathBuf = an_empty_process_table("root-exe");
    let entry: PathBuf = a_hidden_process_entry(table.as_path(), 4242);
    std::os::unix::fs::symlink(worktree.as_path(), entry.join("root"))
        .expect("a readable root inside the worktree");
    assert!(a_readable_path_inside(entry.as_path(), worktree.as_path()));
    let found: WorkingProcesses =
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect("a readable root inside keeps it");
    assert_eq!(found, WorkingProcesses::named(4242, WorkingFolder::Inside));
}

#[test]
fn a_process_holding_a_file_inside_keeps_the_worktree_though_its_folder_is_elsewhere() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("open-file");
    let elsewhere: PathBuf = fixture("process-inside-open-elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("a folder elsewhere");
    let table: PathBuf = an_empty_process_table("open-file");
    let entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, elsewhere.as_path());
    let descriptors: PathBuf = entry.join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("a descriptor table");
    let named_file: PathBuf = worktree.join("read-me.txt");
    std::fs::write(named_file.as_path(), b"content").expect("a file in the worktree");
    std::os::unix::fs::symlink(named_file.as_path(), descriptors.join("7"))
        .expect("an open descriptor into the worktree");
    assert!(holds_a_file_open_inside(
        entry.as_path(),
        worktree.as_path(),
        git_dir.as_path()
    ));
    let found: WorkingProcesses =
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect("a descriptor into the worktree keeps it");
    assert_eq!(
        found,
        WorkingProcesses::named(4242, WorkingFolder::OpenFile)
    );
}

#[test]
fn a_descriptor_into_the_worktrees_own_git_directory_does_not_count() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("git-dir");
    let elsewhere: PathBuf = fixture("process-inside-git-elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("a folder elsewhere");
    let table: PathBuf = an_empty_process_table("git-dir");
    let entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, elsewhere.as_path());
    let descriptors: PathBuf = entry.join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("a descriptor table");
    let git_file: PathBuf = git_dir.join("index");
    std::fs::write(git_file.as_path(), b"index").expect("a file in the Git directory");
    std::os::unix::fs::symlink(git_file.as_path(), descriptors.join("7"))
        .expect("a descriptor into the Git directory");
    assert!(!holds_a_file_open_inside(
        entry.as_path(),
        worktree.as_path(),
        git_dir.as_path()
    ));
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None
    );
}

#[test]
fn a_descriptor_whose_file_is_already_unlinked_counts() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("deleted-suffix");
    let elsewhere: PathBuf = fixture("process-inside-deleted-elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("a folder elsewhere");
    let table: PathBuf = an_empty_process_table("deleted-suffix");
    let entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, elsewhere.as_path());
    let descriptors: PathBuf = entry.join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("a descriptor table");
    let named_file: PathBuf = worktree.join("gone.txt");
    std::fs::write(named_file.as_path(), b"gone").expect("a file in the worktree");
    let deleted: String = format!("{} (deleted)", named_file.display());
    std::os::unix::fs::symlink(deleted.as_str(), descriptors.join("7"))
        .expect("a descriptor whose file is already unlinked");
    assert!(holds_a_file_open_inside(
        entry.as_path(),
        worktree.as_path(),
        git_dir.as_path()
    ));
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        Some(WorkingProcesses::named(4242, WorkingFolder::OpenFile))
    );
}

#[test]
fn a_descriptor_table_that_cannot_be_read_is_no_evidence() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("fd-refused");
    let table: PathBuf = an_empty_process_table("fd-refused");
    let entry: PathBuf = a_hidden_process_entry(table.as_path(), 4242);
    std::fs::write(entry.join("fd").as_path(), b"not a directory")
        .expect("a refused descriptor table");
    assert!(!holds_a_file_open_inside(
        entry.as_path(),
        worktree.as_path(),
        git_dir.as_path()
    ));
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None
    );
}

#[test]
fn command_line_words_match_a_path_or_an_option_value_only() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("words");
    let inside: PathBuf = worktree.join("a.txt");
    let sibling: PathBuf = fixture("process-inside-words-other");
    let inside_word: Vec<u8> = OsStr::new(inside.as_path()).as_bytes().to_vec();
    let option_word: Vec<u8> = {
        let mut bytes: Vec<u8> = b"--file=".to_vec();
        bytes.extend_from_slice(inside_word.as_slice());
        bytes
    };
    let sibling_word: Vec<u8> = OsStr::new(sibling.as_path()).as_bytes().to_vec();
    assert!(a_command_line_word_names_path_in(
        inside_word.as_slice(),
        worktree.as_path()
    ));
    assert!(a_command_line_word_names_path_in(
        option_word.as_slice(),
        worktree.as_path()
    ));
    assert!(!a_command_line_word_names_path_in(
        sibling_word.as_slice(),
        worktree.as_path()
    ));
    assert!(!a_command_line_word_names_path_in(
        b"--file=".as_slice(),
        worktree.as_path()
    ));
    assert!(!a_command_line_word_names_path_in(
        b"plain".as_slice(),
        worktree.as_path()
    ));
    let empty: Vec<u8> = Vec::new();
    assert!(!a_command_line_word_names_path_in(
        empty.as_slice(),
        worktree.as_path()
    ));
    assert!(command_line_names_path_in(
        &{
            let table: PathBuf = an_empty_process_table("words-entry");
            let entry: PathBuf = a_hidden_process_entry(table.as_path(), 1);
            let mut line: Vec<u8> = option_word.clone();
            line.push(0);
            std::fs::write(entry.join("cmdline").as_path(), line).expect("a command line");
            entry
        },
        worktree.as_path()
    ));
    assert!(!git_dir.as_os_str().is_empty());
}

#[test]
fn an_unreadable_command_line_is_no_evidence() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("cmdline-refused");
    let table: PathBuf = an_empty_process_table("cmdline-refused");
    let entry: PathBuf = a_hidden_process_entry(table.as_path(), 4242);
    std::fs::create_dir_all(entry.join("cmdline").as_path()).expect("a refused command line");
    assert!(!command_line_names_path_in(
        entry.as_path(),
        worktree.as_path()
    ));
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path()),
        None
    );
}

#[test]
fn working_folder_of_checks_cwd_before_other_evidence() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("order");
    let table: PathBuf = an_empty_process_table("order");
    let entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, worktree.as_path());
    assert_eq!(
        working_folder_of(entry.as_path(), worktree.as_path(), git_dir.as_path()),
        Some(WorkingFolder::Inside)
    );
    let elsewhere: PathBuf = fixture("process-inside-order-elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("a folder elsewhere");
    let entry_elsewhere: PathBuf =
        a_process_entry_working_in(table.as_path(), 4243, elsewhere.as_path());
    assert_eq!(
        working_folder_of(
            entry_elsewhere.as_path(),
            worktree.as_path(),
            git_dir.as_path()
        ),
        None
    );
}

#[test]
fn a_reason_for_each_kind_names_the_process_and_gives_one_ps_command() {
    let inside: String = WorkingProcesses::named(1000, WorkingFolder::Inside).why();
    assert!(inside.contains("process 1000 is working in it"), "{inside}");
    assert!(
        inside.contains("`ps --pid 1000 --format lstart=,args=`"),
        "{inside}"
    );
    let open: String = WorkingProcesses::named(1000, WorkingFolder::OpenFile).why();
    assert!(
        open.contains("process 1000 has a file open in it"),
        "{open}"
    );
    assert!(open.contains("its working folder is elsewhere"), "{open}");
    let line: String = WorkingProcesses::named(1000, WorkingFolder::CommandLine).why();
    assert!(
        line.contains("process 1000 names a path in it on its command line"),
        "{line}"
    );
    assert!(
        line.contains("`ps --pid 1000 --format lstart=,args=`"),
        "{line}"
    );
}

#[test]
fn a_reason_for_this_command_alone_names_it_as_this_command() {
    let why: String = WorkingProcesses::named(std::process::id(), WorkingFolder::Inside).why();
    assert!(why.contains("this command is working in it"), "{why}");
    assert!(
        why.contains("because it was started in that folder"),
        "{why}"
    );
    assert!(why.contains("`ps --pid "), "{why}");
}

#[test]
fn a_reason_for_several_processes_uses_the_plural_words() {
    let why: String = WorkingProcesses::named_each(vec![
        a_process(1000, WorkingFolder::Inside),
        a_process(1001, WorkingFolder::Inside),
    ])
    .why();
    assert!(
        why.contains("process 1000 and process 1001 are working in it"),
        "{why}"
    );
    assert!(
        why.contains("shows their programs and when they started"),
        "{why}"
    );
    let open: String = WorkingProcesses::named_each(vec![
        a_process(1000, WorkingFolder::OpenFile),
        a_process(1001, WorkingFolder::OpenFile),
    ])
    .why();
    assert!(open.contains("have a file open in it"), "{open}");
    assert!(
        open.contains("their working folders are elsewhere"),
        "{open}"
    );
    let line: String = WorkingProcesses::named_each(vec![
        a_process(1000, WorkingFolder::CommandLine),
        a_process(1001, WorkingFolder::CommandLine),
    ])
    .why();
    assert!(
        line.contains("name a path in it on their command lines"),
        "{line}"
    );
}

#[test]
fn a_reason_names_at_most_the_bound_and_counts_the_rest() {
    let count: usize = 100;
    let processes: Vec<WorkingProcess> = (0..count)
        .map(|number| {
            return a_process(
                1000 + u32::try_from(number).expect("a small test number"),
                WorkingFolder::CommandLine,
            );
        })
        .collect();
    let answer: WorkingProcesses = WorkingProcesses::named_each(processes);
    let why: String = answer.why();
    for number in 0..SHARED_PROGRAMS_NAMED {
        let pid: u32 = 1000 + u32::try_from(number).expect("a small test number");
        assert!(names_process(&why, pid), "process {pid} is named: {why}");
    }
    let omitted: usize = count - SHARED_PROGRAMS_NAMED;
    assert!(
        why.contains(format!(", and {omitted} more").as_str()),
        "{why}"
    );
    assert_eq!(why.matches("`ps --pid ").count(), 1, "{why}");
    assert!(
        why.chars().count() <= 80 * 24,
        "the reason fits one screen: {}",
        why.chars().count()
    );
    let complete: String = answer.all_named();
    assert!(names_process(&complete, 1099), "{complete}");
    assert_eq!(complete.matches("process 1099").count(), 1, "{complete}");
    assert!(!why.contains("1099"), "a notice names the bound alone: {why}");
    // What: the words of a typed refusal about the same hundred processes.
    // Why:  its command takes every number, and only that list may grow with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const typed = answer.whyWithEveryNumber();
    // ```
    let typed: String = answer.why_with_every_number();
    let numbers: Vec<String> = (1000..1100).map(|pid: u32| return pid.to_string()).collect();
    let every: String = numbers.join(",");
    let named: String = numbers[..SHARED_PROGRAMS_NAMED].join(",");
    assert_eq!(
        typed,
        why.replace(
            format!("ps --pid {named} ").as_str(),
            format!("ps --pid {every} ").as_str()
        ),
        "the sentences are the notice's and only the command differs"
    );
}

#[test]
fn a_reason_names_the_kinds_it_knows_most_about_first() {
    let answer: WorkingProcesses = WorkingProcesses::named_each(vec![
        a_process(12, WorkingFolder::CommandLine),
        a_process(11, WorkingFolder::CommandLine),
        a_process(6, WorkingFolder::OpenFile),
        a_process(5, WorkingFolder::OpenFile),
        a_process(1, WorkingFolder::Inside),
        a_process(2, WorkingFolder::Inside),
        a_process(3, WorkingFolder::Inside),
    ]);
    let why: String = answer.why();
    for pid in [1, 2, 3, 5, 6] {
        assert!(names_process(&why, pid), "process {pid} is named: {why}");
    }
    assert!(
        !names_process(&why, 11),
        "process 11 is counted, not named: {why}"
    );
    assert!(
        !names_process(&why, 12),
        "process 12 is counted, not named: {why}"
    );
    assert!(why.contains("2 other programs"), "{why}");
    // What: the words of a typed refusal, where the last kind has nobody named.
    // Why:  its processes are counted in the sentence, and the person still needs their numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.whyWithEveryNumber()).toContain('2 other programs name a path in it on their command lines; `ps --pid 12,11 ');
    // ```
    let typed: String = answer.why_with_every_number();
    assert!(
        typed.contains("2 other programs name a path in it on their command lines; `ps --pid 12,11 --format lstart=,args=`"),
        "{typed}"
    );
    assert!(
        why.find("working in it").expect("inside sentence")
            < why.find("file open in it").expect("open sentence")
    );
    assert!(
        why.find("file open in it").expect("open sentence")
            < why.find("command line").expect("line sentence")
    );
}

#[test]
fn a_kind_with_no_name_left_still_counts_its_others() {
    let answer: WorkingProcesses = WorkingProcesses::named_each(vec![
        a_process(1000, WorkingFolder::Inside),
        a_process(1001, WorkingFolder::Inside),
        a_process(1002, WorkingFolder::Inside),
        a_process(1003, WorkingFolder::Inside),
        a_process(1004, WorkingFolder::Inside),
        a_process(1005, WorkingFolder::OpenFile),
        a_process(1006, WorkingFolder::OpenFile),
    ]);
    let why: String = answer.why();
    assert!(
        why.contains("2 other programs have a file open in it"),
        "{why}"
    );
    assert!(!why.contains("process 1005"), "{why}");
}

#[test]
fn an_empty_table_answers_nothing_and_a_missing_one_is_an_error() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("empty");
    let table: PathBuf = an_empty_process_table("empty");
    assert_eq!(
        process_working_inside_result(worktree.as_path(), git_dir.as_path(), table.as_path()),
        Ok(None)
    );
    let missing: PathBuf = fixture("process-inside-missing-table").join("no-proc");
    let reason: String =
        process_working_inside_result(worktree.as_path(), git_dir.as_path(), missing.as_path())
            .expect_err("a table that cannot be listed is no reading");
    assert!(
        reason.contains("could not be listed")
            && reason.contains("nothing proves no process works there"),
        "{reason}"
    );
}

#[test]
fn a_process_table_that_cannot_be_listed_is_a_reading_that_keeps_the_worktree() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("table-not-a-directory");
    let table: PathBuf = fixture("process-inside-table-is-a-file").join("not-a-process-table");
    std::fs::write(table.as_path(), b"not a directory")
        .expect("a file where a process table belongs");
    let reason: String =
        process_working_inside_result(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect_err("a process table that cannot be listed is no reading");
    assert!(reason.contains("could not be listed"), "{reason}");
}

#[test]
fn a_listing_that_breaks_off_in_the_middle_is_no_partial_reading() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("listing-breaks-off");
    let table: PathBuf = an_empty_process_table("listing-breaks-off");
    let _entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, worktree.as_path());
    let entries = vec![
        Ok(table.join("4242")),
        Err(String::from(
            "the process table stopped being readable while it was listed",
        )),
    ];
    let reason: String =
        process_working_inside_from(
            worktree.as_path(),
            git_dir.as_path(),
            table.as_path(),
            std::process::id(),
            entries,
        )
            .expect_err("a listing that breaks off partway is no reading");
    assert!(reason.contains("stopped being readable"), "{reason}");
}

#[test]
fn a_table_ignores_entries_that_are_not_process_numbers() {
    let (worktree, git_dir) = a_worktree_and_its_git_dir("non-number");
    let table: PathBuf = an_empty_process_table("non-number");
    std::fs::create_dir_all(table.join("self").as_path()).expect("a non-numeric entry");
    std::fs::create_dir_all(table.join("misc").as_path()).expect("another non-numeric entry");
    let _entry: PathBuf = a_process_entry_working_in(table.as_path(), 4242, worktree.as_path());
    let found: WorkingProcesses =
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path())
            .expect("the numeric entry keeps it");
    assert_eq!(found, WorkingProcesses::named(4242, WorkingFolder::Inside));
}

/// What:
///  A process table whose one entry is the host's own answer about `pid`.
/// Why:
///  Only the host's own entry proves the kernel writes the links the walk reads on a person's machine.
fn a_table_whose_one_entry_is_the_hosts_own_answer_about(
    under: &Path,
    pid: u32,
) -> PathBuf {
    let table: PathBuf = under.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("a process table of this control's own");
    let host: PathBuf = Path::new("/proc").to_path_buf();
    std::os::unix::fs::symlink(host.join(pid.to_string()), table.join(pid.to_string()))
        .expect("the host's own entry for the helper");
    return table;
}

/// A shell child that opens `held` on descriptor 3 and writes `said` when it has it open.
fn start_a_holder(
    script: &str,
    held: &Path,
    said: &Path,
    elsewhere: &Path,
) -> Child {
    return spawn_owned(
        std::process::Command::new("sh")
            .args(["-c", script])
            .env("HELD", held)
            .env("SAID", said)
            .current_dir(elsewhere)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null()),
    )
    .expect("a helper holding a file in the folder");
}

fn a_table_with_two_processes(
    working: &Path,
    first: u32,
    second: u32,
) -> PathBuf {
    let table: PathBuf = an_empty_process_table(&format!("two-{first}-{second}"));
    let _first: PathBuf = a_process_entry_working_in(table.as_path(), first, working);
    let _second: PathBuf = a_process_entry_working_in(table.as_path(), second, working);
    return table;
}

fn the_numbers_the_listing_gives(table: &Path) -> Vec<u32> {
    return std::fs::read_dir(table)
        .expect("the table")
        .flatten()
        .filter_map(|entry| {
            return entry.file_name().to_string_lossy().parse::<u32>().ok();
        })
        .collect();
}

#[test]
fn this_command_working_in_the_folder_keeps_it() {
    let root: PathBuf = fixture("process-own");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let own: u32 = std::process::id();
    let table: PathBuf = an_empty_process_table("own");
    let _entry: PathBuf = a_process_entry_working_in(table.as_path(), own, worktree.as_path());
    let found: WorkingProcesses = process_working_inside(
        worktree.as_path(),
        worktree.join(".git").as_path(),
        table.as_path(),
    )
    .expect("the command itself works there");
    assert_eq!(found, WorkingProcesses::named(own, WorkingFolder::Inside));
    let why: String = found.why();
    assert!(
        why.contains("this command is working in it"),
        "the reason names this command: {why}"
    );
}

#[test]
fn a_real_process_in_a_real_folder_is_found_through_the_hosts_own_entry() {
    let root: PathBuf = fixture("process-real");
    let mut child: Child = spawn_owned(
        std::process::Command::new("sleep")
            .arg("120")
            .current_dir(root.as_path()),
    )
    .expect("a helper working in the folder");
    let table: PathBuf =
        a_table_whose_one_entry_is_the_hosts_own_answer_about(root.as_path(), child.id());
    let helper_pid: u32 = child.id();
    let found: Option<WorkingProcesses> =
        process_working_inside(root.as_path(), root.join(".git").as_path(), table.as_path());
    let _ended = child.kill();
    let _waited = wait_within(child, CHILD_TEST_DEADLINE);
    assert_eq!(
        found,
        Some(WorkingProcesses::named(helper_pid, WorkingFolder::Inside))
    );
}

#[test]
fn a_process_whose_folder_was_read_elsewhere_says_so_in_its_own_words() {
    let why: String = WorkingProcesses::named(4747, WorkingFolder::Inside).why();
    assert!(why.starts_with("process 4747 is working in it"), "{why}");
}

#[test]
fn a_real_process_holding_a_file_open_is_found_through_the_hosts_own_entry() {
    let root: PathBuf = fixture("process-real-open-file");
    let elsewhere: PathBuf = fixture("process-real-open-file-elsewhere");
    let held: PathBuf = root.join("held.txt");
    std::fs::write(held.as_path(), b"the file the helper holds\n")
        .expect("the file the helper holds open");
    let said: PathBuf = elsewhere.join("it-holds-the-file");
    let mut helper: Child = start_a_holder(
        "exec 3<\"$HELD\"; : > \"$SAID\"; read x",
        held.as_path(),
        said.as_path(),
        elsewhere.as_path(),
    );
    assert!(
        wait_until(&|| return said.exists()),
        "the helper says it holds the file"
    );
    let table: PathBuf =
        a_table_whose_one_entry_is_the_hosts_own_answer_about(root.as_path(), helper.id());
    let helper_pid: u32 = helper.id();
    let found: Option<WorkingProcesses> =
        process_working_inside(root.as_path(), root.join(".git").as_path(), table.as_path());
    let _ended = helper.kill();
    let _waited = wait_within(helper, CHILD_TEST_DEADLINE);
    assert_eq!(
        found,
        Some(WorkingProcesses::named(helper_pid, WorkingFolder::OpenFile))
    );
}

#[test]
fn a_walk_before_the_helper_opens_the_file_names_nothing_and_a_walk_after_it_names_the_helper() {
    let root: PathBuf = fixture("process-real-open-file-orders");
    let elsewhere: PathBuf = fixture("process-real-open-file-orders-elsewhere");
    let held: PathBuf = root.join("held.txt");
    std::fs::write(held.as_path(), b"the file the helper holds\n")
        .expect("the file the helper holds open");
    let said: PathBuf = elsewhere.join("it-holds-the-file");
    let mut helper: Child = start_a_holder(
        "read go || exit 1; exec 3<\"$HELD\"; : > \"$SAID\"; read x",
        held.as_path(),
        said.as_path(),
        elsewhere.as_path(),
    );
    let table: PathBuf =
        a_table_whose_one_entry_is_the_hosts_own_answer_about(root.as_path(), helper.id());
    let before: Option<WorkingProcesses> =
        process_working_inside(root.as_path(), root.join(".git").as_path(), table.as_path());
    assert!(
        !before.is_some(),
        "nothing names the helper before it opens the file"
    );
    {
        use std::io::Write as _;
        let go: &mut std::process::ChildStdin =
            helper.stdin.as_mut().expect("the helper's own input");
        go.write_all(b"go\n")
            .expect("the helper is told to open the file");
        go.flush().expect("the word reaches the helper");
    }
    assert!(
        wait_until(&|| return said.exists()),
        "the helper says it holds the file"
    );
    let helper_pid: u32 = helper.id();
    let after: Option<WorkingProcesses> =
        process_working_inside(root.as_path(), root.join(".git").as_path(), table.as_path());
    let _ended = helper.kill();
    let _waited = wait_within(helper, CHILD_TEST_DEADLINE);
    assert_eq!(
        after,
        Some(WorkingProcesses::named(helper_pid, WorkingFolder::OpenFile))
    );
}

#[test]
fn a_table_with_two_processes_is_answered_with_both_in_the_listings_order() {
    let root: PathBuf = fixture("process-two-inside");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder two processes work in");
    let table: PathBuf = a_table_with_two_processes(worktree.as_path(), 4242, 4343);
    let listed: Vec<u32> = the_numbers_the_listing_gives(table.as_path());
    let found: WorkingProcesses = process_working_inside(
        worktree.as_path(),
        worktree.join(".git").as_path(),
        table.as_path(),
    )
    .expect("both processes work inside the worktree");
    let answered: Vec<u32> = found.processes.iter().map(|one| return one.pid).collect();
    assert_eq!(answered, listed);
}

#[test]
fn a_word_without_nul_is_still_one_path_word() {
    let (worktree, _git_dir) = a_worktree_and_its_git_dir("single-word");
    let inside: PathBuf = worktree.join("single.txt");
    assert!(path_from_word_starts_with(
        OsStr::new(inside.as_path()).as_bytes(),
        worktree.as_path()
    ));
}
