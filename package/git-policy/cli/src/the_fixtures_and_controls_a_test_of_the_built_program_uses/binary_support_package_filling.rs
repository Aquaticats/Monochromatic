//! What:
//!  The filling a new worktree's copied build state is given by the commit service,
//!  and the ending a control may give it.
//! Why:
//!   The add stages the worktree's copied state and hands the filling to the service,
//! which cleans the worktree's own crates out of a staging copy and publishes it (`package_repair_prewarm_job.rs`).
//! A filling whose clean is ended before it takes anything keeps nothing,
//! and at the gate of 2026-11-15T06:00-05:00 one was ended by a signal 9 from outside the tool's own runner
//! (`real_cargo_leaves_a_stale_lockfile_as_checked_out`).
//!  A control cannot produce that ending by waiting:
//!  the runner words its own ceiling and its own quiet window as `CeilingReached` and `TimedOut`,
//!  and only a signal it did not send is worded `stopped by signal <n>`
//! (`package_repair_command.rs`,
//!  `run_tool_reaping`).
//! So the one ending a control needs a stand-in for is here,
//! beside the reader that says how a filling ended,
//! and it is asked for by name,
//!  so a run that does not ask for it never meets it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ending = process.env.CLI_GIT_TEST_ONLY_FILL_CLEAN; // 'killed' in the runs that end a filling's clean
//! ```

/// What:
///  The states of the work directory a look reads,
///  in the order a record moves through them,
///  imported so the look and the controls that plant a move read one order.
/// Why:
///  A look that named the states itself could read them in one order while the table that says why they are in that order
///  named another.
use crate::support_a_fillings_record_moves::{
    STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH,
    TheRecordsMoves,
    before_a_state_read,
};
/// What:
///  The fixture a reader is handed,
///  whose log carries the service's words about a filling.
/// Why:
///  The reader quotes those words in the sentence it answers,
///  so it needs the fixture and not only the queue.
use crate::support_fixture_service::Fixture;
/// What:
///  The state names the reader answers with and the two that settle a filling.
/// Why:
///  A record in `done` is a filling that ran,
///  one in `failed` is a filling the service gave up on,
///  and the other four are work that may yet run.
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
};
/// What:
///  The place names the queue and the worktree are given by.
/// Why:
///  A reader reads one work directory for one worktree.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The pause between two looks of the wait and the moment it began,
///  as a `Duration` and an `Instant`.
/// Why:
///  A wait that keeps a patience needs the length of a pause and the moment its patience started.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The ending a filling's clean is given,
///  when a control asks for one.
/// Why:
///   The runner words a tool that ended by a signal from outside its own ceiling and quiet window as
/// `stopped by signal <n>`,
/// which is how the gate's own line words the clean of the filling it could not finish,
/// and no wait of a control reaches that wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FILLS_CLEAN_ENDING_VARIABLE = 'CLI_GIT_TEST_ONLY_FILL_CLEAN';
/// ```
pub const A_FILLS_CLEAN_ENDING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_FILL_CLEAN";

/// The one ending a control may name:
/// the clean ends itself with `SIGKILL`,
/// which the runner reports exactly as it reports a signal from outside its own bounds.
pub const ENDED_WITH_SIGKILL: &str = "killed";

/// The other ending a control may name:
/// the filling's clean works for `A_SLOW_FILLS_CLEAN_SECONDS` before it is the real Cargo.
/// Why:
///  A filling that fails at once settles at once,
/// so it cannot say whether a control waits for a filling that is still working.
/// One that works for seconds can:
/// a run of the control that reads the displaced bytes only after the sleep is a
/// run whose wait covers a filling in progress,
/// which is what tells the control's own teardown apart from the machine as the sender of a signal at the gate.
pub const SLOW_FILLS_CLEAN: &str = "slow";

/// How long a filling's clean is made to work when a run asks for [`SLOW_FILLS_CLEAN`].
///  Eight seconds is more than every other step of the control takes together,
///  so a run that waited for it is told apart from one that read the folder while the filling still worked.
pub const A_SLOW_FILLS_CLEAN_SECONDS: u32 = 8;

/// What:
///  How many seconds a reader waits for the service's own words about a filling it did not finish.
/// Why:
///   The service writes that line before it answers the record's verdict,
/// and the line reaches the fixture's log through a thread that copies the service's error stream,
/// so a control that reads the log the moment the record settles can be a moment early.
/// Five seconds is far past a copy the machine is not stalled in,
///  and a wait that ends without the line still says what the record came to.
pub const A_FILLINGS_WORDS_PATIENCE: Duration = Duration::from_secs(5);

/// What:
///  The pause between two looks of the wait the reader keeps.
/// Why:
///  A look that found nothing is a look that saw the queue move,
/// so the next look comes after a pause that keeps a queue moving under a reader from costing this process a core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_PAUSE = 20; // ms
/// ```
const LOOK_PAUSE: Duration = Duration::from_millis(20);

/// What:
///  The sentence a control fails with when the worktree's filling did not run to its end,
///  or nothing when it did.
/// Why:
///   A filling that did not run to its end never displaced a byte,
/// so a control that reads the bytes a clean displaced must read first whether the filling ran:
/// at the gate of 2026-11-15T06:00-05:00 this control failed with `the bytes the clean displaced were not kept: []`
/// for a filling that was still in the queue when it looked,
/// and the fill's own reason,
///  which the service wrote a moment later,
///  never reached the person.
///  So a record the queue still holds is waited for,
///  within `SERVICE_WORK_PATIENCE`,
/// because the states that mean "still to come" are not the three the commit cases wait on:
/// a producer holds a record in `held` until it approves it,
/// a claim stands in `recovering` and then in `claimed` while the drain runs it,
/// and a control that counted only `pending`,
///  `claimed` and `recovering` read an empty folder in the window a record moves between two of them.
/// The sentence then names where the record stands and quotes the service's words about this worktree,
/// which is the whole of what a reader needs to know why nothing is there.
///  A look that found the record in no state is no answer:
/// a record stands in exactly one state at every moment,
/// and a rename is atomic,
/// so such a look saw the record move rather than a queue without it,
/// and the wait looks again unless the watch it keeps proves that nothing moved while it read.
/// Only the settled state,
/// a state the queue gave up on,
/// or a state the wait named ends it before its patience runs out,
/// and a wait that runs out says the record is still open rather than give a verdict it did not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = aFillingThatDidNotRunToItsEnd(fixture, gitDir, worktree); // undefined when the record settled in done
/// ```
pub fn a_filling_that_did_not_run_to_its_end(
    fixture: &Fixture,
    git_dir: &Path,
    worktree: &Path,
) -> Option<String> {
    return a_filling_that_did_not_run_to_its_end_within(
        fixture,
        git_dir,
        worktree,
        crate::support_observation_waiting_for_the_after_commit_work::SERVICE_WORK_PATIENCE,
    );
}

/// What:
///  `a_filling_that_did_not_run_to_its_end` with the patience the wait keeps given,
///  so a control reaches what the wait says as its patience runs out without spending the whole of it.
/// Why:
///   The sentence a wait that ran out answers is the whole of what a person reads about a filling that did not finish,
/// and a control that proved it by waiting the release's own sixty seconds would spend a minute of the suite to read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = aFillingThatDidNotRunToItsEndWithin(fixture, gitDir, worktree, patience);
/// ```
pub fn a_filling_that_did_not_run_to_its_end_within(
    fixture: &Fixture,
    git_dir: &Path,
    worktree: &Path,
    patience: Duration,
) -> Option<String> {
    let work: PathBuf = git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir);
    let standing: Standing = the_standing_the_wait_found(work.as_path(), worktree, patience);
    if matches!(standing, Standing::Done) {
        return None;
    }
    // What: where the record stood when the wait answered, and whether the filling's end is still open.
    // Why:  a record the wait still saw open is reported as open, and only a record the queue settled is reported as the
    //       verdict it stands in.
    let (where_it_stands, still_open): (String, bool) = match standing {
        Standing::Done => (String::from(DONE), false),
        Standing::GivenUp(state) => (format!("{state} of {}", work.display()), false),
        Standing::Open(state) => (
            format!(
                "{state} of {}, where it was still to come when the wait ran out",
                work.display()
            ),
            true,
        ),
        Standing::Nowhere => (
            format!("no state of {} at any look the wait made", work.display()),
            false,
        ),
        Standing::StillOpen => (
            format!(
                "no state the last look of {} read: the queue moved a record under every look of the wait",
                work.display()
            ),
            true,
        ),
    };
    let ended: &str = match still_open {
        true => {
            "did not run to its end within the wait for it, so whether it ran is still open, and no byte of it can be read yet"
        }
        false => "did not run to its end",
    };
    let said: String = match the_services_words(fixture, worktree) {
        Some(words) => format!("the service said: {words}"),
        None => String::from("the service wrote nothing about it in its log"),
    };
    return Some(format!(
        "the filling of {} {ended}: its record stands in {where_it_stands}, whose queue holds {}, and {said}. The build directory the filling publishes was left as it was carried, and the next add fills it",
        worktree.display(),
        crate::support_observation_waiting_for_the_after_commit_work::work_listing(work.as_path()),
    ));
}

/// What:
///  Where one worktree's filling stands in its queue,
///  and whether the wait saw it end at all.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Standing {
    /// Its record settled in `done`:
    /// the service ran the filling to its end.
    Done,
    /// Its record stands where the queue keeps work it gave up on,
    /// named.
    GivenUp(&'static str),
    /// Its record stands in a state that may yet run,
    /// named.
    Open(&'static str),
    /// No state held its record at any moment of every look the wait made:
    /// the add handed nothing over.
    Nowhere,
    /// The wait ran out while the queue kept moving records under its looks,
    /// so which state holds this one is still open.
    StillOpen,
}

/// What:
///  The state the wait found this worktree's filling in,
///  or that it ran out before any look could name one.
/// Why:
///   Every look reads the states in the order a record moves through them,
/// and the move that carries a record out of a state this look has already read is caught by the watch:
/// a record cannot pass between two states without a rename in one of the folders the watch holds,
/// so a look whose watch saw nothing read every state while the record stood in one the whole time.
///  A record in a state that may yet run is waited for,
/// and its move is what ends the wait,
/// so the wait ends on the queue's own event and never on a guess about how long a filling takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = theStandingTheWaitFound(workDirectory, worktree, patience);
/// ```
fn the_standing_the_wait_found(
    work: &Path,
    worktree: &Path,
    patience: Duration,
) -> Standing {
    let mut moves: TheRecordsMoves = TheRecordsMoves::watching(work);
    let began: Instant = Instant::now();
    loop {
        let standing: Standing = where_the_filling_stands(&mut moves, work, worktree);
        // A state the queue settled closes the question, and so does one it gave up on.
        if matches!(standing, Standing::Done | Standing::GivenUp(_)) {
            return standing;
        }
        // What: a record the queue still holds, which may yet run.
        // Why:  the wait ends when its move reaches the watch, or at the patience, where the state it stands in is what a
        //       person is told.
        if let Standing::Open(state) = standing {
            let left: Duration = patience.saturating_sub(began.elapsed());
            if left.is_zero() {
                return Standing::Open(state);
            }
            moves.a_move_within(left);
            continue;
        }
        // What: a look that found the record in no state, which is an answer only a look nothing moved under may give.
        // Why:  a record stands in one state at every moment, so a look that found none saw the record move unless the
        //       watch it armed proves that nothing moved while it read.
        if moves.nothing_moved_since_the_look() {
            return Standing::Nowhere;
        }
        if began.elapsed() >= patience {
            return Standing::StillOpen;
        }
        std::thread::sleep(LOOK_PAUSE);
    }
}

/// What:
///  The state of the work directory that holds this worktree's prewarm record in one look,
///  read in the order a record moves through the states.
/// Why:
///   A record the queue holds in `held`,
///  `pending`,
///  `recovering` or `claimed` is work that may yet run,
/// so a reader that wants to know how a filling ended waits while any of them holds it.
/// A record in `failed` is the consumer's answer that the work was given up.
///  The moves are drained before the first read and the watch is armed before that,
/// so an answer of `Nowhere` from this look is an answer about the moment the look read,
/// and the caller asks the watch whether the record could have moved under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = statesInTheOrderARecordMoves.find((state) => standsIn(work, state, worktree)) ?? 'nowhere';
/// ```
fn where_the_filling_stands(
    moves: &mut TheRecordsMoves,
    work: &Path,
    worktree: &Path,
) -> Standing {
    moves.arm_and_drain();
    for &state in STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH {
        before_a_state_read(state);
        if !stands_in(work, state, worktree) {
            continue;
        }
        if state == DONE {
            return Standing::Done;
        }
        if state == FAILED {
            return Standing::GivenUp(FAILED);
        }
        return Standing::Open(state);
    }
    return Standing::Nowhere;
}

/// What:
///  Whether the work directory holds this worktree's prewarm record in `state` now.
/// Why:
///   The record of a filling is named by its own object and branch,
/// and only a prewarm of this worktree says what this control is waiting for;
/// a claim's file holds the record itself,
///  so every state is read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stands = readdir(stateDir).some((name) => { const item = decode(readFile(name)); return item.kind === 'prewarm' && item.repository === worktree; });
/// ```
fn stands_in(
    work: &Path,
    state: &str,
    worktree: &Path,
) -> bool {
    let directory: PathBuf =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work, state,
        );
    let Ok(entries) = std::fs::read_dir(directory) else {
        return false;
    };
    for entry in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(item) = git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem::decode(text.as_str())
        else {
            continue;
        };
        if item.kind == git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Prewarm
            && item.repository == worktree
        {
            return true;
        }
    }
    return false;
}

/// What:
///  The last thing the service wrote about this worktree's filling,
///  waited for within a bound.
/// Why:
///   The service writes that line before it answers the record's verdict,
/// and the line reaches the fixture's log through a thread that copies the service's error stream,
/// so a reader that looks the moment the record settles can be a moment early.
/// The line names the build directory it could not fill,
///  so the worktree's own path is what tells this filling's
///  line from those of every other worktree the same service filled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = lines(serviceLog(root)).filter((line) => line.includes('could not be filled') && line.includes(worktree)).at(-1);
/// ```
fn the_services_words(
    fixture: &Fixture,
    worktree: &Path,
) -> Option<String> {
    let needle: String = worktree.display().to_string();
    let began: Instant = Instant::now();
    loop {
        let log: String = crate::support_fixture_service_log::service_log(fixture.root.as_path());
        let found: Option<String> = log
            .lines()
            .rev()
            .find(|line| {
                return line.contains("could not be filled") && line.contains(needle.as_str());
            })
            .map(str::to_owned);
        if found.is_some() || began.elapsed() >= A_FILLINGS_WORDS_PATIENCE {
            return found;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  Give a filling's clean the ending the run asked for,
///  or leave the fixture's Cargo alone.
/// Why:
///   The naming of the ending is the environment's,
/// and the work is a named function so a control can ask for an ending without setting a variable of the whole process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.CLI_GIT_TEST_ONLY_FILL_CLEAN === 'killed') endTheFillsClean(fixture);
/// ```
pub fn end_the_fills_clean(fixture: &Fixture) {
    let asked: Option<String> = std::env::var(A_FILLS_CLEAN_ENDING_VARIABLE).ok();
    end_the_fills_clean_within(fixture, asked.as_deref());
}

/// What:
///  Replace the fixture's link to the toolchain's Cargo with a stand-in that ends with `SIGKILL` when it is the filling's
///  own clean,
///  fails the resolution that follows it,
///  and is the real Cargo for everything else.
/// Why:
///   The gate's line names two ends in one filling:
/// a clean `stopped by signal 9`,
/// and then nothing displaced and nothing kept,
/// which is the resolution after it either failing or writing no lock (`package_repair_cargo_lock.rs`).
/// The stand-in does what those lines say in the order they say it,
/// so a control meets the state the gate met and not a state it invented:
/// the fill's clean ends by signal,
/// the resolution after that signals fails as a resolution on a machine that has just lost one of its tools,
///  and the checked-out lock is never displaced.
/// Every other run of Cargo in the fixture is the real one,
///  and the fixture's own build happens before this link is replaced at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = `case " $* " in *' clean '*) case "$CARGO_BUILD_BUILD_DIR" in *'.monochromatic-prewarm') : > '${marker}'; kill -9 $$ ;; esac ;; esac; exec '${real}' "$@"`;
/// ```
pub fn end_the_fills_clean_within(
    fixture: &Fixture,
    ending: Option<&str>,
) {
    let Some(asked) = ending else { return };
    let link: PathBuf = fixture.root.join("bin/cargo");
    let real: PathBuf = std::fs::read_link(link.as_path()).unwrap_or_else(|error| {
        panic!("the fixture's Cargo link at {} cannot be replaced, so the control asked for an ending of a filling's clean it never prepared: {error}", link.display());
    });
    let marker: PathBuf = fixture.root.join("filling-clean-ended");
    // A single quote in a path ends the quoted text, is written as itself, and starts it again.
    let quote = |path: &Path| -> String {
        return path.display().to_string().replace('\'', "'\\''");
    };
    // What the filling's own clean does, and what the resolution after it does, which is nothing unless the clean was ended
    //  with the signal.
    let (clean, resolution): (String, String) = match asked {
        ENDED_WITH_SIGKILL => (
            format!(": > '{}'; kill -9 $$", quote(marker.as_path())),
            format!(
                "if [ -f '{0}' ]; then printf 'error: failed to resolve the workspace: the lock file was taken from under this resolution\\n' >&2; exit 101; fi",
                quote(marker.as_path())
            ),
        ),
        SLOW_FILLS_CLEAN => (
            format!("sleep {A_SLOW_FILLS_CLEAN_SECONDS}"),
            String::from(":"),
        ),
        other => panic!(
            "the endings a control may name for a filling's clean are {ENDED_WITH_SIGKILL} and {SLOW_FILLS_CLEAN}, and {A_FILLS_CLEAN_ENDING_VARIABLE} says {other:?}"
        ),
    };
    let script: String = format!(
        "#!/bin/sh\n\
         # The filling's own clean is ended or made to work, and the resolution after an ended clean fails: what the machine\n\
         #  did to the filling of the gate of 2026-11-15T06:00-05:00 did the same. Every other run is the real Cargo.\n\
         case \" $* \" in\n\
         \x20 *\" clean \"*)\n\
         \x20   case \"$CARGO_BUILD_BUILD_DIR\" in\n\
         \x20     *'.monochromatic-prewarm') {clean} ;;\n\
         \x20   esac\n\
         \x20   ;;\n\
         \x20 *\" metadata \"*)\n\
         \x20   {resolution}\n\
         \x20   ;;\n\
         esac\n\
         exec '{real}' \"$@\"\n",
        real = quote(real.as_path()),
    );
    std::fs::remove_file(link.as_path())
        .expect("the fixture's Cargo link goes before the stand-in takes its name");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        link.as_path(),
        script.as_bytes(),
    );
}
