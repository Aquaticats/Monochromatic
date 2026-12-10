//! What:
//!  Controls of the ending a run may give a filling's clean,
//!  and of the reader that says how a filling ended.
//! Why:
//!   A control that shows what a failed filling is reported as rests on the stand-in ending the clean exactly as the runner
//! words an ending from outside its own bounds,
//! and on the reader naming the state and the words the filling came to.
//! A stand-in that ended the wrong run,
//!  or one that passed every run through and ended nothing,
//! would make such a control pass for no reason at all.
//!  The reader's own window is one record moving between two of its reads,
//! so the controls of it move the record there through the seam the reader keeps for them
//! (`run_before_each_state_read`),
//! and every one of them states the read each move comes before rather than waiting on a clock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(signalOf(standIn, ['clean'], { CARGO_BUILD_BUILD_DIR: staging })).toBe(9); expect(run(standIn, ['--version']).stdout).toContain('real');
//! ```

use crate::support_a_fillings_record_moves::{
    STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH,
    run_before_each_state_read,
};
use crate::support_fixture_directories::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_log::SERVICE_LOG_FILE;
use crate::support_observation_waiting_for_the_after_commit_work::A_RECORD_IN_FLIGHT_FOLDERS;
use crate::support_package_filling::{
    ENDED_WITH_SIGKILL,
    a_filling_that_did_not_run_to_its_end,
    a_filling_that_did_not_run_to_its_end_within,
    end_the_fills_clean_within,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// What:
///  The state names the controls plant a record in and move it through.
/// Why:
///  A control states the state it starts from and the one each move lands in,
///  and the reader answers with the same names.
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    HELD,
    PENDING,
    RECOVERING,
    state_directory,
};
/// The crate's command wait that keeps a ceiling.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
///  The status a process that ended by a signal reports,
///  which tells a stand-in ended by `SIGKILL` from one that answered.
/// Why:
///  The stand-in's own ending is the signal the runner words as an ending it did not send.
use std::os::unix::process::ExitStatusExt as _;
/// What:
///  The place names a fixture's queue and worktree are read by.
/// Why:
///  A control builds one queue and hands its places to the plant and to the reader.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The program a fixture starts,
///  which runs the stand-in's script.
/// Why:
///  A stand-in is a file the control writes and then runs.
use std::process::Command;
/// A span of time,
/// which is what bounds this file's own wait.
use std::time::Duration;

/// How long one stand-in `cargo` this file runs may take before the control ends it.
/// Why this value:
///  `PLUMBING_STEP_CEILING` is the crate's own ceiling for one quick command of a worktree repair
///  (`git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits`),
///  measured at twelve times the slowest read step of the service's 1,651 landings (9,663 ms),
///  and a stand-in cargo is one such command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TOOL_CEILING: Duration = PLUMBING_STEP_CEILING;
/// ```
const A_TOOL_CEILING: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
/// What:
///  How long a control's wait is given when its subject is what the wait says as its patience runs out.
/// Why:
///  A control that read that sentence by waiting the release's own sixty seconds would spend a minute of the suite on it.
///  Three seconds is many looks of a queue that holds one record:
///  a look reads six folders and one record of each,
///  which is tens of milliseconds even on a host other rounds are building on,
///  and the controls that must see a second look need two of them inside this window.
/// A look of a fixture whose state the page cache has dropped has been measured at hundreds of milliseconds on this host,
/// so a window of one look's cost would be a control that passes or fails by the host's disk.
const A_PATIENCE_A_CONTROL_STATES: std::time::Duration = std::time::Duration::from_secs(3);

/// What:
///  How long the thread of one control sleeps before it moves the record,
///  so the wait is already blocked on the queue when the move is made.
/// Why:
///  The watch holds the move whatever the wait was doing,
///  so this is not a window the reader has to land in:
///  a control that made the move before the wait began would prove nothing about the wake.
const BEFORE_THE_MOVE_IS_MADE: std::time::Duration = std::time::Duration::from_millis(20);

/// What a stand-in's real program is in this control:
/// it says which of its runs reached it,
/// so a run the stand-in should have passed through is told apart from one it ended.
const A_REAL_PROGRAM: &str = "#!/bin/sh\nprintf 'reached the real program: %s\\n' \"$*\"\n";

/// The fixture's own `cargo` name,
/// which the stand-in takes over.
fn cargo_in(fixture: &Fixture) -> PathBuf {
    return fixture.root.join("bin/cargo");
}

/// What:
///  The end of a run of a stand-in `cargo`,
///  with standard error kept for the failure.
/// # Panics
///  When the program cannot be started.
fn run_cargo(
    fixture: &Fixture,
    arguments: &[&str],
    build_directory: Option<&str>,
) -> std::process::Output {
    let mut command: Command = Command::new(cargo_in(fixture));
    command
        .args(arguments)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.root.join("home"));
    if let Some(staging) = build_directory {
        command.env(
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::BUILD_DIRECTORY_VARIABLE,
            staging,
        );
    }
    // What: `output_of_within_bound` waits for the stand-in and ends it at this file's own bound.
    // Why:  `.output()` waits with no end, and a stand-in that never answers must fail this control;
    //  `A_TOOLS_PATIENCE` is this file's own figure for one tool of a filling,
    //  and `PLUMBING_STEP_CEILING` is the crate's ceiling for one quick command of a worktree (`wait_ceilings`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outputOfWithinBound(command, A_TOOL_CEILING);
    // ```
    return output_of_within_bound(&mut command, A_TOOL_CEILING)
        .expect("the stand-in cargo runs and ends within the crate's ceiling for one command");
}

/// What:
///  A stand-in ends a filling's clean with `SIGKILL`,
/// fails the resolution that follows it,
///  and is the real program for every other run.
/// Why:
///   This is the ending the gate's line names (`stopped by signal 9`) and the state it leaves (nothing displaced),
/// so each of the three runs is asserted:
/// the stand-in's own words end by the signal whatever it was doing,
/// a run of the real program is passed through untouched before that,
/// and the resolution after a killed clean is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['--version']).stdout).toContain('reached the real program'); expect(signalOf(run(['clean'], staging))).toBe(9); expect(run(['metadata']).status).toBe(101);
/// ```
#[test]
fn a_fillings_clean_ends_with_the_signal_and_every_other_run_reaches_the_real_program() {
    let fixture: Fixture = fixture("filling-clean-ended");
    let real: PathBuf = fixture.root.join("real-cargo");
    executable(real.as_path(), A_REAL_PROGRAM.as_bytes());
    std::fs::create_dir_all(fixture.root.join("bin")).expect("the fixture's bin directory");
    std::os::unix::fs::symlink(real.as_path(), cargo_in(&fixture))
        .expect("the fixture's Cargo link");
    end_the_fills_clean_within(&fixture, Some(ENDED_WITH_SIGKILL));
    // A run that is not the filling's clean is the real program's, and it says so.
    let passed: std::process::Output = run_cargo(&fixture, &["--version"], None);
    assert!(
        passed.status.success(),
        "a run that is not a filling's clean reaches the real program: {:?}",
        passed.status
    );
    assert!(
        String::from_utf8_lossy(passed.stdout.as_slice())
            .contains("reached the real program: --version"),
        "the real program is the one that ran: {}",
        String::from_utf8_lossy(passed.stdout.as_slice())
    );
    // A clean of a build directory that is not a filling's staging copy is passed through as well.
    let elsewhere: std::process::Output = run_cargo(
        &fixture,
        &["clean", "--locked"],
        Some(
            fixture
                .root
                .join("worktree/target")
                .to_str()
                .expect("utf-8"),
        ),
    );
    assert!(
        elsewhere.status.success(),
        "a clean of a worktree's own build directory is the real program's: {:?}",
        elsewhere.status
    );
    // The filling's clean is the one that ends by the signal, which is the ending the runner words `stopped by signal 9`.
    let staging: PathBuf = fixture.root.join("deeper/stale").join(format!(
        "target{}",
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::STAGING_SUFFIX
    ));
    let killed: std::process::Output = run_cargo(
        &fixture,
        &["clean", "--locked", "--package", "app"],
        Some(staging.to_str().expect("utf-8")),
    );
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the filling's clean ends with the signal the runner reports as its own kind of ending: {:?}",
        killed.status
    );
    // The resolution after that clean is refused, which is the second half of the gate's line: nothing displaced, nothing kept.
    let resolved: std::process::Output = run_cargo(
        &fixture,
        &["metadata", "--offline", "--format-version", "1"],
        None,
    );
    assert_eq!(
        resolved.status.code(),
        Some(101),
        "the resolution after a killed clean is refused: {:?} {}",
        resolved.status,
        String::from_utf8_lossy(resolved.stderr.as_slice())
    );
}

/// What:
///  A run that asks for no ending keeps the fixture's Cargo exactly as the fixture linked it.
/// Why:
///   Every run of the suite whose variable is unset must reach the toolchain's Cargo,
/// and a stand-in written by accident would end the clean of a filling some other control waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheFillsCleanWithin(fixture, undefined); expect(readlink(bin/cargo)).toBe(real);
/// ```
#[test]
fn a_run_that_asks_for_no_ending_keeps_the_real_cargo_linked() {
    let fixture: Fixture = fixture("filling-clean-not-ended");
    let real: PathBuf = fixture.root.join("real-cargo");
    executable(real.as_path(), A_REAL_PROGRAM.as_bytes());
    std::fs::create_dir_all(fixture.root.join("bin")).expect("the fixture's bin directory");
    std::os::unix::fs::symlink(real.as_path(), cargo_in(&fixture))
        .expect("the fixture's Cargo link");
    end_the_fills_clean_within(&fixture, None);
    assert_eq!(
        std::fs::read_link(cargo_in(&fixture))
            .expect("the fixture's Cargo is still the link it was"),
        real,
        "a run that asks for no ending leaves the real Cargo linked"
    );
    let passed: std::process::Output = run_cargo(&fixture, &["--version"], None);
    assert!(
        passed.status.success(),
        "the real program still answers: {:?}",
        passed.status
    );
}

/// What:
///  One repository's queue holding one worktree's prewarm record,
///  and the places a control reads it by.
/// Why:
///   Every control of the wait differs only in the state its record stands in and the reads its moves come before,
/// so the queue,
/// the record and the worktree are made once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queue: AQueue = aQueueHoldingAFilling('filling-held-then-done', 'held');
/// ```
struct AQueue {
    /// The fixture the queue,
    /// the repository and the worktree are under.
    fixture: Fixture,
    /// The repository's Git directory,
    /// where the queue lives.
    git_dir: PathBuf,
    /// The worktree whose filling the record names.
    worktree: PathBuf,
    /// The work directory whose states are folders.
    work: PathBuf,
    /// The record's own name,
    /// which every state holds it under.
    id: String,
}

/// What:
///  A fixture holding one repository whose queue holds one prewarm record for one worktree,
///  in `state`.
/// Why:
///   The record is queued the way the add queues it (`enqueue`) and then moved where the control's subject needs it,
///  so the queue the wait reads is one the product's own writer made.
/// # Panics
///  When a folder cannot be made or the record cannot be moved into its state.
fn a_queue_holding_a_filling(
    label: &str,
    state: &str,
) -> AQueue {
    let fixture: Fixture = fixture(label);
    let git_dir: PathBuf = fixture.root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the repository's Git directory");
    let worktree: PathBuf = fixture.root.join("deeper/stale");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    // The record an add hands the service for this worktree's filling.
    let item: WorkItem = WorkItem {
        kind: WorkKind::Prewarm,
        repository: worktree.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from(git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::PREWARM_REFERENCE),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::from("[]"),
        created: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport: false,
    };
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir.as_path());
    enqueue(work.as_path(), &item).expect("the record is queued");
    let id: String = item.id();
    if state != PENDING {
        let into: PathBuf = state_directory(work.as_path(), state);
        std::fs::create_dir_all(into.as_path()).expect("the state the record moves into");
        std::fs::rename(
            state_directory(work.as_path(), PENDING).join(id.as_str()),
            into.join(id.as_str()),
        )
        .expect("the record moves into its state");
    }
    return AQueue {
        fixture,
        git_dir,
        worktree,
        work,
        id,
    };
}

/// What:
///  One move a control's step makes before a numbered read of the wait.
/// Why a table and not a rule:
///  the wait's window is a record moving between two of its reads,
///  so a control has to say which read each move comes before;
///  the same table then holds for any order the wait reads its states in.
struct AMove {
    /// The ordinal of the read it comes before,
    /// counted from one across every look of one wait.
    at: usize,
    /// The state the record must stand in,
    /// or the move is not made.
    from: &'static str,
    /// The state it is moved into.
    to: &'static str,
}

thread_local! {
    /// The queue a control's step moves one record in,
    /// and the record's name,
    /// which no step of an ordinary run holds.
    static THE_RECORD_A_STEP_MOVES: std::cell::RefCell<Option<(PathBuf, String)>> = const { std::cell::RefCell::new(None) };
    /// The moves that control makes,
    /// by the read they come before.
    static THE_MOVES: std::cell::RefCell<&'static [AMove]> = const { std::cell::RefCell::new(&[]) };
    /// The states the wait has been given by the step since the control planted its moves,
    /// in the order it read them.
    static THE_STATES_READ: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What:
///  Make the control's moves for the state about to be read,
///  and note that read.
/// Why:
///  `take_entry`,
/// `recover` and a settlement move a record between two states,
///  and the wait's own window is a record moving between two of its reads;
///  the read that follows this step is the one that meets the record where the move put it,
///  and the states the step was given are the order the wait read them in.
fn make_the_plants_moves(state: &str) {
    let read: usize = THE_STATES_READ.with(|read| {
        read.borrow_mut().push(String::from(state));
        return read.borrow().len();
    });
    let held: Option<(PathBuf, String)> = THE_RECORD_A_STEP_MOVES.with(|step| {
        return step.borrow().clone();
    });
    let Some((work, name)) = held else {
        return;
    };
    let moves: &'static [AMove] = THE_MOVES.with(|tabled| {
        return *tabled.borrow();
    });
    for one in moves.iter().filter(|one| {
        return one.at == read;
    }) {
        let standing: PathBuf = work.join(one.from).join(name.as_str());
        if !standing.is_file() {
            continue;
        }
        let _moved = std::fs::rename(standing.as_path(), work.join(one.to).join(name.as_str()));
    }
}

/// What:
///  Install the step that makes `moves` on `work`'s record `id`,
///  and forget the reads of an earlier control.
/// Why:
///  A control's window is the read each move comes before,
/// so the plant states the table and the step counts the reads it is given.
fn plant(
    moves: &'static [AMove],
    work: &Path,
    id: &str,
) {
    THE_RECORD_A_STEP_MOVES.with(|step| {
        *step.borrow_mut() = Some((work.to_path_buf(), id.to_owned()));
    });
    THE_MOVES.with(|held| {
        *held.borrow_mut() = moves;
    });
    THE_STATES_READ.with(|read| {
        read.borrow_mut().clear();
    });
    run_before_each_state_read(Some(make_the_plants_moves));
}

/// What:
///  Take the planted step away and answer the states the wait read under it,
///  in the order it read them.
/// Why:
///  A control that states where the wait looked needs those reads,
///  and the step must not outlive the control that planted it.
fn take_the_plant_away() -> Vec<String> {
    run_before_each_state_read(None);
    let read: Vec<String> = THE_STATES_READ.with(|states| {
        return states.borrow().clone();
    });
    THE_RECORD_A_STEP_MOVES.with(|step| {
        *step.borrow_mut() = None;
    });
    THE_MOVES.with(|held| {
        *held.borrow_mut() = &[];
    });
    THE_STATES_READ.with(|states| {
        states.borrow_mut().clear();
    });
    return read;
}

/// What:
///  The states one look of the wait reads,
///  which is the length a control counts looks by.
/// Why:
///  A control that states how many looks a wait made compares its reads with this,
///  so the count is derived from the order and never typed twice.
fn one_look() -> usize {
    return STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH.len();
}

/// What:
///  A filling whose record stands in `failed` is a failure that quotes the service's own words,
///  and one that settled in `done` is none.
/// Why:
///   This is the sentence a person reads instead of an empty folder,
/// so it must name where the record stands and carry the line the service wrote about this worktree:
/// a sentence that named the bytes without the reason is the failure the gate of 2026-11-15T06:00-05:00 printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(said).toContain('failed'); expect(said).toContain('could not be filled'); move(record, 'done'); expect(said).toBeUndefined();
/// ```
#[test]
fn a_filling_that_did_not_run_to_its_end_quotes_where_it_stands_and_what_the_service_said() {
    let queue: AQueue = a_queue_holding_a_filling("filling-outcome", PENDING);
    let worktree: &Path = queue.worktree.as_path();
    // The service's own line about this filling, as its log keeps it.
    let line: String = format!(
        "monochromatic-git-policy-cli-service: the Cargo build directory of {} could not be filled: the copy of {}/target.monochromatic-prewarm could not be cleaned (stopped by signal 9: ) at_ms=1\n",
        worktree.join("target").display(),
        worktree.display()
    );
    std::fs::write(queue.fixture.root.join(SERVICE_LOG_FILE), line.as_bytes())
        .expect("the service's log");
    // The state a consumer that gave up on a filling leaves it in.
    std::fs::create_dir_all(state_directory(queue.work.as_path(), FAILED).as_path())
        .expect("the failed state");
    std::fs::rename(
        state_directory(queue.work.as_path(), PENDING).join(queue.id.as_str()),
        state_directory(queue.work.as_path(), FAILED).join(queue.id.as_str()),
    )
    .expect("the record moves to failed");
    let said: String =
        a_filling_that_did_not_run_to_its_end(&queue.fixture, queue.git_dir.as_path(), worktree)
            .expect("a filling whose record failed did not run to its end");
    assert!(
        said.contains(FAILED),
        "the sentence names where the record stands: {said}"
    );
    assert!(
        said.contains("could not be filled"),
        "the sentence quotes the service's own reason: {said}"
    );
    assert!(
        said.contains("stopped by signal 9"),
        "and how the clean ended: {said}"
    );
    // The same record settled in `done` is a filling that ran to its end, and a control reads its bytes.
    std::fs::create_dir_all(state_directory(queue.work.as_path(), DONE).as_path())
        .expect("the done state");
    std::fs::rename(
        state_directory(queue.work.as_path(), FAILED).join(queue.id.as_str()),
        state_directory(queue.work.as_path(), DONE).join(queue.id.as_str()),
    )
    .expect("the record settles");
    assert!(
        a_filling_that_did_not_run_to_its_end(&queue.fixture, queue.git_dir.as_path(), worktree)
            .is_none(),
        "a record that settled in done is a filling that ran to its end"
    );
}

/// What:
///  A record that settles while a look reads the queue is seen settled by that same look,
///  and is never reported as a filling that stood in no state.
/// Why:
///   The gate of 2026-11-22 printed `its record stands in no state of the work directory` for a filling that was settling:
/// the look read the settled state first,
/// the record moved into it after that read,
/// and every later read found its own state empty.
/// This control plants that move before the look's second read,
/// so the message comes on demand with no host load and no timing luck,
/// and it states which look saw the record settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moveAt(2, 'pending', 'done'); expect(reader()).toBeUndefined(); expect(looks).toBe(1);
/// ```
#[test]
fn a_record_that_settles_while_a_look_reads_the_queue_is_seen_settled_by_that_look() {
    let queue: AQueue = a_queue_holding_a_filling("filling-settles-while-a-look-reads", PENDING);
    plant(
        &[AMove {
            at: 2,
            from: PENDING,
            to: DONE,
        }],
        queue.work.as_path(),
        queue.id.as_str(),
    );
    let said: Option<String> = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    );
    let read: Vec<String> = take_the_plant_away();
    assert!(
        said.is_none(),
        "a filling that settled in done while a look read the queue ran to its end: {said:?}"
    );
    assert!(
        read.len() <= one_look(),
        "one look met the record settled in done and read {} states, where a look reads {}; the settled state comes after \
         the states a claim moves through, so a record that settles during a look lands in a state that look has not read \
         yet: {read:?}",
        read.len(),
        one_look()
    );
}

/// What:
///  A filling the queue still holds is waited for,
/// not called a failure:
///  a record in `held` that settles in `done` before the wait's first read is a filling that ran.
/// Why:
///   The gate's own control put the record in `held` and moved it into `done` from a thread that slept 200 ms,
/// so it met this window only when that thread was stalled:
/// once in a whole container gate,
/// at test 9342 of 9908 (issue 6348).
/// The move here comes from the control's step at a stated read,
/// so the window is met on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moveAt(1, 'held', 'done'); expect(reader()).toBeUndefined();
/// ```
#[test]
fn a_filling_the_queue_holds_is_waited_for_rather_than_called_a_failure() {
    let queue: AQueue = a_queue_holding_a_filling("filling-held-then-done", HELD);
    plant(
        &[AMove {
            at: 1,
            from: HELD,
            to: DONE,
        }],
        queue.work.as_path(),
        queue.id.as_str(),
    );
    let said: Option<String> = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    );
    let read: Vec<String> = take_the_plant_away();
    assert!(
        said.is_none(),
        "a filling the queue held while it ran and settled in done did not fail: {said:?}"
    );
    assert!(
        queue.work.join(DONE).join(queue.id.as_str()).is_file(),
        "the record the control moved stands in done, where the wait read it settled: {read:?}"
    );
}

/// What:
///  A record that settles while the wait is asleep is woken by the move,
///  and the look that follows finds it settled.
/// Why:
///   A record can move between two looks,
/// and no order closes that:
/// the wait is woken by the queue's own event,
/// so the move is seen whatever a thread's stall did to the look before it.
/// The thread here sleeps 20 ms so the wait is already blocked when the move is made;
/// the watch holds the move,
/// so no window of the reader is being guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// after(20, () => move(record, 'held', 'done')); expect(reader()).toBeUndefined();
/// ```
#[test]
fn a_record_that_settles_while_the_wait_is_asleep_is_woken_by_the_move() {
    let queue: AQueue = a_queue_holding_a_filling("filling-settles-while-the-wait-sleeps", HELD);
    let from: PathBuf = queue.work.join(HELD).join(queue.id.as_str());
    let into: PathBuf = queue.work.join(DONE).join(queue.id.as_str());
    let mover = std::thread::spawn(move || {
        std::thread::sleep(BEFORE_THE_MOVE_IS_MADE);
        std::fs::create_dir_all(into.parent().expect("the done state's folder"))
            .expect("the done state");
        std::fs::rename(from.as_path(), into.as_path()).expect("the record settles");
    });
    let said: Option<String> = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    );
    mover
        .join()
        .expect("the thread that settles the record ends");
    assert!(
        said.is_none(),
        "a record that settled while the wait was asleep is a filling that ran: {said:?}"
    );
    assert!(
        queue.work.join(DONE).join(queue.id.as_str()).is_file(),
        "the record the control moved stands in done"
    );
}

/// What:
///  A record a recovery moves back into a state a look has already read is seen by the next look,
///  and a wait that runs out on it says the record is still open in that state.
/// Why:
///   An order closes the moves that go forward and no order closes a move that goes back,
/// so the wait looks again rather than answer,
/// and this is the control that fails when a look which found nothing is taken for an answer.
///  A reader that reported that look would print the sentence the gate of 2026-11-22 printed,
/// so the state named here is what a person reads instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moveAt(4, 'claimed', 'recovering'); const said = readerWithin(300); expect(said).toContain('recovering'); expect(said).toContain('still open');
/// ```
#[test]
fn a_record_a_recovery_moves_back_is_seen_by_the_next_look_and_reported_still_open() {
    let queue: AQueue = a_queue_holding_a_filling("filling-moves-back", CLAIMED);
    plant(
        &[AMove {
            at: 4,
            from: CLAIMED,
            to: RECOVERING,
        }],
        queue.work.as_path(),
        queue.id.as_str(),
    );
    let said: String = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    )
    .expect("a record still open when the wait ran out is reported");
    let read: Vec<String> = take_the_plant_away();
    assert!(
        read.len() > one_look(),
        "the look that found nothing looked again, and the wait read {} states where one look reads {}: {read:?}",
        read.len(),
        one_look()
    );
    assert!(
        said.contains(RECOVERING),
        "the next look named the state the record moved back into: {said}"
    );
    assert!(
        said.contains("still open"),
        "the sentence says the record is still open where the wait ran out: {said}"
    );
}

/// What:
///  A record a producer holds is met by the look's first read,
///  and a wait that runs out with it still held names that state and says it is still open.
/// Why:
///   `held` is read first because a producer promotes a held record into `pending` and settles one in `done`,
/// and this control pins that:
/// a look that read the settled states first read three states before it met this record.
/// The sentence is what a person reads about a filling that did not finish,
/// so it says the record is still open rather than give a verdict the wait did not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = readerWithin(300); expect(said).toContain('held'); expect(said).toContain('still open'); expect(read[0]).toBe('held');
/// ```
#[test]
fn a_record_a_producer_holds_is_met_by_the_first_read_and_reported_still_open() {
    let queue: AQueue = a_queue_holding_a_filling("filling-held-until-the-wait-runs-out", HELD);
    plant(&[], queue.work.as_path(), queue.id.as_str());
    let said: String = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    )
    .expect("a record still open when the wait ran out is reported");
    let read: Vec<String> = take_the_plant_away();
    assert_eq!(
        read.first().map(String::as_str),
        Some(HELD),
        "the look met the record at its first read, because the state a producer holds is the first the look reads: {read:?}"
    );
    // What: the sentence as a person reads it, in the log of the run that proved it.
    // Why:  the sentence is the whole of what a person meets of a filling that did not finish, so a reader of a run can
    //       read it without a control having to fail.
    println!("a filling still to come, as a person reads it: {said}");
    assert!(
        said.contains(HELD),
        "the sentence names the state the record stands in: {said}"
    );
    assert!(
        said.contains("still open"),
        "the sentence says the record is still open where the wait ran out: {said}"
    );
}

/// What:
///  The name in the work directory a control hides the record under,
///  which no state folder holds and no release writer makes.
/// Why:
///  The control below needs a record the queue keeps moving out of its states and back,
///  and a record outside every state folder is the stand-in for a queue that moves one under every look.
const HIDDEN_UNDER_THE_LOOK: &str = "under-the-look";

/// What:
///  Hide the record before each look's first read and put it back into `held` before the look's last read.
/// Why:
///  A record that leaves the queue before a look reads it and returns after the look has passed `held` is one no look
///  can see,
///  while the queue still holds it and still moves it:
///  that is the queue a wait runs out on without ever naming a state.
fn keep_the_record_moving_under_the_look(state: &str) {
    let read: usize = THE_STATES_READ.with(|read| {
        read.borrow_mut().push(String::from(state));
        return read.borrow().len();
    });
    let held: Option<(PathBuf, String)> = THE_RECORD_A_STEP_MOVES.with(|step| {
        return step.borrow().clone();
    });
    let Some((work, name)) = held else {
        return;
    };
    let hidden: PathBuf = work.join(HIDDEN_UNDER_THE_LOOK);
    let in_held: PathBuf = work.join(HELD).join(name.as_str());
    // What: where in the look this read stands, counted from zero.
    // Why:  the record leaves before the look's first read and comes back before its last,
    //       so the two moves are stated by the look's own length.
    let within: usize = (read - 1) % one_look();
    if within == 0 {
        let _moved = std::fs::rename(in_held.as_path(), hidden.as_path());
    }
    if within == one_look() - 1 {
        let _moved = std::fs::rename(hidden.as_path(), in_held.as_path());
    }
}

/// What:
///  Install the step that keeps the record moving under every look.
/// Why:
///  The plant above needs the same queue and record the moves table's plant is handed,
///  and the look's own reads to count.
fn plant_a_record_the_queue_keeps_moving(
    work: &Path,
    id: &str,
) {
    THE_RECORD_A_STEP_MOVES.with(|step| {
        *step.borrow_mut() = Some((work.to_path_buf(), id.to_owned()));
    });
    THE_MOVES.with(|held| {
        *held.borrow_mut() = &[];
    });
    THE_STATES_READ.with(|read| {
        read.borrow_mut().clear();
    });
    run_before_each_state_read(Some(keep_the_record_moving_under_the_look));
}

/// What:
///  One look reads every state,
///  in the order a record moves through them.
/// Why:
///   The order is what makes a move that goes forward land in a state the look has not read yet,
/// and the controls that plant a move state their read by it.
/// A queue no state of which holds the record is the one case where a look reads all six before it answers,
/// so the states the step was given are the whole order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(read).toEqual(statesInTheOrderARecordMoves);
/// ```
#[test]
fn a_look_reads_the_states_in_the_order_a_record_moves_through_them() {
    let queue: AQueue = a_queue_holding_a_filling("filling-read-order", PENDING);
    // The record is taken out of the queue, so one look reads every state before it answers.
    std::fs::remove_file(state_directory(queue.work.as_path(), PENDING).join(queue.id.as_str()))
        .expect("the record goes");
    plant(&[], queue.work.as_path(), queue.id.as_str());
    let said: String = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    )
    .expect("a filling whose record no state holds did not run to its end");
    let read: Vec<String> = take_the_plant_away();
    let the_order: Vec<String> = STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH
        .iter()
        .map(|state| {
            return String::from(*state);
        })
        .collect();
    assert_eq!(
        read, the_order,
        "one look read every state, in the order a record moves through them: {said}"
    );
}

/// What:
///  The order a look reads the claimed states in is the order the wait for the after-commit work reads them in.
/// Why:
///   The two waits of one queue must miss the same moves of a claim,
/// and the wait for the after-commit work misses the moves its own order lets through (`A_RECORD_IN_FLIGHT_FOLDERS`).
/// A reader whose claimed states came in another order would read one queue in two orders and miss others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(statesInTheOrderARecordMoves.filter((s) => inFlight.includes(s))).toEqual(inFlight);
/// ```
#[test]
fn the_order_a_look_reads_the_claimed_states_in_is_the_order_the_after_commit_work_is_read_in() {
    let read: Vec<&str> = STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH
        .iter()
        .copied()
        .filter(|state| {
            return A_RECORD_IN_FLIGHT_FOLDERS.contains(state);
        })
        .collect();
    assert_eq!(
        read, A_RECORD_IN_FLIGHT_FOLDERS,
        "the claimed states are read in the order the wait for the after-commit work reads them, so the two waits of this \
         queue miss the same moves of a claim"
    );
}

/// What:
///  A wait that never found the record says that no look found it,
///  and does not report the queue's word for a record that is nowhere as a verdict about the filling.
/// Why:
///   The sentence is what a person reads about a filling that did not finish,
/// so it has to say what the wait saw:
/// a record a producer refused is taken out of the queue without being settled,
/// and a sentence about a filling that never ran must not read as one that may still run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// remove(record); const said = readerWithin(300); expect(said).toContain('at any look the wait made');
/// ```
#[test]
fn a_wait_that_never_found_the_record_says_which_looks_it_made() {
    let queue: AQueue = a_queue_holding_a_filling("filling-never-handed-over", PENDING);
    // The record the add would have written is taken away, as a refused hold is taken out of the queue.
    std::fs::remove_file(state_directory(queue.work.as_path(), PENDING).join(queue.id.as_str()))
        .expect("the record goes");
    let said: String = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    )
    .expect("a filling whose record no state holds did not run to its end");
    println!("a filling whose record no state holds, as a person reads it: {said}");
    assert!(
        said.contains("at any look the wait made"),
        "the sentence says that no look found the record rather than that the queue gave it a verdict: {said}"
    );
    assert!(
        !said.contains("still open"),
        "a record no state holds at any look of the wait is no filling that may yet run: {said}"
    );
}

/// What:
///  A wait that runs out while the queue keeps moving its record under every look says the record is still open,
///  and does not give the verdict that no state holds it.
/// Why:
///  The queue here holds the record the whole time and moves it out of and back into a state around every look:
///  no look can name a state,
///  and no look is quiet,
///  which is the one schedule a plant of a single move cannot reach.
///  The sentence a person reads must say that the record is still open rather than that no state of the queue holds it,
///  because the queue does hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hideBeforeEveryLook(); const said = readerWithin(300); expect(said).toContain('still open'); expect(said).toContain('every look of the wait');
/// ```
#[test]
fn a_wait_that_runs_out_on_a_record_the_queue_keeps_moving_says_it_is_still_open() {
    let queue: AQueue = a_queue_holding_a_filling("filling-moves-under-every-look", HELD);
    plant_a_record_the_queue_keeps_moving(queue.work.as_path(), queue.id.as_str());
    let said: String = a_filling_that_did_not_run_to_its_end_within(
        &queue.fixture,
        queue.git_dir.as_path(),
        queue.worktree.as_path(),
        A_PATIENCE_A_CONTROL_STATES,
    )
    .expect("a record still open when the wait ran out is reported");
    let read: Vec<String> = take_the_plant_away();
    assert!(
        read.len() > one_look(),
        "the queue moved the record under more than one look, and the wait read {} states where one look reads {}: {read:?}",
        read.len(),
        one_look()
    );
    assert!(
        said.contains("still open"),
        "the sentence says the record is still open where the wait ran out: {said}"
    );
    assert!(
        said.contains("every look of the wait"),
        "the sentence says the queue moved the record under every look: {said}"
    );
    assert!(
        !said.contains("at any look the wait made"),
        "a queue that holds the record and moves it is no queue without the record: {said}"
    );
    assert!(
        queue.work.join(HELD).join(queue.id.as_str()).is_file(),
        "the record the queue kept moving stands in held once the wait is over"
    );
}
