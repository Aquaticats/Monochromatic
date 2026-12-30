//! Controls of the daily stop-units pass of the commit service's upkeep:
//! that it removes a removed worktree's journal,
//! note and socket,
//! that it runs at most once a day and only under its note's exclusive hold,
//! that it logs one line for each pass,
//! and that it leaves every service the commanded sweep leaves alone.
//! Every control makes its own folders and changes nothing of the account's.

use super::*;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::survey;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::{
    note_path,
    record_worktree,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    Machine,
    age_a_journal,
    machine,
    write_a_claim_watch_note,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// A moment after 1970 at which a control runs the pass.
fn now() -> SystemTime {
    return SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000_000);
}

/// One removed worktree's leftover service:
/// its note beside the socket,
/// its socket file,
/// and an aged journal with a claim watch note that maps the journal to it.
/// `&Machine` lends the machine whose folders it uses,
/// and `&str` borrows the worktree's name.
/// The answer is the instance name,
/// the journal folder and the Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftover(machine: Machine, name: string): [string, string, string]
/// ```
fn leftover(
    machine: &Machine,
    name: &str,
) -> (String, PathBuf, PathBuf) {
    // The administrative directory of the removed worktree, which does not exist.
    let git_dir: PathBuf = machine.linked(name, false);
    // The instance name hashed from that directory.
    let instance: String = instance_of(git_dir.as_path());
    // The aged journal a removed worktree's service left.
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    // The note that maps the instance to its worktree.
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("the note of the removed worktree");
    // The socket file a killed service leaves.
    machine.a_killed_services_socket_of(instance.as_str());
    // A claim watch note so the journal still maps to its worktree after the note goes.
    write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
    // The note's write touched the journal folder, so age it again.
    age_a_journal(journal.as_path());
    // `(a, b, c)` is a tuple of the three answers.
    return (instance, journal, git_dir);
}

/// What:
///  One removed worktree's service is ended and its journal,
///  note and socket are gone after a pass.
/// Why:
///  This is the leftover the upkeep exists to clear without a person typing the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheStopUnitsPassIfDue(folders, now, SHIPPED_LIMITS); expect(journal).not.toExist();
/// ```
#[test]
fn a_pass_removes_the_journal_note_and_socket_of_a_removed_worktree() {
    let machine: Machine = machine("stop-units-pass-removes");
    let (instance, journal, _git_dir) = leftover(&machine, "gone");
    let ran: bool = run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS);
    assert!(ran, "the first pass of the day is due");
    assert!(!journal.exists(), "the journal went with the service");
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note went with the service"
    );
    assert!(
        !socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the socket file went with the service"
    );
    remove(machine.root.as_path());
}

/// What:
///  Each pass writes one line saying what went,
///  and a pass that is not due writes none.
/// Why:
///  A person reading the service's journal learns what the daily pass cleared without one line per item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = capture(() => pass(...)); expect(entries).toHaveLength(1);
/// ```
#[test]
fn each_pass_logs_one_line_saying_what_went() {
    let machine: Machine = machine("stop-units-pass-log");
    let _first = leftover(&machine, "one");
    let _second = leftover(&machine, "two");
    let entries = entries_of(|| {
        let ran: bool = run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS);
        assert!(ran, "the first pass of the day is due");
    });
    assert_eq!(entries.len(), 1, "one line for one pass: {entries:?}");
    let message: &str = entries[0].message.as_str();
    assert!(
        message.contains("ended 2") && message.contains("removed 2 journals"),
        "the line says what went: {message}"
    );
    let skipped = entries_of(|| {
        let ran: bool = run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS);
        assert!(!ran, "a second pass the same day is not due");
    });
    assert!(
        skipped.is_empty(),
        "a pass that did not run logs nothing: {skipped:?}"
    );
    let later = entries_of(|| {
        let ran: bool = run_the_stop_units_pass_if_due(
            &machine.folders(),
            now() + SHIPPED_LIMITS.between_passes,
            &SHIPPED_LIMITS,
        );
        assert!(ran, "the next day's pass is due");
    });
    assert_eq!(later.len(), 1, "one line for the next pass: {later:?}");
    assert!(
        later[0].message.contains("ended 0") && later[0].message.contains("removed 0 journals"),
        "the line says that nothing went: {}",
        later[0].message
    );
    remove(machine.root.as_path());
}

/// What:
///  A pass does not run again until a day has passed,
///  and a leftover that appears later waits for the next day's pass.
/// Why:
///  The sweep visits every instance of the account,
///  so running it after every commit would repeat that work all day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pass(t0)).toBe(true); expect(pass(t0 + 12h)).toBe(false); expect(pass(t0 + 24h)).toBe(true);
/// ```
#[test]
fn a_pass_runs_at_most_once_a_day() {
    let machine: Machine = machine("stop-units-pass-day");
    let _first = leftover(&machine, "first");
    assert!(
        run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS),
        "the first pass is due"
    );
    let (instance, journal, _git_dir) = leftover(&machine, "later");
    assert!(
        !run_the_stop_units_pass_if_due(
            &machine.folders(),
            now() + Duration::from_secs(12 * 60 * 60),
            &SHIPPED_LIMITS,
        ),
        "a pass twelve hours later is not due"
    );
    assert!(
        journal.exists(),
        "the later leftover waits for the next day's pass"
    );
    assert!(
        run_the_stop_units_pass_if_due(
            &machine.folders(),
            now() + SHIPPED_LIMITS.between_passes,
            &SHIPPED_LIMITS,
        ),
        "a pass a day later is due"
    );
    assert!(!journal.exists(), "the next day's pass removed it");
    assert!(!note_path(machine.runtime.as_path(), instance.as_str()).exists());
    remove(machine.root.as_path());
}

/// What:
///  A pass leaves the work to a service that already holds the note,
///  and runs once that hold ends.
/// Why:
///  Every service of the account looks at the same instances,
///  so two passes must never run at the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hold = openNote(); hold.tryLock(); expect(pass()).toBe(false); hold.close(); expect(pass()).toBe(true);
/// ```
#[test]
fn a_pass_leaves_the_work_to_a_holder_of_its_note() {
    let machine: Machine = machine("stop-units-pass-hold");
    let (_instance, journal, _git_dir) = leftover(&machine, "gone");
    let note: PathBuf = note_path_of(machine.state.as_path());
    std::fs::create_dir_all(note.parent().expect("the note's folder")).expect("the note's folder");
    let held: File = open_plain_file_to_hold(note.as_path()).expect("the note opens");
    held.try_lock().expect("the exclusive hold");
    assert!(
        !run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS),
        "a pass while another holds the note does nothing"
    );
    assert!(
        journal.exists(),
        "the leftover waits for the holder to finish"
    );
    drop(held);
    assert!(
        run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS),
        "the pass runs once the hold is gone"
    );
    assert!(!journal.exists(), "and removes the leftover");
    remove(machine.root.as_path());
}

/// What:
///  The pass keeps what the commanded sweep keeps,
///  and `doctor`'s survey still counts it.
/// Why:
///  The upkeep must never discard work a person may still want,
///  and a kept journal is still a leftover a person may need to look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pass(); expect(journal.exists()).toBe(true); expect(survey(folders).gone).toContain(instance);
/// ```
#[test]
fn the_pass_keeps_what_the_command_keeps_and_doctor_still_counts_it() {
    let machine: Machine = machine("stop-units-pass-keeps");
    let (instance, journal, _git_dir) = leftover(&machine, "owed");
    std::fs::write(journal.join("7.intent"), b"seq=7\n").expect("a batch that did not land");
    let entries = entries_of(|| {
        assert!(
            run_the_stop_units_pass_if_due(&machine.folders(), now(), &SHIPPED_LIMITS),
            "the pass is due"
        );
    });
    assert!(
        journal.join("7.intent").exists(),
        "work a person may still want keeps the whole journal"
    );
    assert!(!note_path(machine.runtime.as_path(), instance.as_str()).exists());
    assert!(!socket_path(machine.runtime.as_path(), instance.as_str()).exists());
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert!(
        entries[0].message.contains("kept 1 journals"),
        "the line says what stayed: {}",
        entries[0].message
    );
    let found = survey(&machine.folders());
    assert!(
        found.gone.contains(&instance),
        "doctor still counts the kept journal: {found:?}"
    );
    remove(machine.root.as_path());
}

/// What:
///  A service of a worktree that still stands is never touched.
/// Why:
///  Its worktree exists,
///  so the sweep does not name it as gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pass(); expect(liveJournal).toExist(); expect(liveNote).toExist(); expect(liveSocket).toExist();
/// ```
#[test]
fn a_pass_leaves_a_worktree_that_still_stands_alone() {
    let machine: Machine = machine("stop-units-pass-standing");
    let git_dir: PathBuf = machine.linked("standing", true);
    let instance: String = instance_of(git_dir.as_path());
    let journal: PathBuf = machine.journal_of(instance.as_str());
    std::fs::write(journal.join("1.done"), b"seq=1\n").expect("a landed batch");
    write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
    age_a_journal(journal.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("the note");
    machine.a_killed_services_socket_of(instance.as_str());
    assert!(run_the_stop_units_pass_if_due(
        &machine.folders(),
        now(),
        &SHIPPED_LIMITS
    ));
    assert!(journal.exists(), "the standing worktree's journal stays");
    assert!(journal.join("1.done").exists(), "its record stays");
    assert!(note_path(machine.runtime.as_path(), instance.as_str()).exists());
    assert!(socket_path(machine.runtime.as_path(), instance.as_str()).exists());
    remove(machine.root.as_path());
}

/// What:
///  A service on a drive that is not mounted is never touched.
/// Why:
///  A missing directory under an empty mount point does not prove the worktree deleted;
///  the drive may come back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pass(); expect(unmountedJournal).toExist(); expect(unmountedNote).toExist();
/// ```
#[test]
fn a_pass_leaves_a_worktree_on_a_drive_not_mounted_alone() {
    let machine: Machine = machine("stop-units-pass-unmounted");
    let mount_point: PathBuf = machine.root.join("drive-not-mounted");
    std::fs::create_dir_all(mount_point.as_path()).expect("the empty mount point");
    let git_dir: PathBuf = mount_point.join("repository/.git/worktrees/topic");
    let instance: String = instance_of(git_dir.as_path());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("the note");
    machine.a_killed_services_socket_of(instance.as_str());
    assert!(run_the_stop_units_pass_if_due(
        &machine.folders(),
        now(),
        &SHIPPED_LIMITS
    ));
    assert!(journal.exists(), "the unmounted worktree's journal stays");
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "its note stays"
    );
    assert!(
        socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "its socket file stays"
    );
    remove(machine.root.as_path());
}

/// What:
///  A service of another repository that lives is never touched,
///  while a removed worktree beside it is cleared.
/// Why:
///  The sweep looks at every instance of the account,
///  and a living repository's records are still its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pass(); expect(otherRepositoryJournal).toExist(); expect(goneJournal).not.toExist();
/// ```
#[test]
fn a_pass_leaves_a_service_of_another_repository_that_lives_alone() {
    let machine: Machine = machine("stop-units-pass-other-repository");
    let (_gone_instance, gone_journal, _gone_git_dir) = leftover(&machine, "gone");
    let live_git_dir: PathBuf = machine.root.join("other-repository/.git/worktrees/live");
    std::fs::create_dir_all(live_git_dir.as_path()).expect("the other repository's worktree");
    let live_instance: String = instance_of(live_git_dir.as_path());
    let live_journal: PathBuf = machine.aged_settled_journal_of(live_instance.as_str());
    record_worktree(
        machine.runtime.as_path(),
        live_instance.as_str(),
        live_git_dir.as_path(),
    )
    .expect("the other repository's note");
    machine.a_killed_services_socket_of(live_instance.as_str());
    assert!(run_the_stop_units_pass_if_due(
        &machine.folders(),
        now(),
        &SHIPPED_LIMITS
    ));
    assert!(
        !gone_journal.exists(),
        "the removed worktree's journal went"
    );
    assert!(
        live_journal.exists(),
        "the living repository's journal stays"
    );
    assert!(
        note_path(machine.runtime.as_path(), live_instance.as_str()).exists(),
        "the living repository's note stays"
    );
    assert!(
        socket_path(machine.runtime.as_path(), live_instance.as_str()).exists(),
        "the living repository's socket file stays"
    );
    remove(machine.root.as_path());
}

/// The variable that names the runtime folder of a measured pass child.
const MEASURE_RUNTIME: &str = "CLI_GIT_MEASURE_RUNTIME";
/// The variable that names the state folder of a measured pass child.
const MEASURE_STATE: &str = "CLI_GIT_MEASURE_STATE";
/// The path of the measured pass child in libtest's exact name.
const MEASURED_CHILD: &str = "the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_stop_units_pass::tests::measure_one_prepared_pass";

/// A machine with `count` removed worktrees' leftovers.
fn measured_machine(
    name: &str,
    count: usize,
) -> Machine {
    let machine: Machine = machine(name);
    for number in 0..count {
        let _left = leftover(&machine, format!("gone-{number}").as_str());
    }
    return machine;
}

/// Reads opens,
/// stats and reads from one strace `-c` summary.
fn counts_of(summary: &Path) -> (u64, u64, u64) {
    let text: String = std::fs::read_to_string(summary).expect("the strace summary");
    let mut opens: u64 = 0;
    let mut stats: u64 = 0;
    let mut reads: u64 = 0;
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() < 5 {
            continue;
        }
        let Some(calls) = words
            .get(3)
            .and_then(|word| return word.parse::<u64>().ok())
        else {
            continue;
        };
        match *words.last().expect("the syscall name") {
            "openat" | "openat2" => opens += calls,
            "newfstatat" | "statx" | "fstat" => stats += calls,
            "read" | "getdents64" => reads += calls,
            _other => {}
        }
    }
    return (opens, stats, reads);
}

/// Counts one prepared pass child under strace.
fn count_arm(
    name: &str,
    count: usize,
) -> (u64, u64, u64) {
    let machine: Machine = measured_machine(name, count);
    let summary: PathBuf = machine.root.join("strace-summary.txt");
    let summary_word: String = summary.to_str().expect("UTF-8 summary path").to_owned();
    let strace: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::strace_the_controls_run_under::strace_program()
            .expect("strace is on PATH on the rented machine");
    let strace_word: String = strace.to_str().expect("UTF-8 strace path").to_owned();
    let arguments: [&str; 6] = [
        "-f",
        "-c",
        "-o",
        summary_word.as_str(),
        "-e",
        "trace=openat,openat2,newfstatat,statx,fstat,read,getdents64",
    ];
    let environment: [(&str, &std::ffi::OsStr); 2] = [
        (MEASURE_RUNTIME, machine.runtime.as_os_str()),
        (MEASURE_STATE, machine.state.as_os_str()),
    ];
    let _passed = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: MEASURED_CHILD,
            environment: environment.as_slice(),
            ignored: true,
            running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
                program: strace_word.as_str(),
                arguments_before_the_test_binary: arguments.as_slice(),
            }),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let counts: (u64, u64, u64) = counts_of(summary.as_path());
    remove(machine.root.as_path());
    return counts;
}

/// Runs one prepared pass in a measured child.
#[test]
#[ignore = "runs only as a measured child of measure_the_daily_pass_cost"]
fn measure_one_prepared_pass() {
    let runtime: PathBuf =
        PathBuf::from(std::env::var_os(MEASURE_RUNTIME).expect("the runtime folder"));
    let state: PathBuf = PathBuf::from(std::env::var_os(MEASURE_STATE).expect("the state folder"));
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir: runtime.as_path(),
        state_dir: Some(state.as_path()),
    };
    assert!(
        run_the_stop_units_pass_if_due(&folders, now(), &SHIPPED_LIMITS),
        "the measured pass ran"
    );
}

/// Measures one pass with none and with a hundred leftovers.
#[test]
fn measure_the_daily_pass_cost() {
    let none: (u64, u64, u64) = count_arm("measure-count-none", 0);
    let hundred: (u64, u64, u64) = count_arm("measure-count-hundred", 100);
    let mut ratios: Vec<f64> = Vec::new();
    for round in 0..9 {
        let order: [usize; 2] = if round % 2 == 0 { [0, 100] } else { [100, 0] };
        let mut pair_none: f64 = 0.0;
        let mut pair_hundred: f64 = 0.0;
        for count in order {
            let machine: Machine =
                measured_machine(format!("measure-time-{round}-{count}").as_str(), count);
            let folders: UnitFolders<'_> = machine.folders();
            let began: std::time::Instant = std::time::Instant::now();
            assert!(run_the_stop_units_pass_if_due(
                &folders,
                now(),
                &SHIPPED_LIMITS
            ));
            let nanos: f64 = began.elapsed().as_nanos() as f64;
            if count == 0 {
                pair_none = nanos;
            } else {
                pair_hundred = nanos;
            }
            remove(machine.root.as_path());
        }
        ratios.push(pair_hundred / pair_none.max(1.0));
    }
    let mut sorted: Vec<f64> = ratios.clone();
    sorted.sort_by(|a, b| return a.partial_cmp(b).expect("a ratio"));
    panic!(
        "MEASURE ratio median {:.2} range {:.2}..{:.2} all {:?}; none (opens, stats, reads)={:?}; hundred={:?}; difference=({}, {}, {})",
        sorted[sorted.len() / 2],
        sorted[0],
        sorted[sorted.len() - 1],
        ratios,
        none,
        hundred,
        hundred.0 - none.0,
        hundred.1 - none.1,
        hundred.2 - none.2
    );
}
