//! What:
//!  A writer process in a PID namespace of its own,
//!  given the number a control asked the kernel for,
//!  out of this process's own process table.
//! Why:
//!  A control of what a pid file proves needs the hazardous state itself:
//!  a live writer whose number in its own namespace nothing in this table answers for.
//!  Only a PID namespace gives a task such a number,
//!  and the two halves here are what makes one:
//!  the inner half runs in the namespace and asks the kernel for the number at the writer's own creation,
//!  and the outer half waits until this process's own table shows that number inside the writer's entry,
//!  so the number the lock names is one this table holds no process for
//!  while the writer that holds it runs.
//!  The number comes from `clone3(2)`'s `set_tid` and not from the namespace's own counter,
//!  because the gate's container shows no writable `/proc/sys`
//!  (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`),
//!  and the namespace's procfs is mounted as `subset=pid`,
//!  which is the one view that container lets a user namespace mount.
//!  A host that lets no unprivileged user namespace fails the control,
//!  unless the run states that it has none (`root_namespace_test_support.rs`),
//!  and then this file answers nothing and says which control did not run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const writer = AWriterInANamespaceOfItsOwn.start(3000000, 'lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone');
//! if (writer !== undefined) { expect(fs.existsSync(`/proc/${writer.number}`)).toBe(false); writer.end(); }
//! ```

/// What:
/// What:
///  `Child` is the running test binary that holds the namespace,
///  `ChildStdout` is the pipe it reports itself on,
///  and `Stdio` is one of the three streams it is started with.
/// Why:
///  The outer half keeps the child so it can end it and check what it did,
///  keeps the pipe so it can read the line the inner half writes,
///  and states the null device for the two streams nobody reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child: ChildProcess; pipe: Readable; stdio: ['ignore', 'pipe', 'ignore'];
/// ```
use std::process::{
    Child,
    ChildStdout,
    Stdio,
};
/// What:
///  `Duration` is a span of time,
///  and `Instant` a moment on the monotonic clock.
/// Why:
///  The wait for the writer's own record and the wait for the child's end are bounded by spans of this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = bound - (Date.now() - began);
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The child-starting shape whose child reports one line and then waits to be ended,
///  and the check on the ending of that child.
/// Why:
///  The inner half is a child of this test binary that must stay alive while this process judges,
///  which is exactly what that file is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { waitUntilAChildReports, passedAfterBeingTold } from './a_child_that_reports_itself';
/// ```
use super::a_child_that_reports_itself::{
    passed_after_being_told,
    wait_until_a_child_reports,
};
/// The task of a number the kernel is asked for,
/// whose `start` is the writer this half starts,
/// and the one way a control mounts the procfs of the namespace it made.
/// Why:
///  This half is what uses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ATaskOfANumber } from './a_task_of_a_number_the_control_asks_for';
/// // import { mountProcOfThisPidNamespace } from './mounting_the_proc_of_this_pid_namespace';
/// ```
use super::a_task_of_a_number_the_control_asks_for::ATaskOfANumber;
/// What:
///  The one place a child of this test binary is started,
///  with the program that wraps it in a namespace of its own,
///  and the window the crate gives such a child to end in.
/// Why:
///  The inner half runs only inside that namespace,
///  and the crate starts such a child one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { CHILD_TEST_DEADLINE, ChildTest, ProgramRunningTheTest, started } from './child_test_process';
/// ```
use super::child_test_process::{
    CHILD_TEST_DEADLINE,
    ChildTest,
    ProgramRunningTheTest,
    started,
};
use super::mounting_the_proc_of_this_pid_namespace::mount_the_proc_of_this_pid_namespace;
/// What:
///  The one answer to "does this host let an unprivileged process make a namespace at all",
///  which fails the control unless the run states that it does not.
/// Why:
///  A skip that a host's refusal reaches silently is what this file is written against:
///  the line it prints names the control,
///  and the refusal it prints is `unshare`'s own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { thisHostMakesUserNamespaces } from './root_namespace_test_support';
/// ```
use super::root_namespace_test_support::this_host_makes_user_namespaces;
/// What:
///  The one wait this library gives a child,
///  and the grace it gives a child it has just killed to be reaped in.
/// Why:
///  This file's `Drop` ends the writer itself and then reaps it,
///  and neither step may hold a control that is already unwinding;
///  a file of this library names no part of the program whose tests use it,
///  so both stand here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { waitWithin, A_KILLED_CHILD_IS_GIVEN } from './the_ceiling_a_control_gives_a_child_or_a_command';
/// ```
use super::the_ceiling_a_control_gives_a_child_or_a_command::{
    A_KILLED_CHILD_IS_GIVEN,
    wait_within,
};
/// What:
///  `Read` gives `read_to_string`,
///  which reads the inner half's input to its end.
///  Its sibling `read_line` stops at the first line,
///  which is not what ends the half.
/// Why:
///  The outer half ends its input by closing the pipe,
///  so reading to the end is how the half waits for that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await stream.text(); // reads to the stream's end
/// ```
use std::io::Read as _;
/// What:
///  The process table the outer half reads,
///  which is the one this process and every control of this crate see.
/// Why:
///  The wait below and the control's own judgement read the same table,
///  or the number could stand in one and not the other,
///  and this test support file reaches into no shipped module to name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROCESS_TABLE = '/proc';
/// ```
const THE_PROCESS_TABLE: &str = "/proc";

/// What:
///  The variable that tells the inner half which number to ask the kernel for.
/// Why:
///  The outer half chooses the number by its own process table,
///  which the inner half cannot see from its namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NUMBER_VARIABLE = 'DISPOSABLE_TEST_FOLDERS_WRITER_NUMBER';
/// ```
const THE_NUMBER_VARIABLE: &str = "DISPOSABLE_TEST_FOLDERS_WRITER_NUMBER";

/// What:
///  Where the kernel says the highest process number it gives out.
/// Why:
///  A number above it is refused when the writer asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HIGHEST_NUMBER_FILE = '/proc/sys/kernel/pid_max';
/// ```
const THE_HIGHEST_NUMBER_FILE: &str = "/proc/sys/kernel/pid_max";

/// What:
///  A process number nobody holds here and nobody gets while a control runs,
///  for the writer to hold in its own namespace and for the lock's pid file to name.
/// Why:
///  The kernel counts process numbers up and starts again at the highest one,
///  so the number half the range away from this process is the last to come around.
///  A fixed number is not free for ever:
///  three million was a live process of a busy computer on 2026-12-24,
///  and the control that named it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberNobodyGetsSoon(): number { let n = (process.pid + highest / 2) % highest; while (existsSync(`/proc/${n}`)) n -= 1; return n; }
/// ```
pub fn a_number_nobody_gets_soon() -> i32 {
    let text: String =
        std::fs::read_to_string(THE_HIGHEST_NUMBER_FILE).expect("the highest process number");
    let highest: i32 = text
        .trim()
        .parse()
        .expect("the highest process number is a number");
    let own: i32 = i32::try_from(std::process::id()).expect("a process number fits");
    let half: i32 = highest / 2;
    // Never below a quarter of the range: the first numbers belong to programs that run as long as the computer.
    let mut number: i32 = if own < half {
        own + half
    } else {
        (own - half).max(half / 2)
    };
    while std::path::Path::new(THE_PROCESS_TABLE)
        .join(number.to_string())
        .exists()
    {
        number -= 1;
    }
    return number;
}

/// What:
///  The switches `unshare` takes to make this file's namespace:
///  a user namespace of this run's own,
///  this run mapped to root inside it,
///  a PID namespace,
///  a process that leads it,
///  a mount namespace,
///  and mounts that stay inside that namespace.
/// Why:
///  The number is asked for at a task's own creation,
///  which needs the caller to be root of the user namespace that owns the PID namespace
///  (`clone3(2)`,
///  "set_tid"),
///  and the mount namespace is what keeps the procfs the inner half mounts out of this run's own table.
///  This is `root_namespace_test_support.rs`'s list with the two switches that make the PID namespace,
///  and it is the list the host is asked about before any child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SWITCHES_FOR_A_PID_NAMESPACE = ['--user', '--map-root-user', '--pid', '--fork', '--mount', '--propagation', 'private'];
/// ```
const THE_SWITCHES_FOR_A_PID_NAMESPACE: &[&str] = &[
    "--user",
    "--map-root-user",
    "--pid",
    "--fork",
    "--mount",
    "--propagation",
    "private",
];

/// What:
///  The start of the line the inner half writes once the writer holds the number,
///  and the line the outer half prints so the control's own log carries it.
/// Why:
///  The outer half waits on a line that names the state itself rather than on a pause,
///  and a reader of the run's log has to see that the writer was there,
///  and that its number came from a namespace.
/// Gotcha:
///  libtest writes the test's own name and a ` ... ` before the half's first print,
///  and it writes no newline of its own there,
///  so the report is *in* the line the pipe carries and never at its start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_INNER_HALF_S_REPORT = 'the writer of this namespace holds the number';
/// ```
const THE_INNER_HALF_S_REPORT: &str = "the writer of this namespace holds the number";

/// What:
///  How long the writer's own record may take to stand in this process's table.
/// Why:
///  The inner half starts the writer at once and asserts the kernel gave it the number,
///  so this covers the kernel's own start and the next read of the table and nothing else;
///  the crate's `CHILD_TEST_DEADLINE` would let a broken start hold a suite for two minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WINDOW_FOR_THE_WRITER = 30_000; // milliseconds
/// ```
const THE_WINDOW_FOR_THE_WRITER: Duration = Duration::from_secs(30);

/// What:
///  How often a read of the process table looks for the writer's record again.
/// Why:
///  The record appears within one turn of the kernel's scheduler,
///  so the read is repeated rather than slept through for a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAUSE_BEFORE_ANOTHER_LOOK = 20; // milliseconds
/// ```
const PAUSE_BEFORE_ANOTHER_LOOK: Duration = Duration::from_millis(20);

/// What:
///  A writer that runs in a PID namespace of its own under the number this control asked for,
///  and the child that holds that namespace while this process judges.
/// Why:
///  The number is one this process's own table answers for only inside the writer's entry,
///  so a lock that names it names no process this table holds,
///  which is the state the judgement must leave alone.
///  `end` closes the child's input,
///  which ends the inner half and with it the namespace and the writer,
///  so the number is free again once the control has judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AWriterInANamespaceOfItsOwn { readonly number: number; static start(number: number, control: string): AWriterInANamespaceOfItsOwn | undefined; end(): void; }
/// ```
pub struct AWriterInANamespaceOfItsOwn {
    /// The number the writer holds in its namespace,
    /// and the number the control names in the pid file.
    pub number: i32,
    /// The child of this test binary that holds the namespace,
    /// whose standard input is what keeps it alive.
    /// Nothing once `end` took it.
    child: Option<Child>,
    /// The pipe the inner half reported itself on,
    /// kept so its own result is read once it ends.
    /// Nothing once `end` took it.
    report: Option<ChildStdout>,
    /// The name the caller's own test binary gives the inner half,
    /// which is the test this file's `start` ran in a namespace of its own.
    /// It is the caller's because the half must be a test of the binary that starts it.
    inner_half: &'static str,
}

impl AWriterInANamespaceOfItsOwn {
    /// What:
    ///  Start a writer of `number` in a namespace of its own and wait until this process's own table shows it,
    ///  for the control named `control`;
    ///  nothing when this host lets no unprivileged user namespace and the run says so.
    /// Why:
    ///  The caller plants its lock only once the writer is there,
    ///  so the number it names is proven to be one this table holds no process for at that moment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const writer = AWriterInANamespaceOfItsOwn.start(3000000, 'lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone');
    /// if (writer === undefined) return; // this host has no user namespaces, and the run said so
    /// ```
    pub fn start(
        number: i32,
        control: &str,
        inner_half: &'static str,
    ) -> Option<AWriterInANamespaceOfItsOwn> {
        // What: the host is asked about the namespace this file makes before any of its children starts.
        // Why: a host that refuses it would leave the child below as an `unshare` whose refusal nobody reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!thisHostMakesUserNamespaces(control, THE_SWITCHES_FOR_A_PID_NAMESPACE)) return undefined;
        // ```
        if !this_host_makes_user_namespaces(control, THE_SWITCHES_FOR_A_PID_NAMESPACE) {
            return None;
        }
        let asked_for: std::ffi::OsString = std::ffi::OsString::from(number.to_string());
        let mut child: Child = started(ChildTest {
            exact_test: inner_half,
            ignored: true,
            running_program: Some(ProgramRunningTheTest {
                program: "unshare",
                arguments_before_the_test_binary: THE_SWITCHES_FOR_A_PID_NAMESPACE,
            }),
            // The input is a pipe this half holds: the inner half reads it until its end, which is how this half
            // ends the namespace and the writer in it.
            standard_input: Stdio::piped(),
            // The stream nobody reads is the null device, so the inner half holds none of this run's output there.
            standard_error: Stdio::null(),
            environment: &[(THE_NUMBER_VARIABLE, asked_for.as_os_str())],
            ..ChildTest::default()
        });
        let mut report: ChildStdout = child.stdout.take().expect("the inner half's report pipe");
        let began: Instant = Instant::now();
        let reported: Option<String> = wait_until_a_child_reports(
            &mut child,
            &mut report,
            |line| {
                return line.contains(THE_INNER_HALF_S_REPORT);
            },
            THE_WINDOW_FOR_THE_WRITER,
            began,
        );
        let Some(said) = reported else {
            // The child said nothing this file accepts: it is killed so nothing it started holds its pipe, and its
            // own words are the answer the failure carries.
            let _killed: std::io::Result<()> = child.kill();
            let output: std::process::Output = passed_after_being_told(child, report, inner_half);
            panic!(
                "the inner half of {control} did not report a writer of the number {number}, and it said: {}",
                String::from_utf8_lossy(output.stdout.as_slice())
            );
        };
        assert!(
            said.contains(number.to_string().as_str()),
            "the inner half names the number it asked the kernel for, and this control asked for {number}: {said}"
        );
        wait_until_the_table_shows_the_writer(number, began);
        println!(
            "this process's own table shows {number} in the writer's entry, and no process of its own has it"
        );
        // What: `Some(...)` is the present variant of `Option`, wrapping the running child and its report pipe.
        // Why: the caller judges this process's table while the writer holds the number, and `end` is what stops it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new AWriterInANamespaceOfItsOwn(number, child, report);
        // ```
        return Some(AWriterInANamespaceOfItsOwn {
            number,
            child: Some(child),
            report: Some(report),
            inner_half,
        });
    }

    /// What:
    ///  End the namespace and the writer in it,
    ///  and fail the control unless the inner half ran exactly one test and passed it.
    /// Why:
    ///  The writer has to outlive the judgement and nothing more,
    ///  and a child that ran no test would leave the control unproven:
    ///  the check on its ending is `child_test_process`'s own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): void { child.stdin.end(); passedAfterBeingTold(child, pipe, THE_INNER_HALF); }
    /// ```
    pub fn end(mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let Some(report) = self.report.take() else {
            return;
        };
        // What: the pipe the inner half reads is closed, which is its word to end the writer and return.
        // Why: the outer half's judgement is done, and the writer must hold the number for no longer than that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.stdin.end();
        // ```
        drop(child.stdin.take());
        let _checked: std::process::Output =
            passed_after_being_told(child, report, self.inner_half);
    }
}

/// What:
///  Wait,
///  bounded,
///  until this process's own table shows a process whose number in an inner PID namespace is `number`,
///  and fail naming how long it waited when it does not.
/// Why:
///  The inner half starts the writer and says so on the pipe,
///  so a table that does not show it afterwards is a defect of this file rather than a race,
///  and the wait states the bound it gave instead of reading once and blaming the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilTheTableShowsTheWriter(number: number, began: number): void; // throws after THE_WINDOW_FOR_THE_WRITER
/// ```
fn wait_until_the_table_shows_the_writer(
    number: i32,
    began: Instant,
) {
    while !the_table_shows_the_writer(number) {
        assert!(
            began.elapsed() < THE_WINDOW_FOR_THE_WRITER,
            "no process of {} holds {number} as its number in an inner PID namespace, {} s after the inner half said it started the writer",
            THE_PROCESS_TABLE,
            THE_WINDOW_FOR_THE_WRITER.as_secs_f64()
        );
        std::thread::sleep(PAUSE_BEFORE_ANOTHER_LOOK);
    }
}

/// What:
///  Whether some process of this process's own table shows `number` as its number in an inner PID namespace.
/// Why:
///  `NSpid` names a process's number at every namespace level from the table's own inward
///  (`proc(5)`,
///  "status"),
///  so the writer's entry holds this process's own number for it first and the namespace's number last,
///  and no entry of this table is that number itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTableShowsTheWriter(number: number): boolean { for (const entry of readdir('/proc')) { const status = read(`/proc/${entry}/status`); if (lastNspid(status) === number) return true; } return false; }
/// ```
fn the_table_shows_the_writer(number: i32) -> bool {
    let asked: String = number.to_string();
    // What: `read_dir` lists one directory, and `flatten` steps over an entry that cannot be read at all.
    // Why: a process may go between the listing and the read of its record, and such an entry names nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync('/proc')) { /* … */ }
    // ```
    let Ok(listing) = std::fs::read_dir(THE_PROCESS_TABLE) else {
        return false;
    };
    for entry in listing.flatten() {
        let status: String = match std::fs::read_to_string(entry.path().join("status")) {
            Ok(text) => text,
            Err(_gone) => continue,
        };
        for line in status.lines() {
            let Some(numbers) = line.strip_prefix("NSpid:") else {
                continue;
            };
            // What: `split_whitespace` cuts the line's numbers apart and `last` takes the innermost namespace's.
            // Why: that entry is the number the writer's own namespace gave it, which the lock's pid file names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (numbers.trim().split(/\s+/).at(-1) === String(number)) return true;
            // ```
            if numbers.split_whitespace().last() == Some(asked.as_str()) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  Whatever became of the control,
///  a writer this struct still holds is ended and its namespace with it.
/// Why:
///  A control that fails or panics before `end` must leave no writer holding a number of its own,
///  and a drop never fails the test:
///  a panic here while another panic is in flight would end the whole test binary (rule GFP's opposite).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drop() { child?.stdin.end(); child?.kill(); }
/// ```
impl Drop for AWriterInANamespaceOfItsOwn {
    fn drop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        // What: the pipe the inner half reads is closed, which is its word to end the writer and return.
        // Why: the namespace's init is what the writer's group and the namespace end with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.stdin.end();
        // ```
        drop(child.stdin.take());
        let began: Instant = Instant::now();
        while began.elapsed() < CHILD_TEST_DEADLINE {
            match child.try_wait() {
                Ok(Some(_status)) => return,
                Ok(None) => std::thread::sleep(PAUSE_BEFORE_ANOTHER_LOOK),
                Err(_unknown) => break,
            }
        }
        // Nothing of this control's may outlive it: a child that did not end in its own window is killed, and the
        // thread's fixtures end what is left of its group.
        let _killed: std::io::Result<()> = child.kill();
        // What: `wait_within(child, A_KILLED_CHILD_IS_GIVEN)` reaps the killed writer within the grace this library gives
        //       a child it has just killed.
        // Why:  a `drop` that waited for ever on a writer the kernel holds would hold a control that is already
        //       unwinding, which is exactly what this `Drop` exists to prevent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitWithin(child, A_KILLED_CHILD_IS_GIVEN);
        // ```
        let _reaped: std::io::Result<std::process::ExitStatus> =
            wait_within(child, A_KILLED_CHILD_IS_GIVEN);
    }
}

/// The inner half of the writer control is a unit test,
/// which this crate keeps in the sidecar beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests.ts: the inner half, started only by `AWriterInANamespaceOfItsOwn::start`.
/// ```
#[cfg(test)]
#[path = "a_writer_a_nested_namespace_gives_its_number_tests.rs"]
mod tests;

/// What:
///  The body of the inner half of a control that needs a writer whose number this process's own table
///  answers for nothing:
///  mount the procfs of this PID namespace,
///  start a writer of the number the control asks for,
///  read that number back from this namespace's own table,
///  and hold the writer until this half's input ends.
/// Why:
///  The record read here is the namespace's own,
///  and the number in it is the one the kernel was asked for,
///  so the caller's wait on this process's table is a read of a fact this half proved.
///  Every crate that controls such a judge writes two lines of its own around this body,
///  because the half must be a test of the binary that starts it:
///  `AWriterInANamespaceOfItsOwn::start` runs the caller's own test binary on the caller's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theInnerHalfOfAWriterInThisNamespace(): void {
///     mountProcOfThisPidNamespace();
///     const writer = ATaskOfANumber.start(Number(process.env.DISPOSABLE_TEST_FOLDERS_WRITER_NUMBER));
///     const record = readFileSync(`/proc/${writer.number}/status`, 'utf8');
///     if (!record.includes('NSpid:')) throw new Error(record);
///     console.log(`${THE_INNER_HALF_S_REPORT} its namespace gave it: number=${writer.number}`);
///     readStdinToString(); // ends when the outer half closes the pipe
///     writer.end();
/// }
/// ```
pub fn the_inner_half_of_a_writer_in_this_namespace() {
    // What: the procfs of the namespace this process made for itself, mounted where `/proc` reads it.
    // Why:  the namespace's own table is the only place the number the kernel gave the writer is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mountProcOfThisPidNamespace();
    // ```
    mount_the_proc_of_this_pid_namespace();
    let number: i32 = std::env::var(THE_NUMBER_VARIABLE)
        .expect("the outer half names the number")
        .parse()
        .expect("the outer half names a number");
    let writer: ATaskOfANumber = ATaskOfANumber::start(number);
    let record: String = std::fs::read_to_string(format!("/proc/{number}/status"))
        .expect("the writer's record in this namespace's own table");
    assert!(
        record.lines().any(|line| return line.starts_with("NSpid:")),
        "the writer's record names the namespaces it belongs to: {record}"
    );
    println!("{THE_INNER_HALF_S_REPORT} its namespace gave it: number={number}");
    let mut held: String = String::new();
    // The read's result is dropped: the outer half closes the pipe when it is done, and an error there is its own ending.
    let _read: std::io::Result<usize> = std::io::stdin().read_to_string(&mut held);
    writer.end();
}
