//! What:
//! Round 8 tests of the failures on the containment path after a program started (7a F3),
//! of the isolation of a start from other work of the process (7a F1,
//! F2),
//! and of the bounds on the waits the wrapper controls (V6).
//! Why:
//! Contract acceptance rows "A2,
//! R4 (7a F3)",
//! "A1,
//! V3 (spawn isolation)" and "V6".
//! Every test here uses a delegated scope and shows it (`assert_scope_record` or the program's own group).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('quiescence failures', () => { it('a failure to stop the scope is NotQuiescent', ...) })
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use crate::bounded_run::{
    Bound,
    RunError,
    on_start_for_test,
    on_startup_for_test,
    output_within,
};
use crate::cgroup_test_support::{
    STATE_WAIT,
    TestScope,
    assert_ran_in_recorded_scope,
    assert_scope_record,
    group_of,
    scope_directory_of,
    start_in_scope_without_waiting,
    v2_path_of_cgroup_file,
    wait_until,
    wait_up_to,
};
use crate::control_group::{
    RouteSettings,
    detect_route,
};
use crate::control_group_stop::populated_at;
use crate::crates::LockSnapshot;
use crate::failpoints::{
    Point,
    arm,
};
use crate::journal::begin;
use crate::journal_support::journal_dirs;
use crate::test_scratch::scratch;

/// The crate root every case uses.
const CRATE_DIR: &str = "package/q/one";

/// A snapshot of the lockfile of the case.
fn snapshot() -> LockSnapshot {
    return LockSnapshot {
        crate_dir: CRATE_DIR.to_string(),
        source: "original".to_string(),
    };
}

/// A disposable repository whose crate root holds a lockfile.
fn repository() -> tempfile::TempDir {
    let root = scratch();
    fs::create_dir_all(root.path().join(CRATE_DIR)).expect("dir");
    fs::write(root.path().join(CRATE_DIR).join("Cargo.lock"), "original").expect("lock");
    return root;
}

/// A bound for the commands of these tests.
fn bound(limit: Duration) -> Bound {
    return Bound {
        limit,
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// The script of a program that starts a writer in a session of its own,
/// waits until the writer says it is running,
/// and exits.
/// The groups file of the single journal of a repository,
/// as text.
fn control_root_groups(root: &Path) -> String {
    return journal_dirs(root)
        .into_iter()
        .next()
        .expect("a journal")
        .join("groups")
        .display()
        .to_string();
}

fn script_leaving_a_writer(ready: &Path) -> String {
    return format!(
        // The handshake is inside the payload (sixth certification pass): the writer's ready marker is seen first, then the payload
        // records its own control group and that it saw the marker, and only then ends, so the stop (and a fault in it) comes after.
        // The writer makes the gate; where it fails to, the loop counts its looks and gives up instead of polling for ever
        // (issue 6576).
        "setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & n=0; while [ ! -e {ready} ] && [ $n -lt {looks} ]; do sleep 0.02; n=$((n+1)); done; cat /proc/self/cgroup > {ready}.group; : > {ready}.seen; exit 0",
        ready = ready.display(),
        looks = crate::cgroup_test_support::gate_looks(Duration::from_millis(20))
    );
}

/// Stops a scope a test left behind,
/// through its recorded path,
/// and waits until it is empty or gone.
fn clean_up(scope: &Path) {
    let _ = fs::write(scope.join("cgroup.kill"), "1");
    wait_until("the scope's end", &|| {
        return !scope.exists()
            || fs::read_to_string(scope.join("cgroup.events")).is_ok_and(|text| {
                return text.contains("populated 0");
            });
    });
}

/// What:
/// `fn the_runs_own_answer(run: &Result<Output, RunError>) -> String` is the answer the run under test gave:
/// the status of its output,
/// or the refusal the run returned,
/// in the run's own words.
/// Why:
/// A read of a scope's group says what the kernel held at that instant,
/// and the run's own answer says what the run claimed about it;
/// a red run needs both,
/// because a refusal that names an injection is not a refusal the iteration armed
/// (issue 6804,
/// a capture of 2026-12-01 whose stop line named `ContainmentStopError` while the iteration had armed
/// `ContainmentInspection`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunsOwnAnswer(run: { ok: boolean; value?: { status: number }; error?: Error }): string {
///   return run.ok ? `a status of ${run.value.status}` : `${run.error}`
/// }
/// ```
fn the_runs_own_answer(run: &Result<Output, RunError>) -> String {
    return match run {
        // What:     `Ok(output)` is a run that completed, and `output.status` is how the program it ran ended.
        // Why:      A completed run is the one whose stop proved the scope empty, and the status separates it from a run whose
        //           program failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `a status of ${run.value.status}`
        // ```
        Ok(output) => format!("a status of {}", output.status),
        // What:     `Err(refusal)` is the run's own refusal, whose words name the step that could not show something.
        // Why:      Those words are what tells an injected failure of this iteration from one of another.
        Err(refusal) => refusal.to_string(),
    };
}

/// What:
/// `fn scope_is_absent_or_empty(scope: &Path) -> bool` says whether a scope's control group has no member left:
/// its directory is gone,
/// or the kernel's own count of the group says nothing lives in it or below it.
/// Why:
/// A run's own stop proves the group unpopulated,
/// and the manager removes a group whose last member left within a few milliseconds of that member's exit
/// (measured on this host on 2026-12-01:
/// 1 of 20 groups had gone 4 ms after a program's exit,
/// 6 of 20 at 8 ms and 19 of 20 at 10 ms),
/// so the two states are one answer and a control must not judge which of them it met.
/// Both errors a removed group answers are read as the group being gone,
/// exactly as the shipped `members` read reads them.
/// The count and not one group's list:
/// `populated` counts the groups below a scope,
/// so a scope whose own `cgroup.procs` lists nothing can hold a live writer,
/// and a read of that one file answered "no member left" for exactly that state
/// (`quiescence_failure_tests::the_read_that_judges_a_returned_run_answers_a_member_of_a_group_below_the_scope`).
/// The count is the statement the shipped stop waits on,
/// at `src/control_group_stop.rs:552`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeIsAbsentOrEmpty(scope: string): boolean {
///   try { return populatedAt(scope) === false } catch { return true }
/// }
/// ```
fn scope_is_absent_or_empty(scope: &Path) -> bool {
    return match populated_at(scope) {
        // What:     `Ok(populated)` is the kernel's `populated` line for the group, and `!populated` says no thread of the group
        //           or of a group below it lives.
        // Why:      This is the proof the run's own stop earns, so the control reads the same statement the stop reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return populatedAt(scope) === false
        // ```
        Ok(populated) => !populated,
        // What:     `Err(error)` is a read that answered nothing, and a group that is gone (`ENOENT`) or one the kernel is
        //           removing (`ENODEV`) are the two errors that say the group holds no member.
        // Why:      The manager removes the group of a scope whose last member left, so a read that meets the removal is the
        //           answer the control waits for and not a failure of the run.
        Err(error) => {
            return error.kind() == std::io::ErrorKind::NotFound
                || error.raw_os_error() == Some(rustix::io::Errno::NODEV.raw_os_error());
        }
    };
}

/// What:
/// `fn the_processes_listed_in_a_scope(scope: &Path) -> Vec<String>` is every member the kernel lists in the scope's own
/// group and in every group below it:
/// the own group's numbers bare,
/// and each number of a group below the scope named with the path of the group it stands in.
/// Why:
/// `populated` counts the groups below a scope,
/// so a scope whose own `cgroup.procs` lists nothing can still hold a live member
/// (`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
/// and a failure that named the scope's own file alone would tell a reader that nothing is there while the kernel said a
/// member is left.
/// The sort makes two readings of one state name the members in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessesListedInAScope(scope: string): string[]  // depth first, each group below named with its path
/// ```
fn the_processes_listed_in_a_scope(scope: &Path) -> Vec<String> {
    // What:     `let mut found: Vec<String>` is the answer being built, and `pending` is the walk's own work stack of the
    //           groups still to read, each with the path of the group below the scope it is held by (`None` for the scope).
    // Why:      A work stack walks a tree of any depth with no recursion, and a cgroup tree below a scope is the shape here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = []
    // const pending: Array<[string, string | undefined]> = [[scope, undefined]]
    // ```
    let mut found: Vec<String> = Vec::new();
    let mut pending: Vec<(PathBuf, Option<String>)> = vec![(scope.to_path_buf(), None)];
    while let Some((group, below)) = pending.pop() {
        // What:     `fs::read_to_string(group.join("cgroup.procs"))` reads this group's own members; a group the kernel is
        //           taking away answers an error and lists nothing.
        // Why:      The removal of a group answers `ENODEV` or `ENOENT`, which is the kernel's own statement that the group
        //           holds no task, so a failed read here is no member and not a failure of this read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { for (const line of readProcs(group).split('\n')) { ... } } catch { /* the group is going away */ }
        // ```
        if let Ok(text) = fs::read_to_string(group.join("cgroup.procs")) {
            for line in text.lines() {
                let pid: &str = line.trim();
                if pid.is_empty() {
                    continue;
                }
                found.push(match &below {
                    Some(name) => format!("{pid} in {name}"),
                    None => pid.to_string(),
                });
            }
        }
        // What:     `fs::read_dir(&group)` lists this group's entries, and each entry that is a directory is a group below the
        //           scope that has still to be read.
        // Why:      `populated` counts those groups, so their members are what a reader of a refusal has to be told about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of readdirSync(group, { withFileTypes: true })) { if (entry.isDirectory()) pending.push([...]) }
        // ```
        if let Ok(entries) = fs::read_dir(&group) {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|kind| {
                    return kind.is_dir();
                }) {
                    let name: String = entry.file_name().to_string_lossy().to_string();
                    let path_below: String = match &below {
                        Some(parent) => format!("{parent}/{name}"),
                        None => name,
                    };
                    pending.push((entry.path(), Some(path_below)));
                }
            }
        }
    }
    found.sort();
    return found;
}

/// What:
/// `fn what_was_read(scope: &Path, groups: &str) -> String` is a sentence naming the scope's recorded path
/// and what the reads of its control group answered:
/// the processes the kernel listed,
/// or the kernel's own words for why it listed none.
/// Why:
/// A failing run of these controls has to be diagnosable from its output alone (issue 6804):
/// the two states the end of a run can meet
/// (a group still there and a group the manager has already removed) print the same assertion message otherwise,
/// and which one it was is the first question a reader has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatWasRead(scope: string, groups: string): string {
///   const text = readFileSync(groups, 'utf8')
///   try { return `the record ${groups} names ${scope}, whose cgroup.procs listed ${readFileSync(join(scope, 'cgroup.procs'), 'utf8').trim() || 'no process'}` }
///   catch (error) { return `the record ${groups} names ${scope}, whose cgroup.procs answered ${error}` }
/// }
/// ```
fn what_was_read(
    scope: &Path,
    groups: &str,
) -> String {
    // What:     `let events: String` is the kernel's `populated` line for the group as it reads now, or the error that read
    //           answered.
    // Why:      The kernel's own count is the other half of the same moment: a `populated 1` beside a `cgroup.procs` that lists
    //           nothing means the task stands in a group below the scope, which is a reason of its own a reader must not have to
    //           measure again (`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = (() => { try { return readFileSync(join(scope, 'cgroup.events'), 'utf8').trim() } catch (error) { return `${error}` } })()
    // ```
    let events: String = match fs::read_to_string(scope.join("cgroup.events")) {
        Ok(text) => text.trim().replace('\n', "; "),
        Err(error) => format!("the read answered {error}"),
    };
    // What:     `let listed: Vec<String> = the_processes_listed_in_a_scope(scope)` is every member of the scope's own group
    //           and of every group below it, and `processes` says what that is in one clause.
    // Why:      The kernel's count and the members are two statements about one scope, and a failure whose clause named only
    //           the scope's own file would leave a live member of a group below it unnamed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = theProcessesListedInAScope(scope)
    // const processes = listed.length === 0 ? 'listed no process in its own group or in a group below it' : `listed ${listed.join(', ')}`
    // ```
    let listed: Vec<String> = the_processes_listed_in_a_scope(scope);
    let processes: String = match listed.is_empty() {
        true => "listed no process".to_string(),
        false => format!("listed {}", listed.join(", ")),
    };
    return match fs::read_to_string(scope.join("cgroup.procs")) {
        Ok(_text) => format!(
            "the record {groups} names {}, whose own group and the groups below it {processes}, and whose cgroup.events read {events}",
            scope.display()
        ),
        Err(error) => format!(
            "the record {groups} names {}, whose cgroup.procs answered {error} and whose groups {processes}, and whose cgroup.events read {events}",
            scope.display()
        ),
    };
}

/// What:
/// `enum TheArm` is which of one loop iteration's two runs a failure's words are about:
/// the run with nothing armed,
/// or the run that armed the iteration's fault.
/// Why:
/// The two runs of an iteration print to one standard error,
/// and a failure's words that named only the iteration's fault left three readers of one red run
/// taking a refusal the earlier run printed for this run's own injection
/// (the rounds of 2026-11-30 and 2026-12-01 and this one;
/// issue 6804).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheArm = 'without-a-fault' | 'with-the-armed-fault'
/// ```
enum TheArm {
    /// The run of the same program with nothing armed:
    /// the iteration's control.
    WithoutAFault,
    /// The run that armed the iteration's fault.
    WithTheArmedFault,
}

/// What:
/// `fn the_arm_these_words_are_about(fault: Point, arm: TheArm) -> String` is the beginning of every failure message one of the
/// loop's two runs prints,
/// naming the arm and what it armed.
/// Why:
/// One beginning for all of them,
/// so no message can name the iteration alone
/// and be read as the other run's injection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theArmTheseWordsAreAbout(fault: Point, arm: TheArm): string
/// ```
fn the_arm_these_words_are_about(
    fault: Point,
    arm: TheArm,
) -> String {
    return match arm {
        // What:     `TheArm::WithoutAFault` is the run of the iteration with nothing armed, and its words say so and name the
        //           fault this iteration arms, so a reader knows the line is not about that fault.
        // Why:      This run's own failures are the ones three readers took for the fault arm's, and naming the arm is what
        //           tells the two lines apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the run with nothing armed, whose iteration arm${fault}`
        // ```
        TheArm::WithoutAFault => {
            format!("the run with nothing armed (this iteration arm{fault:?})")
        }
        // What:     `TheArm::WithTheArmedFault` is the run that armed the iteration's fault, and its words say that the fault was
        //           armed.
        // Why:      A refusal of this run is the fault's own answer, and a reader has to know that before reading it as a
        //           failure of the run beside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the run that armed ${fault}`
        // ```
        TheArm::WithTheArmedFault => format!("the run that armed {fault:?}"),
    };
}

/// Acceptance row "A2,
/// R4 (7a F3)" (certification group 2):
/// the program and a writer started,
/// and then the stop of the scope fails (an error),
/// the inspection of its members fails,
/// or a member cannot be stopped within the bound:
/// each is `NotQuiescent`,
/// the scope reports that writers may remain,
/// the journal is retained,
/// and nothing is downgraded to an ordinary I/O failure.
/// Each run has a control without the fault (it returns normally and stops the writer),
/// so the injected failure is the cause of the refusal and not some other conservative outcome;
/// the fault must have been armed and then consumed,
/// and the writer's ready marker must exist (the writer was running before the fault).
#[test]
fn a_failure_after_the_start_to_stop_inspect_or_empty_the_scope_is_not_quiescent() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    for fault in [
        Point::ContainmentStopError,
        Point::ContainmentInspection,
        Point::ContainmentStopStuck,
    ] {
        // The control: no fault armed, the same program and writer.
        let words_of_the_run_without_a_fault: String =
            the_arm_these_words_are_about(fault, TheArm::WithoutAFault);
        let control_root = repository();
        let control_transaction = begin(control_root.path(), &[snapshot()], false).expect("begin");
        let control_ready: PathBuf = control_root.path().join("writer-ready");
        let control = output_within(
            Command::new("sh").args(["-c", &script_leaving_a_writer(&control_ready)]),
            None,
            &bound(Duration::from_secs(30)),
        );
        assert!(
            control.is_ok(),
            "{words_of_the_run_without_a_fault}: the run with nothing armed was refused, so the refusal below has another cause: {control:?}"
        );
        // What:     `let control_scope: PathBuf = scope_directory_of(&control_root_groups(...))` is the directory of the scope
        //           the control run's own journal recorded, and the write below is the run's proof that nothing it started can
        //           write any more.
        // Why:      The assertion is a bounded wait and not one read: the run returned its proof, and the group's directory is
        //           the manager's to remove after that, so a single read taken at that instant is a reading of the manager's
        //           bookkeeping and not of the stop (issue 6804).
        // Gotcha:   The fault arm of this same control waits through `clean_up` before it asserts anything for this reason, and a
        //           control stricter than the arm it exists for fails on a state the code does not promise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const controlScope = scopeDirectoryOf(controlRootGroups(controlRoot.path()))
        // const empty = waitUpTo(EMPTY_BOUND, () => !controlScope.exists() || readProcs(controlScope).trim() === '')
        // assert(empty, `${fault}: the control's writer was still listed in ${controlScope} after the run returned: ${whatWasRead(controlScope)}`)
        // ```
        let control_scope: PathBuf = scope_directory_of(&control_root_groups(control_root.path()));
        let empty_wait: String = format!("within {STATE_WAIT:?}");
        let control_empty: bool = wait_up_to(STATE_WAIT, &|| {
            return scope_is_absent_or_empty(&control_scope);
        });
        assert!(
            control_empty,
            "{words_of_the_run_without_a_fault}: the scope the run with nothing armed returned from, {control_scope:?}, still listed a process {empty_wait} after that run returned: {}; the run itself answered {}",
            what_was_read(&control_scope, &control_root_groups(control_root.path())),
            the_runs_own_answer(&control)
        );
        assert!(
            control_ready.exists() && !control_transaction.writers_may_remain(),
            "{words_of_the_run_without_a_fault}: the run with nothing armed did not run its writer or reported writers that may remain"
        );
        drop(control_transaction);

        let root = repository();
        let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
        let journal: PathBuf = journal_dirs(root.path())
            .into_iter()
            .next()
            .expect("a journal");
        let words_of_the_fault_arm: String =
            the_arm_these_words_are_about(fault, TheArm::WithTheArmedFault);
        let ready: PathBuf = root.path().join("writer-ready");
        // What:     `if matches!(fault, Point::ContainmentInspection)` also arms the kill-file switch for the inspection
        //           iteration.
        // Why:      The stop needs no inspection when `cgroup.kill` emptied the scope before its first population read, which a
        //           loaded host does; a kill write that answers ENODEV leaves the writer alive, so the first population read is
        //           populated 1 on every host and the loop calls `signal_members`, whose `members()` call fires the inspection
        //           switch and whose error alone refuses the run.
        // Gotcha:   Both switches are consumed by one run: the kill-file switch by the write of `cgroup.kill`, the inspection
        //           switch by `signal_members`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fault === Point.ContainmentInspection) arm(Point.KillFileNoDevice)
        // ```
        if matches!(fault, Point::ContainmentInspection) {
            arm(Point::KillFileNoDevice);
        }
        arm(fault);

        let result = output_within(
            Command::new("sh").args(["-c", &script_leaving_a_writer(&ready)]),
            None,
            &bound(Duration::from_secs(30)),
        );

        let consumed: bool = !crate::failpoints::fires(fault);
        let groups: String = journal.join("groups").display().to_string();
        assert_scope_record(&groups);
        let scope: PathBuf = scope_directory_of(&groups);
        // What:     `let writer_alive: bool` is whether the kernel still lists a process in the scope the run was refused from.
        // Why:      The refusal says a writer may remain, and this is the read of the kernel's own `cgroup.procs` that shows it;
        //           the failure below names every file that was read, so a red run is diagnosable from its output alone (issue
        //           6804).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writerAlive = readProcs(scope).trim() !== ''
        // ```
        let writer_alive: bool = fs::read_to_string(scope.join("cgroup.procs")).is_ok_and(|text| {
            return !text.trim().is_empty();
        });
        clean_up(&scope);
        assert!(
            consumed,
            "{words_of_the_fault_arm}: the fault was never reached, so the refusal has another cause"
        );
        assert!(
            ready.exists(),
            "{words_of_the_fault_arm}: the writer was not ready before the fault"
        );
        // The payload saw the writer ready before it ended (and so before the stop that the fault is in), and it ran in the very scope
        // the journal recorded, so the writer that is left is a member of the scope under test.
        assert!(
            root.path().join("writer-ready.seen").exists(),
            "{words_of_the_fault_arm}: the payload ended without having seen the writer ready"
        );
        assert_ran_in_recorded_scope(
            &groups,
            &fs::read_to_string(root.path().join("writer-ready.group"))
                .expect("the payload's group"),
            &crate::cgroup_test_support::wrapper_group(),
        );
        assert!(
            matches!(result, Err(RunError::NotQuiescent { .. })),
            "{words_of_the_fault_arm}: {result:?}"
        );
        assert!(
            writer_alive,
            "{words_of_the_fault_arm}: the writer was not left in the scope {} the refusal names, so the test shows nothing: {}; the run itself answered {}",
            scope.display(),
            what_was_read(&scope, &groups),
            the_runs_own_answer(&result)
        );
        assert!(
            transaction.writers_may_remain(),
            "{words_of_the_fault_arm}: the scope was not told that writers may remain"
        );
        assert!(
            journal.exists() && !journal.to_string_lossy().ends_with(".done"),
            "{words_of_the_fault_arm}: the journal was not retained"
        );
        drop(transaction);
    }
}

/// The two runs of one iteration print their failures to one standard error,
/// so the words of each have to say which run they are about.
/// Why:
/// Three readers of one red run took the refusal a fault arm printed for the words of the run beside it
/// (issue 6804,
/// the rounds of 2026-11-30 and 2026-12-01 and this one),
/// and the words are all a reader of a kept log has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // it('the words of one arm name which run of the iteration printed them', ...)
/// ```
#[test]
fn the_words_of_one_arm_name_which_run_of_the_iteration_printed_them() {
    // What:     `let without` and `let with` are the beginnings the same iteration's two runs print for one fault, and
    //           `fault` is the injection that iteration armed.
    // Why:      The two beginnings are read as a person reads two lines of one standard error, so the test is about them and
    //           not about a run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fault = Point.ContainmentInspection
    // const without = theArmTheseWordsAreAbout(fault, TheArm.WithoutAFault)
    // const with = theArmTheseWordsAreAbout(fault, TheArm.WithTheArmedFault)
    // ```
    let fault: Point = Point::ContainmentInspection;
    let without: String = the_arm_these_words_are_about(fault, TheArm::WithoutAFault);
    let with: String = the_arm_these_words_are_about(fault, TheArm::WithTheArmedFault);
    assert!(
        without.contains("nothing armed"),
        "the words of the run with nothing armed name no such run, so a refusal printed by the fault arm beside it reads as \
         this run's own injection: {without}"
    );
    assert!(
        with.contains("armed") && !with.contains("nothing armed"),
        "the words of the fault arm do not say that the fault was armed: {with}"
    );
    assert!(
        without != with,
        "the two runs of one iteration print the same beginning, so no reader can tell whose refusal a line is: {without}"
    );
}

/// The capture of 2026-12-01,
/// read from the two assertions it was made of:
/// the read of a scope directory the kernel has taken the group's files out of,
/// and the read of a scope whose live member stands in a group below it.
/// Why:
/// The kept run's whole output is one failing assertion
/// (`ContainmentInspection: the control's writer still runs after the run returned`,
/// at the arm without a fault of the iteration that armed `ContainmentInspection`),
/// and the stop refusal naming `ContainmentStopError` above it is the fault arm of the iteration before that one,
/// which is what that arm is for.
/// The assertion was one read of the scope the run returned from
/// (`git show 483083e2d6:package/cargo-shadow/cli/src/quiescence_failure_tests.rs`:
/// `!exit || read_ok(empty)`),
/// and a group whose directory the manager has not removed yet while the kernel has taken its own files away
/// answers that read with an error,
/// which the assertion took for a writer that still runs.
/// The state that answers it is measured in
/// `doc/troubleshooting/a-cgroup-gives-its-files-up-one-at-a-time-before-its-directory-goes.md`,
/// and this control makes it in a directory of its own,
/// because the window between the two removals cannot be timed from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // it('a scope directory the kernel has taken the group's file out of is read as a scope with no member', ...)
/// ```
#[test]
fn a_scope_directory_the_kernel_has_taken_the_group_s_own_file_out_of_lists_no_member_to_the_read_that_judges_it()
 {
    // What:     `let root: tempfile::TempDir = scratch()` is a disposable directory of this test's own, and
    //           `root.path().join("cargo-shadow-the-stand-in.scope")` is the stand-in for a scope's directory.
    // Why:      The kernel removes a dying group's files one at a time and its directory after the last of them, so a reader
    //           meets a directory that is still there and holds no `cgroup.procs`; a directory of this test's own meets it
    //           without a scope and without a schedule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch()
    // const scope = join(root.path(), 'cargo-shadow-the-stand-in.scope')
    // ```
    let root: tempfile::TempDir = scratch();
    let scope: PathBuf = root.path().join("cargo-shadow-the-stand-in.scope");
    fs::create_dir(&scope).expect("the stand-in's directory");
    assert!(
        scope.exists(),
        "the stand-in is gone, so this control shows nothing about a directory the kernel has not removed yet"
    );
    assert!(
        fs::read_to_string(scope.join("cgroup.procs")).is_err(),
        "the stand-in holds the file this read is about, so this control shows nothing"
    );
    // What:     `let the_kept_trees_answer: bool` is the assertion of the tree the kept run was made on, written here as that
    //           commit writes it: the scope is gone, or its own `cgroup.procs` was read and lists nothing.
    // Why:      The capture is that answer and not a state of the system: a read that failed is not a writer, and the tree's
    //           assertion took it for one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theKeptTreesAnswer = !existsSync(scope) || readProcs(scope).trim() === ''
    // ```
    let the_kept_trees_answer: bool = !scope.exists()
        || fs::read_to_string(scope.join("cgroup.procs")).is_ok_and(|text| {
            return text.trim().is_empty();
        });
    assert!(
        !the_kept_trees_answer,
        "the assertion of the tree the kept run was made on answered an emptiness for a directory whose `cgroup.procs` the \
         kernel has taken away, so the capture has another cause than this read"
    );
    assert!(
        scope_is_absent_or_empty(&scope),
        "the read this control's arm without a fault makes did not answer the kernel's own removal of the group's file as a \
         scope with no member left"
    );
}

/// The other half of the capture:
/// a scope whose own `cgroup.procs` lists nothing and whose kernel count says a member is still there,
/// in a group below the scope.
/// Why:
/// `populated` counts the groups below a scope
/// (`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
/// so the failure of an arm without a fault has to name the member and the group it stands in,
/// or a reader of a red run is told that nothing was listed while the kernel said something was left.
/// The state is arranged here and not produced by a run of a real program:
/// a run's own stop writes `cgroup.kill`,
/// which reaches every group below the scope,
/// so no run of this tool leaves a live member behind a stop that was reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // it('the failure of a scope that still holds a member names it and the group below the scope', ...)
/// ```
#[test]
fn the_read_of_a_scope_that_still_holds_a_member_names_it_and_the_group_below_the_scope() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    // What:     `let arranged` is a real scope whose own group lists nothing and whose group below it holds a writer, with
    //           the writer's number in `member`.
    // Why:      This control judges the words of a failure, so it needs the state those words are about and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arranged = aScopeWithALiveWriterInAGroupBelowIt()
    // const member = arranged.member
    // ```
    let arranged: AScopeWithALiveWriterInAGroupBelowIt =
        a_scope_with_a_live_writer_in_a_group_below_it();
    let scope: &TestScope = &arranged.scope;
    let member: &String = &arranged.member;
    // What:     `said` is what the read a red run prints answers about this scope, which is the sentence this control judges.
    // Why:      A reader of a red run has only that sentence, so the member and the group it stands in must be in it.
    let groups: String = "this control's own start".to_string();
    let said: String = what_was_read(scope.group.directory(), &groups);
    assert!(
        said.contains(member.as_str()),
        "the read does not name the member a group below the scope holds ({member}): {said}"
    );
    assert!(
        said.contains(format!("{member} in nested").as_str()),
        "the read does not name the group the member stands in: {said}"
    );
    drop(arranged);
}

/// The read that judges a returned run asks the kernel's own count of the scope,
/// so a live member stands in the answer even when the scope's own group lists nothing.
/// Why:
/// `populated` counts the groups below a scope
/// (`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
/// and the own group's `cgroup.procs` does not:
/// a read of that one file answered "no member left" for a scope whose group below held a live writer,
/// which is a run the control would have passed.
/// The read that decides is the shipped `populated` line the stop of a run waits on,
/// at `src/control_group_stop.rs:552`,
/// so this control asks the same statement the tool's proof asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // it('the read that judges a returned run answers a member of a group below the scope', ...)
/// ```
#[test]
fn the_read_that_judges_a_returned_run_answers_a_member_of_a_group_below_the_scope() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    // What:     `let arranged` is the fixture both controls of this state share, and `scope` is the scope it holds.
    // Why:      The read is about the scope and nothing else of the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arranged = aScopeWithALiveWriterInAGroupBelowIt()
    // ```
    let arranged: AScopeWithALiveWriterInAGroupBelowIt =
        a_scope_with_a_live_writer_in_a_group_below_it();
    let scope: &TestScope = &arranged.scope;
    let member: &String = &arranged.member;
    // What:     `let said` is the sentence a red run prints about this state.
    // Why:      The two halves the read answers are named in it, and a reader of a red run has only it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = whatWasRead(scope.group.directory, 'this control's own start')
    // ```
    let groups: String = "this control's own start".to_string();
    let said: String = what_was_read(scope.group.directory(), &groups);
    assert!(
        !scope_is_absent_or_empty(scope.group.directory()),
        "the read that judges a returned run answered that no member is left in a scope whose group below it holds a live \
         writer ({member}): {said}"
    );
    drop(arranged);
}

/// What:
/// `struct AScopeWithALiveWriterInAGroupBelowIt` is a real scope whose own group lists nothing,
/// a group below it,
/// that group's writer,
/// and the writer's number as the program wrote it.
/// Why:
/// Two controls judge what a scope is read as in that state,
/// and the state costs a manager start and a handshake,
/// so one fixture serves both.
/// The fields drop in the order they are declared:
/// the group below the scope goes first,
/// because a scope whose control group holds a group cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AScopeWithALiveWriterInAGroupBelowIt = { root: TempDir; scope: TestScope; held: AGroupBelowTheScopeHoldingAMember; member: string }
/// ```
struct AScopeWithALiveWriterInAGroupBelowIt {
    /// The disposable directory the program writes the writer's number into.
    _root: tempfile::TempDir,
    /// The scope,
    /// which stops itself on drop.
    scope: TestScope,
    /// The group below the scope,
    /// which empties and removes itself on drop.
    /// It is a guard and no code reads it,
    /// which is why its name starts with an underscore as the directory's does:
    /// the field exists so the group outlives the read,
    /// and a value dropped early is a group left loaded under a unit.
    _held: AGroupBelowTheScopeHoldingAMember,
    /// The writer's number as the program wrote it.
    member: String,
}

/// What:
/// `fn a_scope_with_a_live_writer_in_a_group_below_it() -> AScopeWithALiveWriterInAGroupBelowIt` starts a program in a fresh
/// delegated scope through the launcher a run uses,
/// and that program makes a group below the scope and moves a writer into it.
/// Why:
/// The scope has to be a real one:
/// a member stands in a group below it only where the kernel counts the groups of the subtree,
/// and `populated 1` beside an own group that lists nothing is the state the kept run's look printed.
/// The program ends after its two writes,
/// so the scope's own group lists nothing once this function returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScopeWithALiveWriterInAGroupBelowIt(): AScopeWithALiveWriterInAGroupBelowIt
/// ```
fn a_scope_with_a_live_writer_in_a_group_below_it() -> AScopeWithALiveWriterInAGroupBelowIt {
    // What:     `let root: tempfile::TempDir = scratch()` is a disposable directory, and `member_pid_file` is where the
    //           program writes the writer's number for this control to read.
    // Why:      The program runs in a scope and cannot return a value, so a file under a directory this control owns is the
    //           handshake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch()
    // const memberPidFile = join(root.path(), 'the-member-s-process-id')
    // ```
    let root: tempfile::TempDir = scratch();
    let member_pid_file: PathBuf = root.path().join("the-member-s-process-id");
    // What:     `let scope: TestScope = start_in_scope_without_waiting(...)` starts the program in a fresh delegated scope
    //           and returns at once; the program makes the group and moves the writer itself.
    // Why:      Waiting is this fixture's own: the program ends after its two writes, and the writer it leaves is what the
    //           calls below wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = startInScopeWithoutWaiting(new Command('sh', ['-c', script]))
    // ```
    let scope: TestScope = start_in_scope_without_waiting(Command::new("sh").args([
        "-c",
        // What:     `group=$(sed -n 's/^0:://p' /proc/self/cgroup)` is this program's own group path below the cgroup root,
        //           `mkdir` makes one group below it, and `sleep 600 &` is the writer whose number is then written into that
        //           group's `cgroup.procs`.
        // Why:      A member of a group below the scope is what `populated` counts and what the scope's own `cgroup.procs`
        //           does not list.
        &format!(
            "group=$(sed -n 's/^0:://p' /proc/self/cgroup); mkdir \"/sys/fs/cgroup$group/nested\" || exit 1; sleep 600 & member=$!; echo \"$member\" > {pids}; echo \"$member\" > \"/sys/fs/cgroup$group/nested/cgroup.procs\"",
            pids = member_pid_file.display()
        ),
    ]));
    let below: PathBuf = scope.group.directory().join("nested");
    // What:     `let held` is the guard over the group below the scope: it empties, kills and removes that group on drop.
    // Why:      The group is dropped before the scope is, and a unit the manager cannot remove is left loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = new AGroupBelowTheScopeHoldingAMember(below)
    // ```
    let held: AGroupBelowTheScopeHoldingAMember = AGroupBelowTheScopeHoldingAMember {
        group: below.clone(),
    };
    wait_until(
        "the writer this control moved into a group below the scope",
        &|| {
            return fs::read_to_string(below.join("cgroup.procs")).is_ok_and(|text| {
                return !text.trim().is_empty();
            });
        },
    );
    // What:     `let member: String` is the writer's number as the program wrote it.
    // Why:      The wordings of both controls name it, and a number taken from the group's own file would be the file's answer
    //           and not the program's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const member = readFileSync(memberPidFile, 'utf8').trim()
    // ```
    let member: String = fs::read_to_string(&member_pid_file)
        .expect("the writer's process id as the program wrote it")
        .trim()
        .to_string();
    // What:     `AScopeWithALiveWriterInAGroupBelowIt { ... }` is the fixture with the disposable directory, the scope, the
    //           guard over the group below it and the number, in the order they must drop in.
    // Why:      The scope holds the group below it and the group holds the writer, so the order of the fields is the order the
    //           kernel needs them removed in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, scope, held, member }
    // ```
    return AScopeWithALiveWriterInAGroupBelowIt {
        _root: root,
        scope,
        _held: held,
        member,
    };
}

/// What:
/// `struct AGroupBelowTheScopeHoldingAMember { group: PathBuf }` is a group below a scope that holds a writer,
/// and it is emptied and removed when the value drops.
/// Why:
/// A scope whose control group holds a group below it cannot be removed by the manager,
/// so a control that left this group behind would leave a unit loaded,
/// which is the leftover the sweep of this tool exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AGroupBelowTheScopeHoldingAMember { [Symbol.dispose]() { killGroup(this.group) } }
/// ```
struct AGroupBelowTheScopeHoldingAMember {
    /// The directory of the group below the scope.
    group: PathBuf,
}

/// What:
/// `impl Drop for AGroupBelowTheScopeHoldingAMember` kills every member of the group below the scope,
/// waits for the kernel to count none,
/// and removes the group.
/// Why:
/// Nobody signals a process id here:
/// the group's own `cgroup.kill` reaches its members,
/// and the group is removed while it is empty,
/// so the scope above it can be removed after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void { writeFileSync(join(this.group, 'cgroup.kill'), '1'); waitEmpty(this.group); rmdirSync(this.group) }
/// ```
impl Drop for AGroupBelowTheScopeHoldingAMember {
    /// What:
    /// `fn drop(&mut self)` is the whole cleanup:
    /// one write,
    /// one bounded wait,
    /// one removal.
    /// Why:
    /// A failed assertion must not leave a member or a group behind,
    /// and a `Drop` may not panic.
    fn drop(&mut self) {
        let _ = fs::write(self.group.join("cgroup.kill"), "1");
        let _ = wait_up_to(STATE_WAIT, &|| {
            return !self.group.exists()
                || fs::read_to_string(self.group.join("cgroup.procs")).is_ok_and(|text| {
                    return text.trim().is_empty();
                });
        });
        let _ = fs::remove_dir(&self.group);
    }
}

/// Acceptance row "A2,
/// R4 (7a F3)" (certification group 2,
/// the startup completion):
/// the program has started and a writer is running and ready,
/// and then the completion of the startup fails.
/// When the scope can then not be shown empty the failure is `NotQuiescent`,
/// the scope reports that writers may remain,
/// and the journal is retained,
/// the same as for a failed stop;
/// when it can,
/// the writer is stopped,
/// quiescence is shown and the error is the startup failure itself (the control,
/// which shows that the refusal comes from the failed stop and not from the startup failure alone).
#[test]
fn a_failed_startup_completion_with_a_writer_running_is_not_quiescent_when_the_scope_cannot_be_emptied()
 {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    for stuck in [true, false] {
        let root = repository();
        let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
        let journal: PathBuf = journal_dirs(root.path())
            .into_iter()
            .next()
            .expect("a journal");
        let ready: PathBuf = root.path().join("writer-ready");
        let hook_ready: PathBuf = ready.clone();
        on_startup_for_test(Some(Rc::new(move || {
            // The child and the writer are running and ready before the startup is made to fail.
            wait_until("the writer to be ready", &|| {
                return hook_ready.exists();
            });
            if stuck {
                arm(Point::ContainmentStopStuck);
            }
            return true;
        })));
        let script: String = format!(
            "setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & exec sleep 600",
            ready = ready.display()
        );

        let result = output_within(
            Command::new("sh").args(["-c", &script]),
            None,
            &bound(Duration::from_secs(30)),
        );
        on_startup_for_test(None);

        let groups: String = journal.join("groups").display().to_string();
        assert_scope_record(&groups);
        let scope: PathBuf = scope_directory_of(&groups);
        let writer_alive: bool = fs::read_to_string(scope.join("cgroup.procs")).is_ok_and(|text| {
            return !text.trim().is_empty();
        });
        let consumed: bool = !crate::failpoints::fires(Point::ContainmentStopStuck);
        let record: String = fs::read_to_string(&groups).expect("the record");
        clean_up(&scope);
        assert!(
            ready.exists(),
            "stuck={stuck}: the writer was not ready before the startup failed"
        );
        if stuck {
            assert!(consumed, "the stuck stop was never reached");
            assert!(
                matches!(result, Err(RunError::NotQuiescent { .. })),
                "a failed startup completion with a scope that cannot be emptied was downgraded: {result:?}"
            );
            assert!(
                writer_alive,
                "stuck={stuck}: the writer was not left in the scope {} the refusal names, so the test shows nothing: {}; the run itself answered {}",
                scope.display(),
                what_was_read(&scope, &groups),
                the_runs_own_answer(&result)
            );
            assert!(
                transaction.writers_may_remain(),
                "the scope was not told that writers may remain"
            );
            assert!(
                journal.exists()
                    && !record.lines().any(|line| {
                        return line.starts_with("settled ");
                    }),
                "the journal was settled or lost: {record:?}"
            );
        } else {
            let message: String = result
                .expect_err("the startup failure is the error")
                .to_string();
            assert!(
                message.contains("injected failure to complete the startup"),
                "{message}"
            );
            assert!(
                !transaction.writers_may_remain(),
                "quiescence was shown, yet the scope reports writers that may remain"
            );
            assert!(
                !writer_alive,
                "the writer was left running although the stop succeeded"
            );
            assert!(
                record.lines().any(|line| {
                    return line.starts_with("settled ");
                }),
                "the run's end was not recorded: {record:?}"
            );
        }
        drop(transaction);
    }
}

/// Acceptance row "A1,
/// V3 (spawn isolation)":
/// a bounded run is held inside its start,
/// after its record and before its program,
/// while an unrelated ordinary spawn and a second bounded run both happen;
/// then the first run goes on.
/// The wrapper stays in its original group throughout,
/// the two runs have separate scopes,
/// and the unrelated child is untouched by either cleanup.
#[test]
fn two_starts_and_an_unrelated_spawn_overlap_inside_startup_without_sharing_a_boundary() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let original: String = group_of("self");
    let (at_start_sender, at_start) = mpsc::channel::<()>();
    let (release_sender, release) = mpsc::channel::<()>();
    let first = std::thread::spawn(move || {
        on_start_for_test(Some(Rc::new(move || {
            at_start_sender.send(()).expect("announce the held start");
            release
                .recv_timeout(Duration::from_secs(60))
                .expect("released");
        })));
        let _ = crate::bounded_run::take_trace_for_test();
        let output = output_within(
            Command::new("sh").args(["-c", "cat /proc/self/cgroup"]),
            None,
            &bound(Duration::from_secs(30)),
        );
        return (output, crate::bounded_run::take_trace_for_test());
    });
    at_start
        .recv_timeout(Duration::from_secs(60))
        .expect("the first run reached its start");

    let mut unrelated = Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("an unrelated child");
    let group_during: String = group_of("self");
    let _ = crate::bounded_run::take_trace_for_test();
    let second = output_within(
        Command::new("sh").args(["-c", "cat /proc/self/cgroup"]),
        None,
        &bound(Duration::from_secs(30)),
    )
    .expect("the second run completes while the first is inside its start");
    let second_planned: String =
        crate::round_sixteen_tests::launched_scope(&crate::bounded_run::take_trace_for_test());
    release_sender.send(()).expect("release the first run");
    let (first_result, first_trace) = first.join().expect("first run thread");
    let first_output = first_result.expect("the first run completes");
    let first_planned: String = crate::round_sixteen_tests::launched_scope(&first_trace);

    let unrelated_alive: bool = unrelated.try_wait().expect("asks").is_none();
    let unrelated_group: String = group_of(&unrelated.id().to_string());
    let _ = unrelated.kill();
    let _ = unrelated.wait();
    let first_group: String = String::from_utf8_lossy(&first_output.stdout)
        .trim()
        .to_string();
    let second_group: String = String::from_utf8_lossy(&second.stdout).trim().to_string();
    assert_eq!(
        group_during, original,
        "the wrapper changed its group during a start"
    );
    assert_eq!(
        group_of("self"),
        original,
        "the wrapper changed its group after a start"
    );
    // Compared as the path of each version 2 line (a version 1 line, which this host writes first, is no path), each against the scope
    // its own run launched.
    let (first_path, second_path, own_path) = (
        v2_path_of_cgroup_file(&first_group),
        v2_path_of_cgroup_file(&second_group),
        v2_path_of_cgroup_file(&original),
    );
    assert!(
        first_path.ends_with(&first_planned) && second_path.ends_with(&second_planned),
        "{first_path} / {second_path} against {first_planned} / {second_planned}"
    );
    assert_ne!(first_path, second_path, "the two runs shared a scope");
    assert!(
        first_path != own_path && second_path != own_path,
        "a program ran in the wrapper's own group"
    );
    assert!(
        unrelated_alive,
        "an unrelated child was stopped by a cleanup"
    );
    assert_eq!(
        unrelated_group, original,
        "the unrelated child was moved into a run's scope"
    );
}

/// Acceptance row "V6":
/// a manager that does not answer ends the discovery at its deadline with the reason as a missing capability;
/// nothing waits for the manager without end.
/// This test calls only the discovery;
/// that a run then takes the weaker path with its record is shown by
/// `each_missing_capability_class_gives_the_notice_and_the_weaker_path_records_before_the_start`.
#[test]
fn a_manager_that_does_not_answer_ends_the_discovery_at_its_deadline() {
    let directory = scratch();
    let stand_in: PathBuf = directory.path().join("silent-systemctl");
    let fifo: PathBuf = directory.path().join("the-line-it-never-reads");
    let finished: PathBuf = directory.path().join("the-manager-ended-by-itself");
    let made = Command::new("mkfifo").arg(&fifo).status().expect("mkfifo");
    assert!(made.success(), "mkfifo {fifo:?}");
    // The stand-in waits inside bash without starting a child; when the discovery ends it its shell is killed, and `finished` appears only if the command was waited for.
    fs::write(
        &stand_in,
        format!(
            "#!/bin/bash\nexec 3<> '{fifo}'\nread -r -t {hang} -u 3 line\n: > '{finished}'\n",
            fifo = fifo.display(),
            finished = finished.display(),
            hang = crate::cgroup_test_support::STAND_IN_HANG_LIMIT.as_secs(),
        ),
    )
    .expect("write the stand-in");
    fs::set_permissions(
        &stand_in,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("make it executable");
    let settings: RouteSettings = RouteSettings {
        systemctl: stand_in.display().to_string(),
        question: Some(vec!["--user".to_string(), "show".to_string()]),
        discovery_bound: Duration::from_millis(300),
        ..RouteSettings::default()
    };
    let started = Instant::now();

    let refused = detect_route(&settings).expect_err("a silent manager is a missing capability");

    assert!(refused.to_string().contains("did not answer"), "{refused}");
    assert!(
        started.elapsed() >= Duration::from_millis(300),
        "the discovery answered after {:?}, before its deadline",
        started.elapsed()
    );
    assert!(
        !finished.exists(),
        "the discovery waited for the silent manager to end by itself: {finished:?} appeared"
    );
}

/// Contract boundary test (STB) for the launcher:
/// arguments with the characters `systemd-run` reads as a grammar of its own
/// (`$@`,
/// `$$`,
/// `${NAME}`,
/// `%`,
/// backslashes,
/// quotes,
/// spaces,
/// a line feed,
/// a leading dash,
/// a semicolon,
/// an empty argument,
/// non-UTF-8 bytes) reach the program exactly as given,
/// also in a command with a cleared environment.
#[test]
fn arguments_that_systemd_run_reads_as_a_grammar_reach_the_program_unchanged() {
    use std::os::unix::ffi::OsStrExt;
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let arguments: Vec<&[u8]> = vec![
        b"a$$b",
        b"$$",
        b"$@",
        b"${HOME}",
        b"$HOME",
        b"$",
        b"${HOME}-$HOME-$$",
        b"%h %% %n",
        b"back\\slash",
        b"it's \"quoted\"",
        b"two words",
        b"line\nfeed",
        b"--looks-like-an-option",
        b"-",
        b"semi;colon",
        b"",
        b"\xff\xfe not utf-8",
        b"tab\there",
    ];
    for clean in [false, true] {
        let mut command: Command = Command::new("printf");
        command.arg("%s\\0");
        for argument in &arguments {
            command.arg(std::ffi::OsStr::from_bytes(argument));
        }
        command.env("CARGO_SHADOW_PROBE_VARIABLE", "v$$w${HOME}");

        let output = if clean {
            crate::bounded_run::output_within_clean_environment(
                &mut command,
                None,
                &bound(Duration::from_secs(30)),
            )
        } else {
            output_within(&mut command, None, &bound(Duration::from_secs(30)))
        }
        .expect("runs");

        let received: Vec<&[u8]> = output
            .stdout
            .split(|byte| {
                return *byte == 0;
            })
            .collect();
        let expected_with_end: Vec<&[u8]> = arguments
            .iter()
            .copied()
            .chain(std::iter::once(&b""[..]))
            .collect();
        assert_eq!(
            received, expected_with_end,
            "clean={clean}: an argument was changed on the way"
        );
    }
}
