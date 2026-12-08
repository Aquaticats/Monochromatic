//! What:
//!  The one call in this crate that asks the kernel for the number a new task is given,
//!  and the task that holds it.
//! Why:
//!  A control of the number a task held,
//!  or of a number the outer table cannot answer for,
//!  needs a task of a number it chose itself,
//!  and `clone3(2)`'s `set_tid` is the one call that gives a task the number the caller names.
//!  It asks for the number at the task's own creation rather than writing the namespace's counter,
//!  because the gate's container shows no writable `/proc/sys`
//!  and so no `/proc/sys/kernel/ns_last_pid`
//!  (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`),
//!  and the capability it wants,
//!  `CAP_CHECKPOINT_RESTORE` in the user namespace that owns the PID namespace
//!  (`clone3(2)`,
//!  "set_tid"),
//!  is what the root of a user namespace the control made itself holds.
//!  Written once here,
//!  the pin control and the writer control take their numbers the same way.
//!
//! Limits:
//!  `rustix` binds neither `clone3` nor `set_tid`,
//!  so this call is written against `libc`,
//!  which is the one place this crate's tests do that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const task = ATaskOfANumber.start(3_000_000); // clone3({ exitSignal: SIGCHLD, setTid: [3_000_000], setTidSize: 1 })
//! ```

/// What:
///  `CString` is a text buffer with one extra zero byte at its end,
///  and `CStr` would be a borrowed view of such a buffer this file never needs.
/// Why:
///  The program,
///  its argument and the device its streams go to are handed to kernel calls,
///  which read each text until its own zero byte,
///  so each one is built into this type before the task starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TS strings are not NUL-terminated buffers handed to a kernel call.
/// ```
use std::ffi::CString;

/// What:
///  `own_group_of_number` hands a group's number to the test thread's fixtures,
///  which end it however the test ends.
/// Why:
///  The task this file starts is no `Child`,
///  so nothing but this number ties it to the thread that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ownGroupOfNumber } from './test_process_owner';
/// ```
use super::test_process_owner::own_group_of_number;

/// What:
///  `Duration` is a span of time,
///  and `Instant` (its sibling) is a moment on the monotonic clock.
/// Why:
///  One try of the read below waits this long before it asks the kernel again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pauseBeforeAnotherTry = 20; // milliseconds
/// ```
use std::time::Duration;

/// What:
///  How long a try waits before the control asks the kernel for the same answer again.
/// Why:
///  A task sets its own group between the kernel's own start of it and its `exec`,
///  so a read may happen before that,
///  and the read is repeated rather than slept through for a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAUSE_BEFORE_ANOTHER_TRY = 20; // milliseconds
/// ```
pub(crate) const PAUSE_BEFORE_ANOTHER_TRY: Duration = Duration::from_millis(20);

/// What:
///  How many tries may read a new task's group before the control calls it unowned.
/// Why:
///  A task sets its own group between the kernel's own start of it and its `exec`,
///  so a read may happen before that,
///  and the read is repeated rather than slept through for a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRIES_FOR_THE_TASK_S_OWN_GROUP = 400;
/// ```
const TRIES_FOR_THE_TASK_S_OWN_GROUP: u32 = 400;

/// What:
///  The program one task of this file runs once it is started,
///  which holds still until the control ends it.
/// Why:
///  A task that waits is a task the control can read a record for and end where it chooses,
///  and `sleep` holds no stream of this run when it is started on the null device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_A_TASK_RUNS = '/bin/sleep';
/// ```
const THE_PROGRAM_A_TASK_RUNS: &str = "/bin/sleep";

/// What:
///  The name that program is given on its own command line.
/// Why:
///  A listing of the tasks this host runs shows the name a program was started under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NAME_A_TASK_RUNS_UNDER = 'sleep';
/// ```
const THE_NAME_A_TASK_RUNS_UNDER: &str = "sleep";

/// What:
///  How long the task waits before it would end by itself.
/// Why:
///  A task the control fails to end must not outlive the test,
///  so its hold is longer than anything the control does and shorter than a gate's own deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOLD_SECONDS = '30';
/// ```
const THE_HOLD_SECONDS: &str = "30";

/// What:
///  The device the three standard streams of a task are pointed at.
/// Why:
///  A task whose output nobody reads must give this run's output pipe back by holding none (issue 6463).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NULL_DEVICE = '/dev/null';
/// ```
const THE_NULL_DEVICE: &str = "/dev/null";

/// What:
///  One `clone3(2)` call's arguments,
///  field for field as `linux/sched.h` lays them out.
/// Why:
///  `clone3` is the one call that takes a number for the task it starts,
///  and its arguments are one structure rather than seven separate ones,
///  so the structure is written here as the kernel reads it.
/// Gotcha:
///  The fields are 64 bits each whatever they hold,
///  and the kernel reads only as many as the size this call states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneArguments = { flags: bigint; pidfd: bigint; childTid: bigint; parentTid: bigint; exitSignal: bigint; stack: bigint; stackSize: bigint; tls: bigint; setTid: bigint; setTidSize: bigint; cgroup: bigint };
/// ```
#[derive(Default)]
#[repr(C)]
struct CloneArguments {
    /// The `CLONE_*` bits,
    /// none of which this control asks for.
    flags: u64,
    /// Where the kernel writes the new task's descriptor,
    /// which this control does not ask for.
    pidfd: u64,
    /// Where to write the new task's own thread number,
    /// which this control does not ask for.
    child_tid: u64,
    /// Where to write the new task's number in the parent,
    /// which this control does not ask for.
    parent_tid: u64,
    /// The signal the new task's end sends the parent,
    /// which is `SIGCHLD` for a child to be waited for.
    exit_signal: u64,
    /// The top of the new task's stack,
    /// which is zero because this task shares no memory with its parent.
    stack: u64,
    /// How big that stack is,
    /// which is zero for the same reason.
    stack_size: u64,
    /// The new task's thread-local storage,
    /// which this control sets nothing for.
    tls: u64,
    /// Where the numbers asked for are written,
    /// one per namespace level from the innermost out.
    set_tid: u64,
    /// How many numbers that place holds,
    /// which is one:
    /// this PID namespace's own level.
    set_tid_size: u64,
    /// The control group the new task joins,
    /// which this control names none of.
    cgroup: u64,
}

/// What:
///  A task started under a number a control chose,
///  held by that number alone.
/// Why:
///  `clone3(2)` answers a number and no `Child`,
///  so the task is ended and waited for here,
///  and it leads a group of its own that the thread's fixtures end however the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ATaskOfANumber { readonly #number: number; static start(number: number): ATaskOfANumber; hasEnded(): boolean; end(): void; }
/// ```
pub(crate) struct ATaskOfANumber {
    /// The number this task holds in this PID namespace,
    /// which is also the number of the group it leads.
    number: i32,
}

impl ATaskOfANumber {
    /// What:
    ///  Start one task whose number in this PID namespace is `number`,
    ///  running a program that waits until the control ends it.
    /// Why:
    ///  This is how the number a task held comes to another task:
    ///  `clone3(2)`'s `set_tid` gives a task the number the caller names,
    ///  and a control that asks for it needs no write of the namespace's counter,
    ///  and so no `/proc/sys`,
    ///  which the gate's container's procfs does not show.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const task = ATaskOfANumber.start(3000000); // the kernel gives the task that number or the call fails
    /// ```
    pub(crate) fn start(number: i32) -> ATaskOfANumber {
        // The number asked for, held in a variable of its own because the kernel reads it through the pointer below.
        let asked: libc::pid_t = number;
        // The fields this control fills: the signal the parent waits for, where the number asked for is written, and
        // that one number is asked for.
        let arguments: CloneArguments = CloneArguments {
            exit_signal: u64::try_from(libc::SIGCHLD).expect("a signal number fits"),
            set_tid: std::ptr::addr_of!(asked).addr() as u64,
            set_tid_size: 1,
            ..CloneArguments::default()
        };
        // The program, its one argument and the device its streams go to are built here, before the start, so the
        // child does nothing but hand itself to the kernel.
        let program: CString = CString::new(THE_PROGRAM_A_TASK_RUNS).expect("a path holds no NUL");
        let name: CString = CString::new(THE_NAME_A_TASK_RUNS_UNDER).expect("a name holds no NUL");
        let hold: CString = CString::new(THE_HOLD_SECONDS).expect("a duration holds no NUL");
        let null_device: CString = CString::new(THE_NULL_DEVICE).expect("a path holds no NUL");
        // What: the command line the task runs under, as the kernel reads it: each argument's text, then a null.
        // Why: `execv` takes an array of pointers closed by one null pointer, and the name is what a listing shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const argv = [name, hold, null];
        // ```
        let argv: [*const libc::c_char; 3] = [name.as_ptr(), hold.as_ptr(), std::ptr::null()];
        // SAFETY: the arguments structure and the number it points at outlive the call, and the kernel reads no other
        // memory of ours.
        let started: libc::c_long = unsafe {
            libc::syscall(
                libc::SYS_clone3,
                std::ptr::addr_of!(arguments),
                std::mem::size_of::<CloneArguments>(),
            )
        };
        if started == 0 {
            // What: this branch is the new task: `clone3` answers zero inside it, and this process's own copy of the
            //  code goes on here, in memory of its own.
            // Why: the task leads a group of its own, dies with the thread that started it, holds no stream of this run,
            //  and becomes the waiting program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // setpgid(0, 0); prctl(PR_SET_PDEATHSIG, SIGKILL); quiet(); execv(program, argv);
            // ```
            // SAFETY: every call here is one the kernel allows between a fork and an `exec`, and each takes only the
            // values built above.
            unsafe {
                libc::setpgid(0, 0);
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0);
                let quiet: libc::c_int = libc::open(null_device.as_ptr(), libc::O_RDWR);
                if quiet >= 0 {
                    for stream in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
                        libc::dup2(quiet, stream);
                    }
                }
                libc::execv(program.as_ptr(), argv.as_ptr());
                libc::_exit(127);
            }
        }
        assert!(
            started > 0,
            "the kernel starts a task of the number this control asks for {number}: {}",
            std::io::Error::last_os_error()
        );
        let made: i32 = i32::try_from(started).expect("a task's number fits");
        assert_eq!(
            made, number,
            "the kernel gives the task the number this control asked for"
        );
        wait_until_it_leads_its_own_group(number);
        own_group_of_number(u32::try_from(number).expect("a task's number is not negative"));
        return ATaskOfANumber {
            number,
        };
    }

    /// What:
    ///  Whether the task has ended,
    ///  which reaps it when it has.
    /// Why:
    ///  A task that took a number and is still there is what a control's signal must not reach,
    ///  so the control asks the kernel rather than trusting the count it did.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasEnded(): boolean; // waitpid(number, WNOHANG) === number
    /// ```
    pub(crate) fn has_ended(&self) -> bool {
        let mut status: libc::c_int = 0;
        // SAFETY: `waitpid` writes the status of the task this control started into that place and touches no other
        // memory of ours.
        let answered: libc::pid_t =
            unsafe { libc::waitpid(self.number, std::ptr::addr_of_mut!(status), libc::WNOHANG) };
        return answered == self.number;
    }

    /// What:
    ///  End the task and reap it.
    /// Why:
    ///  The control ends what it started on every path,
    ///  and a task whose end was already reaped answers that it has no child left,
    ///  which is not a failure here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): void; // kill(number, SIGKILL); waitpid(number, 0)
    /// ```
    pub(crate) fn end(self) {
        // SAFETY: `kill` names the task this control started and touches no memory of ours.
        unsafe {
            libc::kill(self.number, libc::SIGKILL);
        }
        let mut status: libc::c_int = 0;
        // SAFETY: as in `has_ended`.
        unsafe {
            libc::waitpid(self.number, std::ptr::addr_of_mut!(status), 0);
        }
    }
}

/// What:
///  Wait,
///  bounded,
///  until the task of `number` leads the group of that number.
/// Why:
///  The task makes itself a group leader between its own start and its `exec`,
///  and the thread's fixtures end a group only by a number they were given after proving it holds a member,
///  so a read before that would register a group that names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let attempt = 0; attempt < TRIES; attempt += 1) { if (getpgid(number) === number) return; sleep(PAUSE); } throw new Error(`the task ${number} never led a group of its own`);
/// ```
fn wait_until_it_leads_its_own_group(number: i32) {
    for _attempt in 0..TRIES_FOR_THE_TASK_S_OWN_GROUP {
        // SAFETY: `getpgid` takes a number and touches no memory of ours.
        let group: libc::pid_t = unsafe { libc::getpgid(number) };
        if group == number {
            return;
        }
        std::thread::sleep(PAUSE_BEFORE_ANOTHER_TRY);
    }
    panic!(
        "the task {number} never led a group of its own, so nothing of this control would end it"
    );
}
