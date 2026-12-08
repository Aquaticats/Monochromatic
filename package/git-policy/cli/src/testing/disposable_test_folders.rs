//! What:
//!  Every helper a test needs to make a disposable folder,
//!  to keep or remove it,
//!  and to own the helper processes that work in it.
//! Why:
//!  These helpers name no program,
//!  no program variable and no program command,
//!  so a library's own tests can reach them while the library stands on its own
//!  (the source layout plan's section "The test helpers split":
//!  the half that names no program is to leave this package).
//!  The half that starts a program or writes a program's words stays in `test_support.rs`,
//!  and neither half changes what a fixture is.
//!  What stands here:
//!  the watchdog `arm_watchdog` and its quiet window,
//!  the fixtures of one test thread and their removal,
//!  `fixture_with_prefix` and `fixture`,
//!  `age`,
//!  `remove` and `track_for_this_thread`,
//!  `spawn_owned_quiet`,
//!  and the stand-in process table three controls write:
//!  `an_empty_process_table`,
//!  `A_HIDDEN_PROGRAMS_UNLISTED_NAME` and `saying_its_program_is`.
//!  What stands in a file of its own beside this one:
//!  `fixture_root`,
//!  `settle_fixture`,
//!  `this_test_binary`,
//!  `forbid_core_dumps`,
//!  and the removal of a whole tree in `fixture_support_shared_by_both_test_targets.rs`,
//!  `spawn_owned`,
//!  `own_group` and `end_owned_groups` in `test_process_owner.rs`,
//!  `SharedSink` and `ActionSink` in `fixture_notice_sinks.rs`,
//!  `run_child_under_file_size_limit` in `file_size_limit_child_test_support.rs`,
//!  `run_the_body_where_no_thread_can_start` in `no_threads_child_test_support.rs`,
//!  the rendezvous and its patience in `parallel_test_support.rs`,
//!  `run_the_body_under_umask` in `umask_child_test_support.rs`,
//!  `executable` in `fixture_executable.rs`,
//!  and `while_test_lives` with `end_processes_working_in` in `test_alive.rs`.
//!  `fixture_notice_sinks.rs` reaches its callers through `test_support.rs`;
//!  `file_size_limit_child_test_support.rs`,
//!  `no_threads_child_test_support.rs`
//!  and `parallel_test_support.rs` are modules of the `testing` folder that their callers name directly;
//!  the other files are compiled by path into the binary's test target
//!  (`binary/binary_tests.rs` and the `binary/binary_support_*` files),
//!  and `test_process_owner.rs` into `reading_what_a_commit_would_save/scanning_those_bytes_for_forbidden_strings/candidate_consumer_tests.rs` as well,
//!  so a later step moves them together with the paths that reach them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // disposable-test-folders/index.ts: one `export * from './file'` per helper below.
//! // fixture(name); fixtureWithPrefix(prefix, name); age(path); remove(root);
//! // armWatchdog(); spawnOwnedQuiet(command); anEmptyProcessTable(root);
//! // saying_its_program_is(table, pid, name); trackForThisThread(root);
//! ```

/// What:
///  `Path` is a borrowed file-system path,
///  the way TS's `string` names a file without owning it,
///  and `PathBuf` is the owned form a helper hands back.
///  The siblings a reader may expect are `&str` (no path operations) and `OsString` (a name that need not be text).
/// Why:
///  A fixture root is handed to its caller as an owned `PathBuf`,
///  while every path this file is given is only looked at,
///  so it stays borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string;    // borrowed view
/// // type PathBuf = string; // owned copy
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `Command` is a program waiting to be started,
///  holding its words and its environment,
///  and `Child` is the running program that starting it answered.
///  The siblings a reader may expect are `Output` (a program that already ended) and `Stdio` (one stream of it).
/// Why:
///  `spawn_owned_quiet` changes the three streams of the command it is given and answers the child it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Command = { argv: string[]; stdio: 'pipe' | 'ignore' };
/// // type Child = { pid: number };
/// ```
use std::process::{
    Child,
    Command,
};

/// What:
///  `end_processes_working_in` ends every process whose working folder is inside one fixture,
///  so the folder can be removed while nothing holds it.
/// Why:
///  The helper processes die before their folders do,
///  and the file that knows how to find them is `test_alive.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endProcessesWorkingIn } from './test_alive';
/// ```
use super::test_alive::end_processes_working_in;

/// What:
///  `end_owned_groups` ends every process group this thread started,
///  and `spawn_owned` starts a program in a group of its own.
/// Why:
///  A helper that outlives its test holds the fixture folder open,
///  and `test_process_owner.rs` is the one file that decides when such a helper dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endOwnedGroups, spawnOwned } from './test_process_owner';
/// ```
use super::test_process_owner::{
    end_owned_groups,
    spawn_owned,
};

/// What:
///  The folder lifecycle both test targets run on:
///  the run's fixture root,
///  the one folder of a call,
///  its removal,
///  and whether this run asked for every fixture to be kept.
/// Why:
///  The two targets each kept a copy of these helpers once and the copies drifted apart,
///  so the file both targets include by path holds them,
///  and this module reaches it as one more file of the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureRoot, forbidCoreDumps, keepingTheFixtures, madeFixtureFolder, settleFixture } from './fixture_support_shared_by_both_test_targets';
/// ```
use super::fixture_support_shared_by_both_test_targets::{
    fixture_root,
    forbid_core_dumps,
    keeping_the_fixtures,
    made_fixture_folder,
    remove_the_fixture,
    settle_fixture,
};

/// What:
///  How long the run may show no sign of work before the watchdog ends it.
/// Why:
///  A run that is moving is left alone,
///  however long it takes:
///  the slowest test of this crate's families spends most of its time waiting for the disk
///  (measured 2026-11-08 on this host:
///  43 of 47 s of one test alone,
///  and 64 of 69 s of another while its family ran,
///  in the btrfs transaction and log commit waits),
///  so a wall clock ended tests that were working.
///  The longest stretch any process of those families showed nothing was 8.0 s of a test and the command it ran together,
///  and 0.0 s for every test that the disk made slow,
///  so this window is 15 times the longest quiet stretch measured
///  (`doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md`).
///  A sibling constant of type `u32` would hold the number of a plain unit a person reads;
///  `Duration` is the form the watchdog's own call takes,
///  and `u64` inside it is the width `Duration::from_secs` accepts on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIET_WINDOW = 120_000; // milliseconds
/// ```
pub(crate) const QUIET_WINDOW: std::time::Duration = std::time::Duration::from_secs(120);

/// What:
///  `arm_watchdog` ends the test process once the run has shown no sign of work for `QUIET_WINDOW`.
/// Why:
///  A run that is stuck shows nothing:
///  no task able to run,
///  none waiting for the disk,
///  no processor time,
///  no bytes moved,
///  and no process or task started (`run_progress.rs`).
///  Without it a mutant that leaves a lock held or ignores a deadline hangs the run until an outside timeout,
///  which the mutation tool records as a timeout instead of a failed test.
///  The first fixture of the run arms it;
///  later calls do nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armWatchdog(): void; // once per process: start the quiet-time reader
/// ```
pub(crate) fn arm_watchdog() {
    // What: `Once` runs a piece of work exactly one time for the whole process however many threads arrive.
    // Why: every fixture of the run calls this, and one watchdog is what the run needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // let armed = false; if (armed) return; armed = true;
    // ```
    static ARMED: std::sync::Once = std::sync::Once::new();
    // What: `call_once` runs the closure below only for the first caller and waits for it in the others.
    // Why: a second watchdog would read the same counters twice and end nothing sooner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // if (!armed) { armed = true; watch(QUIET_WINDOW); }
    // ```
    ARMED.call_once(|| {
        // A process that is given no thread (a control of a site that starts threads) runs without the watchdog; its parent has its own.
        let _armed: Option<std::thread::JoinHandle<()>> =
            crate::testing::run_progress::watchdog::watch(QUIET_WINDOW);
    });
}

/// What:
///  The fixtures one test thread created,
///  removed when the thread ends however the test ended.
/// Why:
///  The helper process groups are owned by `test_process_owner.rs`,
///  so this registry holds only the folders.
///  A `Vec<PathBuf>` is the shape here rather than a `HashSet<PathBuf>`:
///  the folders are removed in the order they were made,
///  and a set would lose that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ThreadFixtures = { roots: string[] }; // one list per test thread
/// ```
struct ThreadFixtures {
    /// Roots to remove.
    roots: std::cell::RefCell<Vec<PathBuf>>,
}

/// A panic unwinds the test thread,
/// which runs this.
impl Drop for ThreadFixtures {
    fn drop(&mut self) {
        // The helpers die first, so no process is left in a directory that is about to be removed.
        end_owned_groups();
        // What: this run's answer to "keep every fixture" is asked of the file that knows the run's own variable name.
        // Why: the fixture code below names no program and no program variable, so the harness's decision is passed in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keep = keepingTheFixtures();
        // ```
        let keep: bool = keeping_the_fixtures();
        for root in self.roots.borrow().iter() {
            end_processes_working_in(root.as_path());
            settle_fixture(root.as_path(), keep);
        }
    }
}

thread_local! {
    /// The fixtures of the running test thread.
    static THREAD_FIXTURES: ThreadFixtures = const { ThreadFixtures { roots: std::cell::RefCell::new(Vec::new()) } };
}

/// What:
///  Start a helper process whose output nobody reads,
///  with its three standard streams on the null device.
/// Why:
///  A stand-in that `exec`s a long sleep inherits this run's output pipe and holds it open,
///  so a caller that pipes the run's output waits for a process the run has already lost (issue 6463);
///  a program whose output nobody reads gives the pipe back by holding none.
/// Gotcha:
///  This overrides whatever streams the caller set,
///  so a control that reads its child's output starts it with `spawn_owned` and says which stream it pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawnOwned(command, { stdio: 'ignore' });
/// ```
pub(crate) fn spawn_owned_quiet(command: &mut Command) -> std::io::Result<Child> {
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    return spawn_owned(command);
}

/// What:
///  Make one empty fixture directory for this call of this test,
///  under a prefix that keeps the fixtures of different support modules apart.
/// Why:
///   Every call names a folder of its own,
/// so two tests that pass the same name never share one,
///  and neither removes the other's live folder:
/// the folder carries the process's number and the number this call took,
/// and the name the test writes.
/// A folder of a run that was killed may carry this process's number and this call's number,
///  so one that exists is removed first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureWithPrefix(prefix: string, name: string): string; // mkdir under the run's fixture root
/// ```
pub(crate) fn fixture_with_prefix(
    prefix: &str,
    name: &str,
) -> PathBuf {
    arm_watchdog();
    forbid_core_dumps();
    let root: PathBuf = made_fixture_folder(fixture_root().as_path(), prefix, name);
    THREAD_FIXTURES.with(|fixtures| {
        fixtures.roots.borrow_mut().push(root.clone());
    });
    return root;
}

/// Create one empty fixture directory for this call of this test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture(':name'); // under the unit tests' own prefix
/// ```
pub(crate) fn fixture(name: &str) -> PathBuf {
    return fixture_with_prefix("native-unit", name);
}

/// What:
///  An empty stand-in process table for one fixture:
///  a folder under the fixture's root that holds no process,
///  which a removal reads in place of this machine's `/proc`.
/// Why:
///   A removal of a whole worktree reads every process of the account to see whether one works in it,
///  and a control that read the machine's own table would depend on every program every other session runs:
///  a program started after the fixture's worktree was made keeps that worktree,
///  and issue 6475's container gate refused a removal over another test's process.
///  A control about a process working inside the worktree writes the entry it needs here instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = anEmptyProcessTable(fixtureRoot); // a folder that holds no process
/// ```
pub(crate) fn an_empty_process_table(root: &Path) -> PathBuf {
    let table: PathBuf = root.join("proc");
    // A table that cannot be made is no table at all, so the control stops here rather than reading the machine's.
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    return table;
}

/// What:
///  The name a stand-in hidden process shows when a control is about one the wrapper's list of programs does not hold.
/// Why:
///   A hidden process keeps its worktree by its program's name being unknown to the program,
///  and a fixture named as the screen locker is would be gone past instead,
///  so each control that means "this process may be working there" says which name it runs under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = 'a-hidden-program'; // no list entry matches it
/// ```
pub(crate) const A_HIDDEN_PROGRAMS_UNLISTED_NAME: &str = "a-hidden-program";

/// What:
///  Write the name a stand-in process table says the kernel shows for the program one process runs,
///  which is the file a read of a hidden process's name reads.
/// Why:
///   The wrapper goes past a hidden process whose kernel-shown name is on its own list of programs,
///  so a control of that rule is the only thing that says which name a stand-in runs,
///  and one helper writes it for every fixture that asks.
///  A name longer than the kernel keeps is written whole and on purpose:
///  the kernel's own cut to fifteen characters is part of what the read must apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// saying_its_program_is(table, 4242, 'kscreenlocker_greet');
/// ```
pub(crate) fn saying_its_program_is(
    table: &Path,
    pid: u32,
    name: &str,
) {
    std::fs::write(
        table.join(pid.to_string()).join("comm"),
        format!("{name}\n"),
    )
    .expect("the name the kernel shows for a stand-in process");
}

/// What:
///  Take a directory this test thread made under the thread's own cleanup,
/// so it is removed when the thread ends however the test ended.
/// Why:
///   A fixture root under the build directory is deep,
/// and a socket name cannot be longer than a socket address holds,
/// so a control of the wrapper's sockets keeps its runtime directory somewhere short and asks for this cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// trackForThisThread(runtimeDirectory) // removed with the thread's fixtures
/// ```
pub(crate) fn track_for_this_thread(root: &Path) {
    THREAD_FIXTURES.with(|fixtures| {
        fixtures.roots.borrow_mut().push(root.to_path_buf());
    });
}

/// What:
///  Move a path's modification time two minutes into the past without following a symbolic link.
/// Why:
///   An index entry whose file is as new as the index file proves nothing by its stat fields,
///  because the command hashes the file again,
///  so a control that needs a provably clean worktree ages its files before the index records them,
/// and one that needs an entry the index cannot vouch for ages the index file instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// age(path); // utimensat(path, twoMinutesAgo, twoMinutesAgo, AT_SYMLINK_NOFOLLOW)
/// ```
pub(crate) fn age(path: &Path) {
    use std::os::unix::ffi::OsStrExt as _;
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("no NUL in a fixture path");
    let past: libc::time_t = (std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs() as libc::time_t;
    let times: [libc::timespec; 2] = [
        libc::timespec {
            tv_sec: past,
            tv_nsec: 0,
        },
        libc::timespec {
            tv_sec: past,
            tv_nsec: 0,
        },
    ];
    // SAFETY: `name` is a NUL-terminated string that outlives the call and `times` holds the two timestamps the call reads.
    let result: libc::c_int = unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            name.as_ptr(),
            times.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    assert_eq!(result, 0, "age {}", path.display());
}

/// Remove only the fixture directory a test created,
/// giving this user back the permission on any directory of it that a test closed,
/// waiting within a bound while it still gains entries,
/// and saying what it still held when the wait ran out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// remove(root); // the same patient removal every fixture ends with
/// ```
pub(crate) fn remove(root: &Path) {
    remove_the_fixture(root);
}
