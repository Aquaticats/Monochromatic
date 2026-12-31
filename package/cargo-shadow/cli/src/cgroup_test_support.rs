//! What:
//! Helpers the tests of the delegated scope share:
//! a scope started the way a run starts it,
//! stopped when the test ends however it ends,
//! and the proof that a test used delegated containment.
//! Why:
//! A test that needs a delegated scope never passes on a host that cannot give it one:
//! it panics with a line that names the test and says the test did not run,
//! because a runner counts a test that returns early as passed.
//! The package's `test` task reads those lines:
//! it asks the question first,
//! through `cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope`,
//! and where the answer is no it leaves those tests out of the run by name,
//! so its totals are of the tests that ran.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function delegatedRoute(): Route  // throws, naming the test, where none can be had
//! export function startInScope(command: Command): TestScope
//! ```

/// Reads the records the control group writes.
use std::fs;
/// The owned descriptor a control holds a number of the range a mark may be given with,
/// and the trait that reads a descriptor's number off it.
/// Its sibling `std::os::fd::RawFd` is the same number with no ownership,
/// so nothing closes it;
/// the number stays held only for as long as the owned value lives,
/// which is what a control needs.
use std::os::fd::{
    AsRawFd,
    OwnedFd,
};
/// The owned path of the scope directory a test creates.
use std::path::PathBuf;
/// The launcher a test starts inside the scope,
/// with its standard streams.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// The wait bound,
/// and the clock polled until the scope reaches the state a test expects.
use std::time::{
    Duration,
    Instant,
};

/// Imports the control-group types the tests drive,
/// and the detection of the route they take.
use crate::control_group::{
    ControlGroup,
    Record,
    Route,
    RouteSettings,
    detect_route,
    parse_record,
};
/// What:
/// `the_same_test_in_a_child_started_through` starts the running test a second time,
/// with another program before it.
/// Why:
/// A shell closes descriptors there,
/// before the test program of the child begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theSameTestInAChildStartedThrough } from './test_scratch/probe_test_in_a_child'
/// ```
use crate::test_scratch::probe_test_in_a_child::the_same_test_in_a_child_started_through;

/// Re-exports the one helper that plants a real leftover unit under this account's manager,
/// so the controls of the end of a run and of the stop a recovery makes share one way of making that state.
pub(crate) use crate::control_group::retire::tests::plant_loaded_empty_scope;

/// How long a test gives a scope to stop.
const TEST_STOP: Duration = Duration::from_secs(10);

/// How long a test waits for a state it is looking for.
/// Not private to this module:
/// `gate_patience` is built from it,
/// and a test that sizes its own waits states the same number by referring to it.
pub(crate) const STATE_WAIT: Duration = Duration::from_secs(20);

/// How long a stand-in program a control starts keeps running by itself.
/// Why:
/// A stand-in that ends only after a bound plus a few seconds is still a clock over the test:
/// a machine that stalls for those seconds turns the control red even though the program was stopped at its bound.
/// The time is spent only when the control fails,
/// so every stand-in shares one named minute that a failing control can wait out.
pub(crate) const STAND_IN_HANG_LIMIT: Duration = Duration::from_secs(60);

/// How often a control repeats a wait that came out too long before it calls it too long.
/// Why:
/// A stalled machine only ever adds time to a wait,
/// and a program that spends a second budget spends it on every try,
/// so one try inside the limit proves the claim and a single stall proves nothing.
pub(crate) const TRIES_BESIDE_A_STALL: usize = 3;

/// The prefix of the line a test that cannot run prints,
/// which names the test between brackets.
/// A reader or a script can find it,
/// and the `test` task reads it to leave those tests out of its run by name.
pub(crate) const NOT_RUN_PREFIX: &str = "cargo-shadow tests: not run [";

/// The deadline a test's own scope carries.
/// Why:
/// A fixture's scope is not a run:
/// it has no bound of its own,
/// and a test may hold it far longer than any product wait,
/// so a deadline derived from a test's own patience would end a scope a slow suite is still using.
/// A span the manager cannot hold instead becomes its largest deadline in the launcher (`control_group.rs`),
/// so the fixture keeps the one property a run's scope has (a deadline the manager enforces) without a number typed here.
pub(crate) const TEST_SCOPE_RUNTIME_MAX: Duration = Duration::MAX;

/// What:
/// `pub(crate) fn delegated_route() -> Route` finds the route of this host,
/// and panics with a line naming this test where the host has none.
/// Why:
/// See the module comment:
/// no test may pass where the host cannot give it a scope,
/// and a runner reports an early return as a pass,
/// so the test fails with the reason and the command that runs it elsewhere instead.
/// The test's own name is the name the runner gave its thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function delegatedRoute(): Route  // throws, naming the test, where none can be had
/// ```
pub(crate) fn delegated_route() -> Route {
    // What:     `reach_the_real_session` gives this process the runtime folder and the bus it was started with.
    // Why:      The manager asked here is the one of the session, and the empty home of a test leads to none: every test
    //           that needs a scope was then left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reachTheRealSession();
    // ```
    monochromatic_empty_home::reach_the_real_session();
    return match detect_route(&RouteSettings::default()) {
        Ok(found) => found,
        Err(unavailable) => {
            let test: String = std::thread::current()
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| {
                    return "<a test the runner did not name>".to_string();
                });
            panic!(
                "{NOT_RUN_PREFIX}{test}]: this host cannot give it a delegated control group ({unavailable}); it runs where a user manager answers on a cgroup v2 mount, for example inside `systemd-run --user --scope --property=Delegate=yes -- pants --no-pantsd export-codegen //package/cargo-shadow/cli:test`"
            );
        }
    };
}

/// What:
/// `pub(crate) fn this_test_needs_a_delegated_scope()` says that the test it starts in cannot pass without a route,
/// and panics like `delegated_route` where the host has none.
/// Why:
/// Most tests that need a scope do not read the route,
/// so they say what they need in one line that a reader understands,
/// instead of discarding a value.
pub(crate) fn this_test_needs_a_delegated_scope() {
    let _route: Route = delegated_route();
}

/// A scope started the way a run starts it,
/// stopped when it drops.
pub(crate) struct TestScope {
    /// The program started in the scope (the process that became it).
    pub(crate) child: Child,
    /// The scope.
    pub(crate) group: ControlGroup,
}

/// How the guard cleans up.
impl Drop for TestScope {
    /// What:
    /// `fn drop(&mut self)` kills the program,
    /// stops the scope and reaps the program.
    /// Why:
    /// A failed assertion must not leave a process behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void
    /// ```
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.group.stop(TEST_STOP);
        let _ = self.child.wait();
    }
}

/// What:
/// `pub(crate) fn start_in_scope(command: &mut Command) -> TestScope` starts the command in a fresh delegated scope,
/// through the same launcher a run uses,
/// and returns once the program is in the scope (a member is listed).
/// Why:
/// The kernel-behavior probes need a scope with a program in it,
/// without the runner around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startInScope(command: Command): TestScope
/// ```
pub(crate) fn start_in_scope(command: &mut Command) -> TestScope {
    let scope: TestScope = start_in_scope_without_waiting(command);
    wait_until("the program in the scope", &|| {
        return scope
            .group
            .members()
            .map(|found| {
                return !found.is_empty();
            })
            .unwrap_or(false);
    });
    return scope;
}

/// What:
/// `pub(crate) fn start_in_scope_without_waiting(command: &mut Command) -> TestScope` starts the command in a fresh
/// delegated scope and returns at once.
/// Why:
/// A program that leaves the scope as its first act (the escape probe) is never listed as a member when the caller looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startInScopeWithoutWaiting(command: Command): TestScope
/// ```
pub(crate) fn start_in_scope_without_waiting(command: &mut Command) -> TestScope {
    return start_in_scope_with_deadline(command, TEST_SCOPE_RUNTIME_MAX);
}

/// What:
/// `pub(crate) fn start_in_scope_with_deadline(command: &mut Command, runtime_max: Duration) -> TestScope` is
/// `start_in_scope_without_waiting` with the deadline the manager is given for the scope.
/// Why:
/// A control of the deadline itself needs a scope that ends at it,
/// and every other test needs one that does not,
/// so the span is a parameter of the one start every fixture scope takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startInScopeWithDeadline(command: Command, runtimeMaxMs: number): TestScope
/// ```
pub(crate) fn start_in_scope_with_deadline(
    command: &mut Command,
    runtime_max: Duration,
) -> TestScope {
    let route: Route = delegated_route();
    let group: ControlGroup = ControlGroup::plan(&route).expect("a scope name");
    let mut launch: Command = group.launcher(&route, command, false, runtime_max, None);
    launch
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    let child: Child = launch.spawn().expect("starts the launcher");
    return TestScope {
        child,
        group,
    };
}

/// What:
/// `pub(crate) fn wait_up_to(bound: Duration, condition: &dyn Fn() -> bool) -> bool` waits for a condition for at most `bound`,
/// and answers whether it held.
/// Why:
/// A guard that runs while a test unwinds cannot panic,
/// because a panic in `Drop` during a panic ends the test binary,
/// so it asks whether the state it waits for arrived instead of asserting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waitUpTo(boundMs: number, condition: () => boolean): boolean
/// ```
pub(crate) fn wait_up_to(
    bound: Duration,
    condition: &dyn Fn() -> bool,
) -> bool {
    let deadline: Instant = Instant::now() + bound;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
/// `pub(crate) fn wait_until(what: &str, condition: &dyn Fn() -> bool)` waits for a condition,
/// up to twenty seconds.
/// Why:
/// A handshake with a state of the system,
/// not a sleep:
/// it returns at the first turn the condition holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waitUntil(what: string, condition: () => boolean): void
/// ```
pub(crate) fn wait_until(
    what: &str,
    condition: &dyn Fn() -> bool,
) {
    assert!(
        wait_up_to(STATE_WAIT, condition),
        "{what} did not happen in time"
    );
}

/// What:
/// `pub(crate) fn gate_patience() -> Duration` is how long a script a test starts may look for a gate file before it ends by
/// itself.
/// Why:
/// A gate is a file a test or a peer of its program makes.
/// When the test fails,
/// or the control that would make the gate ends,
/// the gate is never made,
/// and a loop with no bound of its own outlives every process that could have ended it:
/// on 2026-11-27 twenty-five such shells were left on this host,
/// each polling every 50 ms for hours (issue 6576).
/// Sized from the waits a test itself may take:
/// `STATE_WAIT` is the longest it gives one state,
/// a control makes a few of them,
/// and this leaves a script three controls' worth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gatePatience(): number  // milliseconds
/// ```
pub(crate) fn gate_patience() -> Duration {
    let waits_of_one_control: u32 = 2;
    let controls: u32 = 3;
    return STATE_WAIT * waits_of_one_control * controls;
}

/// What:
/// `pub(crate) fn gate_looks(look: Duration) -> u128` is how many times a gate-waiting script looks at its gate,
/// one look every `look`,
/// before `gate_patience` is spent.
/// Why:
/// The shell loops count their looks;
/// the number comes from the constant instead of a second copy of it in each script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateLooks(lookMs: number): number
/// ```
pub(crate) fn gate_looks(look: Duration) -> u128 {
    return gate_patience().as_millis() / look.as_millis();
}

/// What:
/// `pub(crate) fn run_until_the_payload_started<T>(first: Duration, reset: &dyn Fn(), started: &dyn Fn() -> bool, attempt: &mut dyn FnMut(Duration) -> T) -> (T, Duration)`
/// runs `attempt` with a bound,
/// and repeats it with a doubled bound while the payload did not start inside it.
/// Why:
/// The bound of a run counts from the start of the run,
/// scope startup included.
/// A bound that ended while the scope was still being made says nothing about stopping a payload at its bound;
/// on a host whose disk or user manager is busy that is what a short
/// bound measures (a bound of 400 ms failed a full run for it).
/// The attempt that is judged is the first in which the payload really started;
/// each earlier attempt is reset and repeated,
/// so the wait follows the event and not the clock.
/// An attempt where the payload does not start even with the longest bound is returned too,
/// and the caller's assertions fail on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runUntilThePayloadStarted<T>(first: number, reset: () => void, started: () => boolean, attempt: (limit: number) => T): [T, number]
/// ```
pub(crate) fn run_until_the_payload_started<T>(
    first: Duration,
    reset: &dyn Fn(),
    started: &dyn Fn() -> bool,
    attempt: &mut dyn FnMut(Duration) -> T,
) -> (T, Duration, Duration) {
    let mut limit: Duration = first;
    let mut began: Instant = Instant::now();
    let mut result: T = attempt(limit);
    for _doubling in 0..LONGEST_ESCALATION {
        if started() {
            break;
        }
        reset();
        limit *= 2;
        began = Instant::now();
        result = attempt(limit);
    }
    // The judged attempt's own duration comes with it, so a test can still require the run to have ended at its bound (fifth
    // certification pass: retrying must not disable the bounded-lifetime observation).
    return (result, limit, began.elapsed());
}

/// How many times a bound is doubled while the payload has not started (400 ms doubled six times is about 26 s).
const LONGEST_ESCALATION: u32 = 6;

/// What:
/// `pub(crate) fn assert_scope_record(groups_file: &str)` asserts that a journal's record names a delegated scope.
/// Why:
/// The strong-path tests must show that they used delegated containment and not the weaker path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function assertScopeRecord(groupsFile: string): void
/// ```
pub(crate) fn assert_scope_record(groups_file: &str) {
    let text: String = fs::read_to_string(groups_file).expect("the record");
    let first: &str = text.lines().next().expect("a first record line");
    assert!(
        matches!(parse_record(first), Ok(Record::Scope { .. })),
        "the run did not use a delegated scope: {text:?}"
    );
}

/// What:
/// `pub(crate) fn scope_directory_of(groups_file: &str) -> PathBuf` is the path of the first scope a journal recorded.
/// Why:
/// A test that left a writer in a scope stops it through the recorded path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scopeDirectoryOf(groupsFile: string): string
/// ```
pub(crate) fn scope_directory_of(groups_file: &str) -> PathBuf {
    let text: String = fs::read_to_string(groups_file).expect("the record");
    for line in text.lines() {
        if let Ok(Record::Scope {
            path,
            ..
        }) = parse_record(line)
        {
            return path;
        }
    }
    panic!("no scope record in {text:?}");
}

/// What:
/// `pub(crate) fn v2_line_of_cgroup_file(text: &str) -> String` is the version 2 line of a `/proc/<pid>/cgroup` file:
/// the one line that starts with `0::`,
/// with the line's ending removed.
/// Why:
/// A host that mounts a version 1 controller beside the version 2 hierarchy writes the controller's line first;
/// this host's own version 1 line is `1:net_cls:/`,
/// measured 2026-11-27 and quoted in issue 6549.
/// So the whole file is not a control group path.
/// Only its `0::` line names a group of the version 2 hierarchy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function v2LineOfCgroupFile(text: string): string  // throws when the file holds no such line
/// ```
pub(crate) fn v2_line_of_cgroup_file(text: &str) -> String {
    // One line per hierarchy, in the order the kernel lists them; the `0::` line is the version 2 hierarchy's wherever it sits.
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with("0::") {
            // The line as the file writes it: `0::` and the path below the cgroup root, the version 1 lines left out.
            return trimmed.to_string();
        }
    }
    // What:     `panic!` ends the test with this text, which quotes the file that was read.
    // Why:      A file with no `0::` line names no group of the version 2 hierarchy, and a test that carried on would assert about a
    //           group it never read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`no \`0::\` line in ${JSON.stringify(text)}`);
    // ```
    panic!(
        "no `0::` line in {text:?}, so this file names no control group of the version 2 hierarchy"
    );
}

/// What:
/// `pub(crate) fn v2_path_of_cgroup_file(text: &str) -> String` is the path of the group the file's version 2 line names:
/// the text after `0::`.
/// Why:
/// A scope directory is named by that path alone,
/// and a whole file's text compared with a path never matches on a host that also writes a version 1 line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function v2PathOfCgroupFile(text: string): string  // throws when the file holds no such line
/// ```
pub(crate) fn v2_path_of_cgroup_file(text: &str) -> String {
    let line: String = v2_line_of_cgroup_file(text);
    // The path below the cgroup root, which starts right after the `0::` marker of the line.
    let path: Option<&str> = line.strip_prefix("0::");
    // A line chosen for starting with `0::` keeps that start; if it ever did not, the panic names the file.
    return path.expect("the line that starts with `0::`").to_string();
}

/// What:
/// `pub(crate) fn group_of(pid: &str) -> String` is the version 2 line of a process's control group file,
/// `self` naming this process.
/// Why:
/// Every control that reads a process's group reads the same line,
/// whatever else the host writes into the file.
/// A process whose group cannot be read stops the test:
/// two failed reads that both came back empty would otherwise pass for equal groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function groupOf(pid: string): string  // throws
/// ```
pub(crate) fn group_of(pid: &str) -> String {
    let text: String = fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_else(|error| {
        panic!("the group of {pid} cannot be read: {error}");
    });
    return v2_line_of_cgroup_file(&text);
}

/// What:
/// `pub(crate) fn wrapper_group() -> String` is the version 2 line of the control group file of this process (the wrapper).
/// Why:
/// A test that claims a run used a delegated scope must show the program's group differs from the wrapper's own,
/// which may itself be a scope of the harness (9b 3.5).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function wrapperGroup(): string
/// ```
pub(crate) fn wrapper_group() -> String {
    return group_of("self");
}

/// What:
/// `pub(crate) fn assert_ran_in_recorded_scope(groups_file: &str, program_group: &str, wrapper_group: &str)` asserts that the program
/// ran in the very scope the journal recorded for the run,
/// and not in the group the wrapper already had.
/// Both texts are control group files as their processes reported them;
/// what is compared is the path of each one's version 2 line.
/// Why:
/// Finding a route is not selecting it,
/// and a group that ends in `.scope` is not the run's scope (9b 3.5):
/// a downgraded run inherits the harness's own scope and would satisfy a suffix check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function assertRanInRecordedScope(groupsFile: string, programGroup: string, wrapperGroup: string): void
/// ```
pub(crate) fn assert_ran_in_recorded_scope(
    groups_file: &str,
    program_group: &str,
    wrapper_group: &str,
) {
    let recorded: PathBuf = scope_directory_of(groups_file);
    let relative: &str = recorded
        .to_str()
        .expect("a UTF-8 scope path")
        .strip_prefix(crate::control_group::CGROUP_ROOT)
        .expect("a scope below the cgroup root");
    // Both sides are read as the path of their version 2 line alone: a host that writes a version 1 line too (this one's `net_cls`)
    // names the same path there as a unified host does, so the control proves the group and not the file's shape.
    let program: String = v2_path_of_cgroup_file(program_group);
    let wrapper: String = v2_path_of_cgroup_file(wrapper_group);
    assert_eq!(
        program, relative,
        "the program did not run in the scope the journal recorded for the run"
    );
    assert_ne!(
        program, wrapper,
        "the program ran in the wrapper's own group"
    );
}

/// What:
/// `fn the_numbers_a_mark_may_be_given() -> RangeInclusive<i32>` is the range of descriptor numbers a POSIX shell can name in a
/// redirection and no process holds when it starts:
/// 3 to 9.
/// Why:
/// A control of the mark's descriptor holds one number of this range,
/// or all of them,
/// and it must name the range the run itself can use:
/// 0,
/// 1 and 2 are the three streams every process holds,
/// and the highest is the crate's own number for the top one a shell's redirection may reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theNumbersAMarkMayBeGiven = (): number[] => [3, 4, 5, 6, 7, 8, 9]
/// ```
pub(crate) fn the_numbers_a_mark_may_be_given() -> std::ops::RangeInclusive<i32> {
    // What:     `above_the_three_streams` is the first number after 0, 1 and 2, which every process holds.
    // Why:      A mark cannot be given a stream's number, so the range starts above them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aboveTheThreeStreams = 3
    // ```
    let above_the_three_streams: i32 = 3;
    // What:     the tail expression is the range from that number to the highest a shell may name.
    // Why:      The two ends are the whole state: one number of it held is one state, all of them held is the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return range(aboveTheThreeStreams, THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER)
    // ```
    return above_the_three_streams
        ..=crate::scope_start_mark::THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER;
}

/// What:
/// `fn run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given(limit)` starts the running test a second time,
/// in a child process that holds nothing at any number of `the_numbers_a_mark_may_be_given`.
/// Why:
/// A control that takes some of these numbers itself needs them free when it begins,
/// and the program that started the tests may have left a descriptor open at any of them,
/// inherited by this process:
/// `hold_descriptor` then cannot take that number.
/// So a shell closes the whole range before the child test program begins,
/// and the control takes there exactly the numbers its state needs.
/// Nothing of this process's own table changes,
/// so this does not depend on the runner giving each test a process of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runThisTestAgainWithNoDescriptorAtTheNumbersAMarkMayBeGiven(limit: number): void {
///   const closings = theNumbersAMarkMayBeGiven().map((n) => ` ${n}>&-`).join('')
///   theSameTestInAChildStartedThrough(['sh', '-c', `exec${closings}; exec "$@"`, 'sh'], limit, {})
/// }
/// ```
pub(crate) fn run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given(
    limit: Duration
) {
    // What:     `closings` is the text that closes each number in the shell's `exec` line.  `String` is owned, growable text,
    //           where its sibling `&str` is a borrowed view that cannot grow.
    // Why:      The line is made from the range, so it names no number of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let closings = ''
    // ```
    let mut closings: String = String::new();
    for number in the_numbers_a_mark_may_be_given() {
        // What:     this appends ` 3>&-` and the like, which closes descriptor 3.  `format!` makes a `String`, and `&` lends it.
        // Why:      A shell closes a number with this redirection, also one that is not open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closings += ` ${number}>&-`
        // ```
        closings.push_str(&format!(" {number}>&-"));
    }
    // What:     `through` is the program and arguments that go before the test program's own: the shell, its script, and the
    //           name the shell calls itself.  `[OsString; 4]` is a list of fixed length, where its sibling `Vec` can grow;
    //           `OsString` is an argument as the system holds it, where `String` must be valid UTF-8, and `.into()` converts.
    // Why:      The script ends by becoming the test program, which then starts with the range closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const through = ['sh', '-c', `exec${closings}; exec "$@"`, 'sh']
    // ```
    let through: [std::ffi::OsString; 4] = [
        "sh".into(),
        "-c".into(),
        format!(r#"exec{closings}; exec "$@""#).into(),
        "sh".into(),
    ];
    // What:     `&through` lends the list, and `&[]` lends an empty list of added environment variables.
    // Why:      The call fails this test where the child's run of it failed, or where the child ran no test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theSameTestInAChildStartedThrough(through, limit, {})
    // ```
    the_same_test_in_a_child_started_through(&through, limit, &[]);
}

/// What:
/// `fn a_holder_above_the_numbers_a_shell_may_name() -> OwnedFd` is one open descriptor of `/dev/null` at a number above the nine a
/// POSIX shell may name in a redirection,
/// and every number a control holds is taken from it.
/// Why:
/// `F_DUPFD` answers the lowest free number at or above the one it is asked for,
/// so a control that took its source descriptor at 3
/// would first have to make 3 free again before it could hold numbers a mark may be given;
/// doing that in the wrong order is how a control ends up asserting about a number it never held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aHolderAboveTheNumbersAShellMayName(): FileHandle   // open('/dev/null'), then fcntl(F_DUPFD, 10)
/// ```
pub(crate) fn a_holder_above_the_numbers_a_shell_may_name() -> OwnedFd {
    // What:     `opened` is `/dev/null`, which is a descriptor of this process for as long as the variable lives.
    // Why:      The numbers the controls hold point at something readable, so nothing they do to them is refused for a reason other
    //           than the one under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openSync('/dev/null', 'r')
    // ```
    let opened: std::fs::File = std::fs::File::open("/dev/null").expect("/dev/null opens");
    // What:     `high` is a second descriptor of the same file at the lowest number at or above one more than the highest a shell may
    //           name, which is above every number of the range under test.
    // Why:      The source of every number a control holds must sit outside that range, or holding 3 would take the very number the
    //           control is trying to leave free.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const high = fcntlDupFdCloexec(opened, theMarkersHighestDescriptorNumber + 1)
    // ```
    let high: OwnedFd = rustix::io::fcntl_dupfd_cloexec(
        &opened,
        crate::scope_start_mark::THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER + 1,
    )
    .expect("a descriptor above the nine a shell may name can be had");
    // What:     the statement ends and `opened` is dropped here, closing the number it held.
    // Why:      That number is below the one `high` sits at, and a control that kept it would have taken a number a mark may be
    //           given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // opened.close()
    // ```
    drop(opened);
    // What:     `high` is the answer, and the tail expression is the return value.
    // Why:      Every held number is a duplicate of it, so the file stays open for as long as the caller keeps any of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return high
    // ```
    return high;
}

/// What:
/// `fn hold_descriptor(source, wanted) -> OwnedFd` takes descriptor `wanted` in this process and answers it,
/// failing the control where the kernel answered another number.
/// Why:
/// The state under test is this process's own descriptor table,
/// so a control that asked for a number and got a different one would assert about a state it never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdDescriptor(source: FileHandle, wanted: number): FileHandle {
///   const taken = fcntlDupFdCloexec(source, wanted)
///   if (taken.fd !== wanted) throw new Error(`wanted ${wanted}, got ${taken.fd}`)
///   return taken
/// }
/// ```
pub(crate) fn hold_descriptor(
    source: &OwnedFd,
    wanted: i32,
) -> OwnedFd {
    // What:     `taken` is the number the kernel gave the duplicate, which is `wanted` where nothing else of this process holds it.
    // Why:      The number itself is the state, so the control reads it instead of assuming it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = fcntlDupFdCloexec(source, wanted)
    // ```
    let taken: OwnedFd =
        rustix::io::fcntl_dupfd_cloexec(source, wanted).expect("a descriptor number can be taken");
    // What:     `number` is that duplicate's number.
    // Why:      It is compared with the one asked for, and nothing else reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = taken.fd
    // ```
    let number: i32 = <OwnedFd as AsRawFd>::as_raw_fd(&taken);
    assert_eq!(
        number, wanted,
        "this control could not take descriptor {wanted} in its own process: the kernel answered {number}, so something else of this process holds that number and the state under test was not made"
    );
    // What:     the tail expression is the duplicate, still open, which is the number held.
    // Why:      The caller keeps it alive: dropping it would free the number again, which is the state's whole content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken
    // ```
    return taken;
}
