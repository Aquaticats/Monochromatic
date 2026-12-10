//! What:
//!  A control's own body run in a child process of this test binary,
//!  which lowers its own descriptor limit.
//! Why:
//!  A soft descriptor limit belongs to the whole process,
//!  and `cargo test` runs a crate's tests as threads of one process,
//!  so a control that lowered it in the process the run holds
//!  made every other test of that run fail with `EMFILE` (`Too many open files`) on its next open,
//!  for a reason that had nothing to do with what it tested (issue 6492).
//!  The child runs one test and ends with it,
//!  so the limit reaches nothing else,
//!  and `set_soft_limit` refuses to lower the limit in any other process,
//!  naming the starter below.
//!  A child whose control works in a fixture takes the directory from `child_directory` rather than `fixture`,
//!  because a fixture arms the run's watchdog,
//!  and the thread it starts opens descriptors of `/proc` between the count a control reads and the work it measures,
//!  which left a walk one descriptor short in the container gate (issue 6478).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // in the parent: startedThisTestInAChild(modulePath, 'the_control', fixture('some-fixture')); return;
//! // in the child:  const root = childDirectory(); // ...the measured work, under this process's own limit...
//! ```

/// What:
///  The request for one child of this test binary,
///  and the check that the one test it ran passed.
///  `ChildTest` is that request,
///  and `passed` starts it,
///  waits for it with a deadline and reads what it said.
/// Why:
///  Every child of this crate's test binary is started in one place (`child_test_process.rs`),
///  so the process is owned and its wait is bounded,
///  and its own failure reaches the control that started it,
///  with the child's own words.
use super::child_test_process::{
    ChildTest,
    passed,
};
/// What:
///  `OsStr` is borrowed operating-system text of raw bytes,
///  whose sibling is `String`,
///  an owned UTF-8 buffer.
/// Why:
///  The fixture directory travels to the child in the environment,
///  which holds bytes and not necessarily UTF-8.
use std::ffi::OsStr;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` an owned one,
///  whose siblings are `&str` and `String`,
///  which are text.
/// Why:
///  The parent names the directory it made,
///  and the child answers it as a path of its own.
use std::path::{
    Path,
    PathBuf,
};

/// The variable whose presence marks the child this file starts,
/// which is the only process a control may lower a descriptor limit in.
const CHILD_VARIABLE: &str = "DISPOSABLE_TEST_FOLDERS_DESCRIPTOR_LIMIT_CHILD";

/// The variable that carries the fixture directory the child works in,
/// set only by a control that works in one.
const CHILD_DIRECTORY_VARIABLE: &str = "DISPOSABLE_TEST_FOLDERS_DESCRIPTOR_LIMIT_CHILD_DIRECTORY";

/// What:
///  Whether this process is a child this file started,
///  which is the only process a control may lower a descriptor limit in.
/// Why:
///  The refusal and the control's own body ask this one question,
///  so a process is the child,
///  or is not,
///  by one variable read in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisProcessIsTheChild(): boolean { return process.env[CHILD_VARIABLE] !== undefined; }
/// ```
pub fn this_process_is_the_child() -> bool {
    return std::env::var_os(CHILD_VARIABLE).is_some();
}

/// What:
///  Refuse to lower a soft descriptor limit in a process that is not a child this file started,
///  naming the starter that makes the calling process one.
/// Why:
///  `set_soft_limit` calls this before it lowers anything,
///  so a control that forgot the child fails at its own first line,
///  every time it runs,
///  instead of making the rest of a threaded run fail with `EMFILE` now and then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseOutsideTheChild(): void { assert(thisProcessIsTheChild(), 'lower it in a child of the control\'s own, which started_this_test_in_a_child starts'); }
/// ```
pub fn refuse_outside_the_child() {
    assert!(
        this_process_is_the_child(),
        "the soft descriptor limit belongs to the whole process, and `cargo test` runs a crate's tests as threads of \
         one process, so lowering it here fails every other test of this run with `EMFILE`: lower it in a child of \
         the control's own, which `super::descriptor_limit_child_test_support::started_this_test_in_a_child` \
         starts"
    );
}

/// What:
///  The fixture directory the parent made for this child,
///  in the child,
///  and nothing in the process that started it.
/// Why:
///  The body of a control is one function in both processes,
///  so this answer is what hands the child its fixture;
///  taking the directory this way keeps the watchdog,
///  and the descriptors its looks open,
///  out of the process whose room is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function childDirectory(): string | undefined { return process.env[CHILD_DIRECTORY_VARIABLE]; }
/// ```
pub fn child_directory() -> Option<PathBuf> {
    return std::env::var_os(CHILD_DIRECTORY_VARIABLE).map(PathBuf::from);
}

/// What:
///  Start this same test in a child process of the test binary,
///  working in `directory` when the control works in a fixture,
///  and fail this control with everything the child said when its one test did not pass.
/// Why:
///  The descriptor limit the child lowers then belongs to a process of its own,
///  and a child that panics,
///  hangs or runs no test,
///  fails here with its own words
///  instead of leaving the parent's other tests to fail with `EMFILE`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startedThisTestInAChild(module: string, name: string, directory?: string): void {
///   passed({ exactTest: `${module.split('::').slice(1).join('::')}::${name}`, environment: [[CHILD_VARIABLE, '1'], ...(directory === undefined ? [] : [[CHILD_DIRECTORY_VARIABLE, directory]])] });
/// }
/// ```
pub fn started_this_test_in_a_child(
    module: &str,
    name: &str,
    directory: Option<&Path>,
) {
    // What:     a growable list of the child's environment, each entry a variable name and the value it holds.
    //           A fixed-length array (`[(&str, &OsStr); 2]`) would need a value for the entry a control without a
    //           fixture never sets.
    // Why:      the child has to learn that it is the child, and which fixture is its own, before it starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment: [string, string][] = [[CHILD_VARIABLE, '1']];
    // ```
    let mut environment: Vec<(&str, &OsStr)> = vec![(CHILD_VARIABLE, OsStr::new("1"))];
    if let Some(fixture) = directory {
        environment.push((CHILD_DIRECTORY_VARIABLE, fixture.as_os_str()));
    }
    // What:     the path libtest answers to: the module path without the crate's own first segment, and the test's name.
    // Why:      `--exact` matches this text and nothing else, so a path that is wrong would run no test at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = `${module.split('::').slice(1).join('::')}::${name}`;
    // ```
    let path: String = format!(
        "{}::{name}",
        module.split_once("::").map_or(module, |(_, rest)| {
            return rest;
        })
    );
    // What:     the one call that starts the child: `ChildTest` is the request, its two streams are pipes this call
    //           reads, and `..ChildTest::default()` takes every field the request leaves out from the plain request.
    // Why:      the child's own words reach the control that started it when its one test does not pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // passed({ exactTest: path, environment, ...plainRequest() });
    // ```
    passed(ChildTest {
        exact_test: path.as_str(),
        environment: environment.as_slice(),
        ..ChildTest::default()
    });
}

/// What:
///  How many descriptors this process holds now,
///  the directory handle of the listing itself not counted.
/// Why:
///   A limit is set from the count a control read,
///  so the control sweeps exactly the room it means to.
///   The count alone says nothing about the gaps below the descriptors it holds:
///  `RLIMIT_NOFILE` bounds descriptor numbers and not the count of open ones,
///  so a process that inherited a sparse table keeps every gap free under a limit made from this count.
///  Pair such a limit with `leave_free(room)`,
///  which fills the gaps and gives back exactly that room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openDescriptors = () => readdirSync('/proc/self/fd').length - 1;
/// ```
pub fn open_descriptors() -> usize {
    let listed: usize = std::fs::read_dir("/proc/self/fd")
        .expect("the descriptor listing")
        .count();
    return listed - 1;
}

/// What:
///  The two figures a soft descriptor limit is written and read with,
///  kept so the caller can put them back.
/// Why:
///   `set_soft_limit` answers the limit this process had,
///  and only `restore_limit` reads it,
///  so a control never names the structure the kernel answers in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDescriptorLimitThisProcessHad = { current: number; maximum: number };
/// ```
#[derive(Debug)]
pub struct TheDescriptorLimitThisProcessHad {
    /// The soft limit that stood,
    /// which `restore_limit` writes back.
    current: u64,
    /// The hard limit,
    /// which a soft limit may never pass.
    maximum: u64,
}

/// What:
///  Sets the soft descriptor limit to `soft`,
///  in the child of a control's own where a test may lower it,
///  and answers the limit it replaced,
///  so the caller restores it.
/// Why:
///   A descriptor limit is the privilege-free way to make an open fail at `EMFILE`,
///  which is how a control makes the reads of `/proc` a look needs fail.
///   The limit belongs to the whole process,
///  and `cargo test` runs a crate's tests as threads of one process,
///  so a lowering here reaches every other test of the run (issue 6492):
///  the refusal turns that into a failure of the control that asked,
///  every time it runs.
///   A limit made from `open_descriptors` is the room the caller asked for only where the table below it is full:
///  the limit bounds descriptor numbers and not the count of open ones,
///  so a process that inherited a sparse table,
///  as a test run started from an editor's terminal does,
///  keeps its gaps free and gets more room than it named.
///  Pair every limit with `leave_free(room)`,
///  which fills the gaps below it and gives back exactly that room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseOutsideTheChild(); const before = getrlimit('nofile'); setrlimit('nofile', { soft }); return before;
/// ```
pub fn set_soft_limit(soft: u64) -> TheDescriptorLimitThisProcessHad {
    refuse_outside_the_child();
    // What:     the kernel's own record of this process's descriptor limit: two numbers, the soft one and the hard one.
    // Why:      the hard one is what a soft one may not pass, and the soft one is what is put back below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const had: { rlim_cur: number; rlim_max: number } = getrlimit(RLIMIT_NOFILE);
    // ```
    let mut had: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // What:     the system call that reads one resource limit into `had`, which answers 0 when it worked.
    // Why:      the limit that stood has to travel back to the caller, so it must be read before it is changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (getrlimit(RLIMIT_NOFILE, had) !== 0) throw new Error('the limit could not be read');
    // ```
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut had) };
    assert_eq!(read, 0, "the soft descriptor limit can be read");
    let lowered: libc::rlimit = libc::rlimit {
        rlim_cur: soft,
        rlim_max: had.rlim_max,
    };
    // What:     the system call that writes the pair above as this process's descriptor limit.
    // Why:      the control's sweep needs the limit to stand exactly where it asked, so a refusal to set it is fatal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setrlimit(RLIMIT_NOFILE, lowered) !== 0) throw new Error('a soft limit below the hard one can be set');
    // ```
    let written: libc::c_int = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &lowered) };
    assert_eq!(written, 0, "a soft limit below the hard one can be set");
    // What:     the pair the caller puts back, wrapped so only `restore_limit` reads it.
    // Why:      the kernel's two figures are the caller's to keep, not to interpret.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { current: had.rlim_cur, maximum: had.rlim_max };
    // ```
    return TheDescriptorLimitThisProcessHad {
        current: had.rlim_cur,
        maximum: had.rlim_max,
    };
}

/// What:
///  Puts a soft descriptor limit back to the value `set_soft_limit` answered,
///  which only the child that lowered it calls.
/// Why:
///   A child's own ending would put the limit back anyway,
///  and a control that lowers it twice in one body needs the limit it started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setrlimit('nofile', before);
/// ```
pub fn restore_limit(before: TheDescriptorLimitThisProcessHad) {
    let again: libc::rlimit = libc::rlimit {
        rlim_cur: before.current,
        rlim_max: before.maximum,
    };
    // What:     the system call that writes the limit this process had before the control lowered it.
    // Why:      an assertion after the sweep asks the process's own room, so the limit must be back where it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setrlimit(RLIMIT_NOFILE, again) !== 0) throw new Error('the limit can be raised back to the hard one');
    // ```
    let written: libc::c_int = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &again) };
    assert_eq!(written, 0, "the limit can be raised back to the hard one");
}

/// What:
///  Opens descriptors until `free` of them are left under the limit,
///  and answers the ones held.
/// Why:
///   The caller drops them when the step under test is done,
///  so exactly `free` opens work for as long as that step runs,
///  whichever gaps the table the process inherited held below the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = openUntilFree(free); // dropped when the step ends
/// ```
pub fn leave_free(free: usize) -> Vec<std::fs::File> {
    // What:     a growable list of the descriptors this call took, each an open file the caller drops.
    // Why:      the caller holds them for exactly as long as the step under test runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held: File[] = [];
    // ```
    let mut held: Vec<std::fs::File> = Vec::new();
    loop {
        match std::fs::File::open("/dev/null") {
            Ok(file) => held.push(file),
            Err(error) => {
                assert_eq!(
                    error.raw_os_error(),
                    Some(libc::EMFILE),
                    "only the limit stops the opens: {error}"
                );
                break;
            }
        }
    }
    // Give back `free` of them, so that exactly that many opens still work.
    for _ in 0..free {
        held.pop();
    }
    // What the step under test sees must be exactly that room:
    // an open one past it fails with `EMFILE`,
    // so a limit that was set from a stale count is reported here and not as a look that answered.
    let mut probes: Vec<std::fs::File> = Vec::new();
    for _ in 0..free {
        probes.push(
            std::fs::File::open("/dev/null").expect("the room that was given back is usable"),
        );
    }
    let refused: std::io::Error = std::fs::File::open("/dev/null")
        .expect_err("the limit refuses the open after the room it leaves");
    assert_eq!(
        refused.raw_os_error(),
        Some(libc::EMFILE),
        "only the limit stops the open after the room it leaves: {refused}"
    );
    drop(probes);
    return held;
}

/// The controls of this file,
/// which it declares as the sibling files declare theirs
/// because this crate's index keeps the folder's file names and not their test files.
#[cfg(test)]
#[path = "descriptor_limit_child_test_support_tests.rs"]
mod descriptor_limit_child_test_support_tests;
