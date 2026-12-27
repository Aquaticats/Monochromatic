//! What:
//! Controls for the stop a recovery makes of the scope unit an earlier run's open journal names.
//! Why:
//! The decision of 2026-11-30
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "What clears a scope a `cargo-shadow` run leaves")
//! says the recovery "finds the launcher recorded as gone and the scope empty",
//! and then runs the stop once.
//! Each control here makes those two facts true or false over a journal of its own,
//! with a stand-in handed in for the manager and the kernel's files written by the test,
//! and the last one makes the state for real,
//! with a scope of this test's own under this account's manager,
//! so the stand-ins are not the only thing the stop is shown against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('stop of an abandoned scope', () => { it('stops the unit once', ...) })
//! ```

/// Imports `std::fs` to write the journal's record and the stand-in programs.
use std::fs;
/// Imports `std::os::unix::ffi::OsStringExt` to build a directory name whose bytes are not text.
use std::os::unix::ffi::OsStringExt;
/// Imports `std::os::unix::fs::PermissionsExt` to make a stand-in executable.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `std::process::Command` to start a process whose id the journal records as gone,
/// and to ask the real manager about the unit of the last control.
use std::process::Command;
/// Imports `std::time::Duration` for the budget a control of the whole step waits out.
use std::time::Duration;
/// Imports `std::time::Instant` for the deadline a control hands the step.
use std::time::Instant;

/// Imports the entry point under test,
/// its two bounds,
/// and the test-only program override.
use super::{
    ABANDONED_SCOPE_STOP_BOUND,
    ABANDONED_SCOPE_TOTAL_BOUND,
    stop_abandoned_scopes,
    use_program_for_test,
};
/// Imports the wait and the planting helpers the controls of the delegated scope share.
use crate::cgroup_test_support::{
    delegated_route,
    plant_loaded_empty_scope,
    wait_up_to,
};
/// Imports the control group's record of a scope,
/// its two namespace reads and its view of a directory.
use crate::control_group::{
    Record,
    namespace_id,
    pid_namespace_id,
    process_start,
    view_of,
};
/// Imports the lockfile snapshot a planted journal is made of.
use crate::crates::LockSnapshot;
/// Imports the real recovery the last control runs.
use crate::journal::recover;
/// Imports the helper that plants the journal of a killed run.
use crate::journal_support::plant;
/// Imports a disposable directory.
use crate::test_scratch::scratch;

/// The crate root every journal of these controls uses.
const CRATE_DIR: &str = "package/s/one";

/// A repository whose journal this test plants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repository(): string
/// ```
fn repository() -> tempfile::TempDir {
    let root = scratch();
    fs::create_dir_all(root.path().join(CRATE_DIR)).expect("dir");
    fs::write(root.path().join(CRATE_DIR).join("Cargo.lock"), "original").expect("lock");
    return root;
}

/// What:
/// `fn snapshot() -> LockSnapshot` is the lockfile the planted journal holds,
/// which is the one the repository holds,
/// so a recovery that settles it changes nothing in the workspace.
/// Why:
/// The controls are about the stop,
/// and a journal whose lockfiles disagree with the live ones would make the recovery restore files it has no subject in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshot(): LockSnapshot
/// ```
fn snapshot() -> LockSnapshot {
    return LockSnapshot {
        crate_dir: CRATE_DIR.to_string(),
        source: "original".to_string(),
    };
}

/// What:
/// `fn journal_with_records(root: &Path, records: &str) -> PathBuf` plants the journal of a killed run whose `groups` file holds
/// `records`.
/// Why:
/// The stop reads the journal and nothing else,
/// so a control that hands in a record hands in the whole state it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function journalWithRecords(root: string, records: string): string
/// ```
fn journal_with_records(
    root: &Path,
    records: &str,
) -> PathBuf {
    let journal: PathBuf = plant(root, &[snapshot()], &[]);
    fs::write(journal.join("groups"), records).expect("write the records");
    return journal;
}

/// What:
/// `fn recording_systemctl(directory: &Path, answer: &str) -> (String, PathBuf)` writes a program that appends its arguments to a log
/// and then runs `answer` as shell words,
/// and answers the program's path and the log's.
/// Why:
/// The manager stands in,
/// so what the recovery asked is a line the test reads,
/// and this machine's manager is not asked to stop a unit a stand-in named.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordingSystemctl(dir: string, answer: string): [string, string]
/// ```
fn recording_systemctl(
    directory: &Path,
    answer: &str,
) -> (String, PathBuf) {
    let program: PathBuf = directory.join("recording-systemctl");
    let log: PathBuf = directory.join("systemctl-calls");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\n{answer}\n",
        log = log.display()
    );
    fs::write(&program, text).expect("write the stand-in");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return (program.display().to_string(), log);
}

/// What:
/// `fn the_deadline() -> Instant` is the moment a control's step must have stopped asking by,
/// the whole step's own budget from now.
/// Why:
/// The step takes the deadline as a value so every journal of one recovery spends one budget,
/// and a control that is not about the budget hands in the one the binary would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadline(): number { return performance.now() + ABANDONED_SCOPE_TOTAL_BOUND }
/// ```
fn the_deadline() -> Instant {
    return Instant::now() + ABANDONED_SCOPE_TOTAL_BOUND;
}

/// What:
/// `fn a_deadline_in(within: Duration) -> Instant` is the same deadline with a budget a control can wait out.
/// Why:
/// The budget decides how long the step may hold the workspace lock,
/// and a control of that has to reach its end in a test's own time rather than in ten seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aDeadlineIn(withinMs: number): number { return performance.now() + withinMs }
/// ```
fn a_deadline_in(within: Duration) -> Instant {
    return Instant::now() + within;
}

/// What:
/// `fn calls(log: &Path) -> Vec<String>` is what the stand-in logged,
/// one line per call.
/// Why:
/// An empty list is the claim that no question was asked,
/// and one line is the claim that the stop was asked once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function calls(log: string): string[]
/// ```
fn calls(log: &Path) -> Vec<String> {
    let text: String = fs::read_to_string(log).unwrap_or_default();
    return text
        .lines()
        .map(|line| {
            return line.to_string();
        })
        .collect();
}

/// What:
/// `fn a_scope_that_exists(directory: &Path, name: &str, populated: &str) -> PathBuf` is the parent directory of a scope and the scope's
/// own directory,
/// holding the one file the stop reads,
/// with the `populated` line the control names.
/// Why:
/// The stop reads the kernel's own `populated` line and whether the directory is there,
/// and a real scope always has a member,
/// so the states a kernel can present are made where nothing can change them between the reads.
/// The directory is made inside `directory`,
/// whose view the record carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScopeThatExists(dir: string, name: string, populated: string): string
/// ```
fn a_scope_that_exists(
    directory: &Path,
    name: &str,
    populated: &str,
) -> PathBuf {
    let path: PathBuf = directory.join(name);
    fs::create_dir_all(&path).expect("make the group directory");
    fs::write(path.join("cgroup.events"), populated).expect("write the populated line");
    return path;
}

/// What:
/// `fn the_record_of(scope: &Path) -> Record` is the line a run writes for a scope before its program starts.
/// Why:
/// The stop takes the path,
/// the cgroup namespace and the view of the directory that holds it from this line,
/// and reads the kernel only through what it says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordOf(scope: string): Record
/// ```
fn the_record_of(scope: &Path) -> Record {
    let parent: &Path = scope.parent().expect("the directory that holds the scope");
    return Record::Scope {
        namespace: namespace_id().expect("this cgroup namespace"),
        parent_view: view_of(parent).expect("the view of the directory that holds the scope"),
        path: scope.to_path_buf(),
    };
}

/// What:
/// `fn a_launcher_that_is_gone(scope: &Path) -> Record` is the line a run writes for the launcher of a scope whose process has ended.
/// Why:
/// A launcher that is gone can never join the scope,
/// which is the fact that makes an empty scope final,
/// and a real process id that has been reaped is how the control makes that true.
/// The recorded start time is not read for a process id no process has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLauncherThatIsGone(scope: string): Record
/// ```
fn a_launcher_that_is_gone(scope: &Path) -> Record {
    let mut child = Command::new("true").spawn().expect("start a program");
    let pid: i32 = i32::try_from(child.id()).expect("a process id");
    child.wait().expect("reap the program");
    return Record::Launcher {
        pid,
        start: 1,
        pid_namespace: pid_namespace_id().expect("this process id namespace"),
        path: scope.to_path_buf(),
    };
}

/// The line a first control reads:
/// the journal names a scope,
/// its launcher is recorded and gone,
/// its directory is there and its `populated` line reads 0,
/// so the unit the record names is stopped,
/// once,
/// and one line says so.
#[test]
fn a_scope_whose_launcher_is_gone_and_which_is_empty_is_stopped_once() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-stopped.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        vec!["--user --no-ask-password stop cargo-shadow-test-stopped.scope".to_string()],
        "the stop was asked with other words than the recovery's own: {messages:?}"
    );
    assert_eq!(
        messages,
        vec![
            "the scope unit cargo-shadow-test-stopped.scope of an earlier run in this workspace was left loaded with no process in it, so it was stopped".to_string()
        ],
        "the line a person reads was not the one line a stop makes"
    );
}

/// A second control:
/// the journal names a scope whose launcher is gone and whose group still holds a process,
/// so nothing is stopped and nothing is said.
#[test]
fn a_scope_that_holds_a_process_is_not_stopped() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-held.scope",
        "populated 1\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a scope that holds a process was stopped over"
    );
    assert_eq!(
        messages,
        Vec::<String>::new(),
        "a scope that holds a process is not this step's to report"
    );
}

/// A third control:
/// the journal names no unit at all,
/// so nothing is asked and nothing is said.
#[test]
fn a_journal_that_names_no_unit_asks_nothing() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-unlisted.scope",
        "populated 0\n",
    );
    let launcher: Record = a_launcher_that_is_gone(&scope);
    // A record of a process group, and a launcher line for a scope the journal does not list: neither names a unit this step may stop.
    let journal: PathBuf = journal_with_records(root.path(), &format!("pgroup 1\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "the manager was asked about a unit the journal does not name"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A control of the name:
/// the journal lists a directory whose name is no scope of this package,
/// so no unit of this package's shape is named and nothing is asked.
#[test]
fn a_journal_naming_a_unit_of_another_kind_asks_nothing() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let slice: PathBuf = a_scope_that_exists(directory.path(), "app.slice", "populated 0\n");
    let record: Record = the_record_of(&slice);
    let launcher: Record = a_launcher_that_is_gone(&slice);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "the manager was asked to stop a unit this package did not start"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A fourth control:
/// the manager answers exit status 5,
/// which is what it answers for a unit it does not load,
/// and that counts as done:
/// one request,
/// and no line at all,
/// because this recovery stopped nothing.
#[test]
fn a_manager_that_does_not_load_the_unit_counts_as_done() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 5");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-collected.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log).len(),
        1,
        "the stop was not asked exactly once: {messages:?}"
    );
    assert_eq!(
        messages,
        Vec::<String>::new(),
        "a unit the manager does not load was reported as this recovery's stop"
    );
}

/// A fifth control:
/// the manager cannot be reached,
/// so one line says which unit was left loaded and why,
/// and the recovery goes on.
#[test]
fn a_manager_that_cannot_be_reached_is_one_warning() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(
        directory.path(),
        "echo 'no manager answers here' >&2\nexit 1",
    );
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-unreached.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log).len(),
        1,
        "a refusal was asked again: {messages:?}"
    );
    assert_eq!(
        messages.len(),
        1,
        "a manager that does not answer is one line and no more: {messages:?}"
    );
    let said: &String = &messages[0];
    assert!(
        said.contains("cargo-shadow-test-unreached.scope"),
        "the line does not name the unit a person has to look at: {said}"
    );
    assert!(
        said.contains("--user --no-ask-password stop"),
        "the line does not name the command that ran: {said}"
    );
    assert!(
        said.contains("no manager answers here"),
        "the line does not carry what the manager answered: {said}"
    );
    assert!(
        said.contains("is not shown to have happened"),
        "the line claims more than a request the manager refused shows: {said}"
    );
}

/// A control of a manager that is not installed at all:
/// the request cannot be started,
/// so one line says which unit was left loaded and why,
/// and the recovery goes on.
#[test]
fn a_manager_that_is_not_installed_is_one_warning() {
    let directory = scratch();
    let root = repository();
    let missing: String = directory
        .path()
        .join("no-systemctl-here")
        .display()
        .to_string();
    use_program_for_test(Some(missing));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-not-installed.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        messages.len(),
        1,
        "a manager that cannot be started is one line and no more: {messages:?}"
    );
    let said: &String = &messages[0];
    assert!(
        said.contains("cargo-shadow-test-not-installed.scope"),
        "the line does not name the unit a person has to look at: {said}"
    );
    assert!(
        said.contains("is not shown to have happened"),
        "the line claims more than the failed request shows: {said}"
    );
}

/// A control of the name alone:
/// a path that names no scope of this package,
/// and a name whose bytes are not text,
/// each answer no unit.
/// The second cannot be made on this host's file system,
/// because a directory named with a byte that is no text cannot be created here (`EILSEQ`),
/// so it is made on a path value and nothing is created.
#[test]
fn a_name_that_is_not_text_or_names_no_scope_answers_no_unit() {
    let mut bytes: Vec<u8> = b"cargo-shadow-".to_vec();
    bytes.push(0xff);
    bytes.extend_from_slice(b".scope");
    let not_text: PathBuf = PathBuf::from(std::ffi::OsString::from_vec(bytes));

    assert_eq!(
        super::unit_name(&not_text),
        None,
        "a name whose bytes are not text was read as a unit"
    );
    assert_eq!(
        super::unit_name(Path::new("/sys/fs/cgroup/app.slice")),
        None,
        "a slice was read as a scope unit"
    );
    assert_eq!(
        super::unit_name(Path::new("/sys/fs/cgroup/cargo-shadow-.scope")),
        None,
        "a name with no token between its affixes was read as a scope unit"
    );
    assert_eq!(
        super::unit_name(Path::new(
            "/sys/fs/cgroup/cargo-shadow-0123456789abcdef.scope"
        )),
        Some("cargo-shadow-0123456789abcdef.scope".to_string()),
        "a scope name this package gives was not read"
    );
}

/// A sixth control:
/// a scope the journal lists with no launcher line keeps its unit,
/// because an empty scope may be one the launcher has not entered yet.
#[test]
fn a_scope_with_no_launcher_line_is_not_stopped() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-unsettled.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a unit was stopped for a scope the journal does not show abandoned"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A seventh control:
/// the journal names a scope whose directory the manager already removed,
/// so there is nothing to stop and nothing is said.
#[test]
fn a_scope_whose_directory_is_gone_is_not_stopped() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-freed.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    fs::remove_dir_all(&scope).expect("the manager frees the group");
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "the manager was asked about a scope it has already freed"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A control of the view the journal recorded:
/// a scope recorded as seen through another mount and inode than the one it is under now may lead somewhere else,
/// so it is not read as empty and nothing is asked.
#[test]
fn a_scope_seen_through_another_view_is_not_stopped() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-elsewhere.scope",
        "populated 0\n",
    );
    let record: Record = Record::Scope {
        namespace: namespace_id().expect("this cgroup namespace"),
        parent_view: crate::control_group::View {
            mount: 1,
            inode: 2,
        },
        path: scope.clone(),
    };
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a scope seen through another mount and inode was stopped over"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A control of the loop:
/// two scopes are named,
/// the manager refuses the first stop and carries the second out,
/// and each answer gets its own line,
/// so one refusal does not end the step.
#[test]
fn a_refused_stop_of_one_scope_does_not_stop_the_next_one_being_asked() {
    let directory = scratch();
    let root = repository();
    let first: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-first.scope",
        "populated 0\n",
    );
    let second: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-second.scope",
        "populated 0\n",
    );
    // A stand-in that refuses while its log holds one line and carries the stop out afterwards.
    let program: PathBuf = directory.path().join("refuse-once-systemctl");
    let log: PathBuf = directory.path().join("systemctl-calls");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nif [ \"$(wc -l < '{log}')\" -le 1 ]; then echo 'the first is refused' >&2; exit 1; fi\nexit 0\n",
        log = log.display()
    );
    fs::write(&program, text).expect("write the stand-in");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    use_program_for_test(Some(program.display().to_string()));
    let mut records: String = String::new();
    for scope in [&first, &second] {
        records.push_str(&format!(
            "{}\n{}\n",
            the_record_of(scope),
            a_launcher_that_is_gone(scope)
        ));
    }
    let journal: PathBuf = journal_with_records(root.path(), &records);
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log).len(),
        2,
        "the second scope was not asked about after the first was refused: {messages:?}"
    );
    assert_eq!(
        messages.len(),
        2,
        "each scope's answer is one line: {messages:?}"
    );
    assert!(
        messages[0].contains("is not shown to have happened")
            && messages[0].contains("the first is refused"),
        "the refused stop is not the first line: {messages:?}"
    );
    assert!(
        messages[1].contains("so it was stopped"),
        "the carried-out stop is not the second line: {messages:?}"
    );
}

/// A control of a record written twice:
/// a journal that lists one scope on two lines names one unit,
/// and the stop is asked once.
#[test]
fn a_scope_the_journal_lists_twice_is_asked_about_once() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-twice.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(
        root.path(),
        &format!("{record}\n{launcher}\n{record}\n{launcher}\n"),
    );
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log).len(),
        1,
        "one scope listed twice was asked about twice: {messages:?}"
    );
    assert_eq!(messages.len(), 1, "one scope is one line: {messages:?}");
}

/// An eighth control:
/// the state is made for real,
/// with a scope of this test's own under this account's manager,
/// and the real `systemctl` stops it:
/// a whole recovery of a planted journal leaves the unit `not-found`,
/// says the one line,
/// and settles the journal itself.
#[test]
fn a_real_scope_under_this_account_s_manager_is_stopped_by_the_recovery() {
    let route = delegated_route();
    let planted = plant_loaded_empty_scope(&route);
    assert!(
        wait_up_to(ABANDONED_SCOPE_STOP_BOUND, &|| {
            return show_property(&planted.unit, "LoadState") == "loaded";
        }),
        "the planted unit is not loaded, so this control has nothing to stop"
    );
    let root = repository();
    let record: Record = Record::Scope {
        namespace: namespace_id().expect("this cgroup namespace"),
        parent_view: view_of(&route.slice_dir).expect("the slice's view"),
        path: planted.path.clone(),
    };
    let launcher: Record = a_launcher_that_is_gone(&planted.path);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    // The real program and the real manager:
    // the journal names a unit of this test's own, made by the manager of this account,
    // and this is the one control that names `systemctl` instead of a stand-in.
    use_program_for_test(Some("systemctl".to_string()));

    let recovered: Vec<String> = recover(
        root.path(),
        &|_before: &[LockSnapshot], _live: &[LockSnapshot]| {
            return vec!["refused".to_string()];
        },
    );

    assert!(
        recovered.iter().any(|line| {
            return line.contains(&planted.unit) && line.contains("so it was stopped");
        }),
        "the recovery did not stop the unit its journal names: {recovered:?}"
    );
    assert!(
        wait_up_to(ABANDONED_SCOPE_STOP_BOUND, &|| {
            return show_property(&planted.unit, "LoadState") == "not-found";
        }),
        "the unit the recovery stopped is still {}",
        show_property(&planted.unit, "LoadState")
    );
    assert!(
        !journal.exists(),
        "the settled journal was not removed: {recovered:?}"
    );
}

/// What:
/// `fn show_property(unit: &str, property: &str) -> String` asks the manager for one property of a unit,
/// trimmed.
/// Why:
/// The last control judges the unit's real state and not a stand-in's idea of it,
/// through the same flags every `systemctl` call of the package carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showProperty(unit: string, property: string): string
/// ```
fn show_property(
    unit: &str,
    property: &str,
) -> String {
    let output = Command::new("systemctl")
        .args([
            "--user",
            "--no-ask-password",
            "show",
            unit,
            &format!("--property={property}"),
            "--value",
        ])
        .output()
        .expect("asks the manager");
    return String::from_utf8_lossy(&output.stdout).trim().to_string();
}

/// What:
/// `fn the_recovery_stops_asking_when_the_whole_step_s_budget_is_gone()` is the control:
/// a manager that never answers a stop holds the step for the deadline the whole recovery is given and no longer,
/// and the scopes it did not ask about are named in one line.
/// Why:
/// L-3 of the second pass:
/// the step had one bound for each stop and nothing bounded how many stops the scopes of one journal could make,
/// so a manager that stopped answering held a recovery,
/// and the workspace lock with it,
/// for five seconds a scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the recovery stops asking when the whole step budget is gone', () => { ... })
/// ```
#[test]
fn the_recovery_stops_asking_when_the_whole_step_s_budget_is_gone() {
    let directory = scratch();
    let root = repository();
    let finished: PathBuf = directory.path().join("the-stalled-stop-ended-by-itself");
    let fifo: PathBuf = directory.path().join("a-stalled-stop-waits-here");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo")
            .success(),
        "mkfifo {fifo:?}"
    );
    let (program, log) = recording_systemctl(
        directory.path(),
        &format!(
            "exec bash -c 'exec 3<> \"$1\"; read -r -t {hang} -u 3 line; : > \"$2\"' bash '{fifo}' '{finished}'",
            hang = crate::cgroup_test_support::STAND_IN_HANG_LIMIT.as_secs(),
            fifo = fifo.display(),
            finished = finished.display(),
        ),
    );
    use_program_for_test(Some(program));
    // Three scopes of one journal, each abandoned by every fact the step reads: recorded and gone, empty, named.
    let mut records: String = String::new();
    let names: [&str; 3] = [
        "cargo-shadow-test-first.scope",
        "cargo-shadow-test-second.scope",
        "cargo-shadow-test-third.scope",
    ];
    for name in names {
        let scope: PathBuf = a_scope_that_exists(directory.path(), name, "populated 0\n");
        records.push_str(&format!(
            "{}\n{}\n",
            the_record_of(&scope),
            a_launcher_that_is_gone(&scope)
        ));
    }
    let journal: PathBuf = journal_with_records(root.path(), &records);
    let mut messages: Vec<String> = Vec::new();
    let budget: Duration = Duration::from_millis(300);
    let started = Instant::now();

    stop_abandoned_scopes(&journal, &mut messages, a_deadline_in(budget));
    let took: Duration = started.elapsed();
    use_program_for_test(None);

    assert!(
        took >= budget,
        "a recovery step with a budget of {budget:?} answered in {took:?}, before its budget"
    );
    assert!(
        !finished.exists(),
        "the recovery waited for the stalled stop to end by itself: {finished:?} appeared"
    );
    assert_eq!(
        calls(&log).len(),
        1,
        "the step asked for {} stops after its budget was gone: {messages:?}",
        calls(&log).len()
    );
    assert_eq!(
        messages.len(),
        2,
        "the step said {messages:?}, and one of those lines has to be its first stop and the other its giving up"
    );
    assert!(
        messages[1].contains("budget") && messages[1].contains("2 of 3"),
        "the line about the budget does not say how many scope units were left: {:?}",
        messages[1]
    );
    // What: the line the control hands the caller names the journal as the ordinary case it is, and says which state an
    //       unsettled journal is in.
    // Why: the recovery settles and removes a journal it cleared whatever the stop step answered (`journal_recover.rs`, one
    //      call after this step's return), and a journal it could not settle is the one a later recovery reads again; a line
    //      that said every journal waits for a later run names something that does not happen.
    //
    // In TS you'd write (pseudocode):
    // assert(line.includes('cannot settle') && !line.includes('the journals holding them are left open'), line)
    assert!(
        !messages[1].contains("the journals holding them are left open"),
        "the line about the budget still tells a person that every journal waits for a later run: {:?}",
        messages[1]
    );
    assert!(
        messages[1].contains("the sweep") && messages[1].contains("deadline"),
        "the line about the budget does not say what does end the units it did not ask about: {:?}",
        messages[1]
    );
    assert!(
        messages[1].contains("cannot settle"),
        "the line about the budget does not say which journal a later recovery does read again: {:?}",
        messages[1]
    );
}

/// A control of what a recovery does with the journal once it has given up on the stops:
/// two open journals of one workspace,
/// each naming two abandoned scopes,
/// a manager whose stops never answer,
/// and the real `recover` driven over the workspace.
/// What it holds:
/// the whole recovery spends one ten-second budget,
/// so the four scopes are asked about no more than the budget pays for,
/// and both journals are settled and removed anyway,
/// which is what the corrected sentence says and what the one this release shipped denied.
/// Why it is red with the deadline made once per journal instead of once per recovery:
/// the second journal then gets a budget of its own,
/// so it asks for its two stops and no line about the budget is printed at all.
#[test]
fn a_recovery_that_spent_its_budget_settles_both_journals_and_leaves_the_scopes_to_the_sweep() {
    // What: the workspace whose journals this control plants, and the directory the fake scope groups and the stand-in
    //       manager live in.
    // Why: the recovery holds the workspace lock, so the fixtures are a workspace and a payload folder of their own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = repository(); const directory = scratch();
    // ```
    let root = repository();
    let directory = scratch();
    let (program, log) = recording_systemctl(directory.path(), "exec sleep 600");
    // What: each journal names two scopes whose launcher is recorded gone and whose group reads `populated 0`.
    // Why: that is the state the stop step asks about, and the second journal is what a budget of one per journal would reach
    // again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const journals = [['cargo-shadow-one-a.scope', 'cargo-shadow-one-b.scope'], ['cargo-shadow-two-a.scope', 'cargo-shadow-two-b.scope']].map((names) => journalWithRecords(root, names));
    // ```
    let mut journals: Vec<PathBuf> = Vec::new();
    for names in [
        [
            "cargo-shadow-test-budget-a.scope",
            "cargo-shadow-test-budget-b.scope",
        ],
        [
            "cargo-shadow-test-budget-c.scope",
            "cargo-shadow-test-budget-d.scope",
        ],
    ] {
        let mut records: String = String::new();
        for name in names {
            let scope: PathBuf = a_scope_that_exists(directory.path(), name, "populated 0\n");
            records.push_str(&format!(
                "{}\n{}\n",
                the_record_of(&scope),
                a_launcher_that_is_gone(&scope)
            ));
        }
        journals.push(journal_with_records(root.path(), &records));
    }
    use_program_for_test(Some(program));
    let began = Instant::now();

    let messages: Vec<String> = recover(
        root.path(),
        &|_before: &[LockSnapshot], _live: &[LockSnapshot]| {
            return vec!["refused".to_string()];
        },
    );
    let took: Duration = began.elapsed();
    use_program_for_test(None);

    // What: the recovery spent its whole budget before it stopped asking.
    // Why: a recovery that answered sooner judged fewer scopes than the budget pays for, so the two assertions below would say
    // nothing about the budget.
    //
    // In TS you'd write (pseudocode):
    // assert(took >= BUDGET, took)
    assert!(
        took >= ABANDONED_SCOPE_TOTAL_BOUND,
        "the recovery answered in {took:?}, before the budget of {ABANDONED_SCOPE_TOTAL_BOUND:?} it is supposed to spend on unanswered stops: {messages:?}"
    );
    // What: one journal's two scopes were asked about and the other journal's two were not.
    // Why: the budget is one for the whole recovery, so the journal the loop reaches after the ten seconds is out asks nothing.
    //
    // In TS you'd write (pseudocode):
    // assert.equal(calls(log).length, 2, messages)
    assert_eq!(
        calls(&log).len(),
        2,
        "the recovery asked for {} stops, and a budget of one for the whole recovery pays for two: {messages:?}",
        calls(&log).len()
    );
    assert!(
        messages.iter().any(|line| {
            return line.contains("spent its")
                && line.contains("budget")
                && line.contains("2 of 2");
        }),
        "no line says the budget was gone and names the two scopes it did not ask about: {messages:?}"
    );
    // What: both journals are gone, though their scopes were not all asked about.
    // Why: this is the fact the corrected sentence states, and the sentence this release shipped denied: nothing keeps the
    // journal for a later run, so no later run reads a record of those units.
    //
    // In TS you'd write (pseudocode):
    // for (const journal of journals) assert(!existsSync(journal), messages)
    for journal in &journals {
        assert!(
            !journal.exists(),
            "the recovery kept the journal {}, which is what the shipped sentence promised and the code does not do: {messages:?}",
            journal.display()
        );
    }
}

/// A control of a launcher recorded alive:
/// the journal notes the launcher of this scope,
/// and that process is still there,
/// so it can still enter the scope and its unit is not stopped.
/// Why this is not the same control as a missing line:
/// a missing line is a run killed before it wrote one,
/// and a line whose process runs is a run that may still hand the program over;
/// only the second one is what a launcher recorded alive looks like.
#[test]
fn a_scope_whose_launcher_is_recorded_alive_is_not_stopped() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-launcher-alive.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    // A program of this control's own that stays alive until the control ends it.
    let mut live: std::process::Child = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("start a program that stays alive");
    let pid: i32 = i32::try_from(live.id()).expect("a process id");
    let launcher: Record = Record::Launcher {
        pid,
        start: process_start(pid).expect("the program's own start time"),
        pid_namespace: pid_namespace_id().expect("this process id namespace"),
        path: scope.clone(),
    };
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);
    live.kill().expect("end the program");
    live.wait().expect("reap the program");

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a unit whose launcher is still alive was stopped: {messages:?}"
    );
    assert_eq!(
        messages,
        Vec::<String>::new(),
        "a launcher recorded alive is not this step's to report"
    );
}

/// A control of a launcher that cannot be told:
/// the journal notes a process that is there with a start time other than the one it recorded,
/// which is neither gone nor the launcher,
/// so the unit is not stopped.
/// Why:
/// a start time that differs does not show a reused id,
/// because the time is relative to the reader's time namespace and nothing proves the two namespaces are one,
/// and an inspection that cannot answer is never read as "gone".
#[test]
fn a_scope_whose_launcher_cannot_be_told_is_not_stopped() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-launcher-unknown.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let mut live: std::process::Child = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("start a program");
    let pid: i32 = i32::try_from(live.id()).expect("a process id");
    // A start time no process has: the recorded one and the read one cannot be the same process, and neither can it be
    // shown to be another.
    let recorded_start: u64 = process_start(pid).expect("the program's own start time") + 1;
    let launcher: Record = Record::Launcher {
        pid,
        start: recorded_start,
        pid_namespace: pid_namespace_id().expect("this process id namespace"),
        path: scope.clone(),
    };
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);
    live.kill().expect("end the program");
    live.wait().expect("reap the program");

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a unit whose launcher cannot be told was stopped: {messages:?}"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A control of the journal's own file:
/// the `groups` file cannot be read at all,
/// so no record is understood and nothing is stopped and nothing is said.
/// Why:
/// a stop must not rest on a guess about a line,
/// and the recovery has already judged this file,
/// so this step leaves it rather than reporting it twice.
#[test]
fn a_journal_whose_groups_file_cannot_be_read_stops_nothing() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-groups-unreadable.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    let journal: PathBuf = journal_with_records(root.path(), &format!("{record}\n{launcher}\n"));
    // A directory where the journal's own file was: a read of it fails with `EISDIR`.
    fs::remove_file(journal.join("groups")).expect("take the file away");
    fs::create_dir(journal.join("groups")).expect("put a directory where the file was");
    let mut messages: Vec<String> = Vec::new();

    stop_abandoned_scopes(&journal, &mut messages, the_deadline());
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a unit was stopped for a journal whose own file could not be read: {messages:?}"
    );
    assert_eq!(messages, Vec::<String>::new(), "nothing was said");
}

/// A control of the order the recovery keeps:
/// two journals of one workspace are open and one of them holds a writer that cannot be cleared,
/// so no journal of the workspace is settled and no scope is stopped,
/// not even the one the other journal shows abandoned.
/// Why:
/// the stop of a unit is the one act of a recovery that another run's process could still be using,
/// so it waits until every open journal of the workspace has cleared,
/// and a workspace whose other journal cannot be cleared keeps every one of them.
#[test]
fn no_scope_is_stopped_while_any_open_journal_of_the_workspace_holds_a_writer() {
    let directory = scratch();
    let root = repository();
    let (program, log) = recording_systemctl(directory.path(), "exit 0");
    use_program_for_test(Some(program));
    // Both journals are made before either records anything: a new transaction refuses to start while an open journal
    // holds a writer, so the state below is written into two journals that were already begun.
    let blocked: PathBuf = plant(root.path(), &[snapshot()], &[]);
    let stoppable: PathBuf = plant(root.path(), &[snapshot()], &[]);
    // One journal that cannot be cleared: a record of a run on the weaker path whose process group it never learned
    // is the state a person has to acknowledge, and nothing else of the workspace may be settled while it stands.
    fs::write(blocked.join("groups"), "pgroup starting\n").expect("write the uncleared record");
    // The other journal shows a scope whose launcher is gone and which is empty: the state this step stops.
    let scope: PathBuf = a_scope_that_exists(
        directory.path(),
        "cargo-shadow-test-behind-an-uncleared-journal.scope",
        "populated 0\n",
    );
    let record: Record = the_record_of(&scope);
    let launcher: Record = a_launcher_that_is_gone(&scope);
    fs::write(stoppable.join("groups"), format!("{record}\n{launcher}\n"))
        .expect("write the stoppable record");
    assert!(
        blocked.exists() && stoppable.exists(),
        "both journals are there"
    );

    let recovered: Vec<String> = recover(
        root.path(),
        &|_before: &[LockSnapshot], _live: &[LockSnapshot]| {
            return vec!["refused".to_string()];
        },
    );
    use_program_for_test(None);

    assert_eq!(
        calls(&log),
        Vec::<String>::new(),
        "a scope was stopped while another journal of the workspace was uncleared: {recovered:?}"
    );
    assert!(
        recovered.iter().any(|line| {
            return line.contains("may still be writing");
        }),
        "the recovery did not say why nothing of the workspace was settled: {recovered:?}"
    );
}
