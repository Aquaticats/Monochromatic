//! Controls for stopping a push on no progress,
//! with real Git pushing to a local bare remote whose `pre-receive` hook
//! shapes the progress:
//! it sleeps (no data moves),
//! or it prints a line every moment for a while (data keeps moving).
//! No load is
//! generated:
//! the hooks sleep between lines.
//! Why:
//!  A fixed 30 second deadline stopped slow pushes that were still moving data and let a stuck push take its whole
//!  deadline.
//! The stop is now on a stall (no data moved by the push or anything it started,
//! and no open connection to a
//!  remote),
//! and no total time ends a push that keeps showing progress.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect((await runBoundedPush(pushToHookThatTicks, { stallMs: 1500 })).exitCode).toBe(0);
//! ```
#![cfg(unix)]

use crate::lock::push_lock_clearing::run_bounded_push;
use crate::push::one_push_attempt_and_its_failure::PushAttempt;
use crate::push::push_deadline_and_patience_settings::{
    DEFAULT_PUSH_DEADLINE,
    PUSH_DEADLINE_VARIABLE,
    connected_window,
    push_patience,
};
use crate::push::push_minimum_rate::PUSH_MINIMUM_RATE_VARIABLE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::command_of;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::STOPPED_EXIT_CODE;
use crate::testing::test_support::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::testing::test_support::fixture_git_commands::with_no_account_setting::git;
use crate::testing::test_support::fixture_repository_makers::repository;
use crate::testing::test_support::scratch_environment;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::time::{
    Duration,
    Instant,
};

/// The stall window of the controls:
/// several sampling intervals,
/// short enough to wait for.
const STALL: Duration = Duration::from_millis(2000);

/// The stall window of the control that keeps moving:
/// a dozen ticks,
/// so a loaded host that delays a few lines does not make
///  the push stall,
/// and both phases below run longer than this window.
const PROGRESS_STALL: Duration = Duration::from_millis(3000);

/// How long the `post-receive` hook of the control that keeps moving waits for its disk,
/// longer than the stall window.
const POST_PHASE_HOLD: Duration = Duration::from_millis(4500);

/// How long a loaded host may take over a stop beyond its limit and the grace.
const STOP_SLACK: Duration = Duration::from_secs(30);

/// The grace after the polite stop request.
const GRACE: Duration = Duration::from_secs(2);

/// The pause between two lines of a hook that keeps moving data,
/// much shorter than the stall window.
const TICK: &str = "0.25";

/// What the remote's `pre-receive` hook does.
#[derive(Clone, Copy, Debug)]
enum Hook {
    /// Sleeps:
    /// no data moves.
    Silent,
    /// Prints a line every tick for a while longer than the stall window,
    /// then lets the push through.
    ProgressThenAccept,
}

impl Hook {
    /// The hook's script.
    fn script(self) -> String {
        return match self {
            // One process that starts none: a loop would start a `sleep` each turn, and the meter counts that as work.
            Hook::Silent => String::from("#!/bin/sh\nexec sleep 600\n"),
            Hook::ProgressThenAccept => format!(
                "#!/bin/sh\ni=0\nwhile [ $i -lt 20 ]; do echo tick >&2; sleep {TICK}; i=$((i+1)); done\nexit 0\n"
            ),
        };
    }
}

/// A repository and a bare remote with the hook,
/// and the push command for them.
struct Stage {
    /// The fixture directory,
    /// removed at the end.
    root: PathBuf,
    /// The working repository.
    repo: PathBuf,
    /// Variables the push gets besides the wrapper's:
    /// the settings of the `post-receive` probe,
    /// if the stage has one.
    extra_environment: Vec<(String, String)>,
}

/// Build the stage.
fn stage(
    name: &str,
    hook: Hook,
) -> Stage {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    let script: PathBuf = remote.join("hooks").join("pre-receive");
    std::fs::write(script.as_path(), hook.script()).expect("hook");
    std::fs::set_permissions(script.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook mode");
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    return Stage {
        root,
        repo,
        extra_environment: Vec::new(),
    };
}

/// Make the remote's `post-receive` hook hold a thread in disk wait for `hold` after the push was accepted:
/// the phase after
///  the hook is shaped exactly,
/// where it would otherwise be whatever the disk under the test makes of the ref update.
fn hold_disk_wait_after_hook(
    stage: &mut Stage,
    hold: Duration,
) {
    let probe: Command = disk_wait_command(hold, "exit", None);
    let line: String = std::iter::once(probe.get_program().to_string_lossy().into_owned())
        .chain(probe.get_args().map(|argument| {
            return argument.to_string_lossy().into_owned();
        }))
        .map(|word| {
            return format!("'{word}'");
        })
        .collect::<Vec<String>>()
        .join(" ");
    let script: PathBuf = stage
        .root
        .join("remote.git")
        .join("hooks")
        .join("post-receive");
    std::fs::write(script.as_path(), format!("#!/bin/sh\nexec {line}\n")).expect("hook");
    std::fs::set_permissions(script.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook mode");
    for (name, setting) in probe.get_envs() {
        if let Some(value) = setting {
            stage.extra_environment.push((
                name.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            ));
        }
    }
}

/// The push of the stage,
/// with the environment the wrapper gives its pushes.
fn push_command(stage: &Stage) -> Command {
    let mut command: Command = Command::new("/usr/bin/git");
    command
        .args(["push", "--quiet", "origin", "main"])
        .current_dir(stage.repo.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/nonexistent-global-config")
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "core.lockfilePid")
        .env("GIT_CONFIG_VALUE_0", "true");
    for (name, value) in &stage.extra_environment {
        command.env(name, value);
    }
    return command;
}

/// Run the push of a stage under a patience,
/// with its time.
/// Why the stage's own variables are handed over as well:
///   The clock reads the least traffic a connection must carry from the environment the runner is given,
/// not from
///  the child's,
/// so a control that sets a floor must give it here.
fn run(
    stage: &Stage,
    patience: Patience,
) -> (PushAttempt, Duration) {
    let mut environment: Vec<(OsString, OsString)> = scratch_environment();
    for (name, value) in &stage.extra_environment {
        environment.push((OsString::from(name), OsString::from(value)));
    }
    let started: Instant = Instant::now();
    let attempt: PushAttempt =
        run_bounded_push(push_command(stage), patience, GRACE, environment.as_slice())
            .expect("runs");
    return (attempt, started.elapsed());
}

/// A push that keeps moving data past the stall window,
/// then waits for its disk past it again (the phase after the hook is shaped
/// by a probe,
/// so it is exact),
/// is not stopped,
/// and finishes.
#[test]
fn a_push_that_keeps_moving_data_past_the_stall_window_is_not_stopped() {
    let mut stage: Stage = stage("patience-progress", Hook::ProgressThenAccept);
    hold_disk_wait_after_hook(&mut stage, POST_PHASE_HOLD);
    // The hook prints a few bytes every quarter second, which is a trickle under the shipped floor; this control is about the
    //  stall window alone, so its floor is one that traffic meets.
    stage
        .extra_environment
        .push((String::from(PUSH_MINIMUM_RATE_VARIABLE), String::from("8")));
    let (attempt, elapsed): (PushAttempt, Duration) = run(
        &stage,
        Patience::Progress {
            stall: PROGRESS_STALL,
            connected: Duration::ZERO,
        },
    );
    assert!(
        elapsed > PROGRESS_STALL + POST_PHASE_HOLD,
        "both phases run, and the second is longer than the window alone: {elapsed:?}"
    );
    assert_eq!(
        attempt.exit_code, 0,
        "a push that moves data finishes: {}",
        attempt.output
    );
    remove(stage.root.as_path());
}

/// A push that moves nothing is stopped after the stall window,
/// and the stop says which limit it hit,
/// what moved and how long.
#[test]
fn a_push_that_moves_nothing_is_stopped_after_the_stall_window() {
    let stage: Stage = stage("patience-stall", Hook::Silent);
    let (attempt, elapsed): (PushAttempt, Duration) = run(
        &stage,
        Patience::Progress {
            stall: STALL,
            connected: Duration::ZERO,
        },
    );
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE, "{}", attempt.output);
    assert!(elapsed >= STALL, "not before the stall window: {elapsed:?}");
    assert!(
        elapsed < STALL + GRACE + STOP_SLACK,
        "not long after it: {elapsed:?}"
    );
    assert!(
        attempt.output.contains("made no progress for 2 seconds"),
        "{}",
        attempt.output
    );
    assert!(attempt.output.contains("limit=stall"), "{}", attempt.output);
    assert!(
        attempt.output.contains("bytes_moved="),
        "{}",
        attempt.output
    );
    assert!(
        attempt.output.contains("elapsed_seconds="),
        "{}",
        attempt.output
    );
    remove(stage.root.as_path());
}

/// A push's patience carries the stall window and the connected window,
/// and no total time:
/// the program's two figures,
/// one of them read from the variable a person sets.
#[test]
fn the_patience_of_a_push_comes_from_the_stall_variable() {
    assert_eq!(
        push_patience(&[]),
        Patience::Progress {
            stall: DEFAULT_PUSH_DEADLINE,
            connected: connected_window(&[]),
        }
    );
    let seven: Vec<(OsString, OsString)> =
        vec![(OsString::from(PUSH_DEADLINE_VARIABLE), OsString::from("7"))];
    assert_eq!(
        push_patience(&seven),
        Patience::Progress {
            stall: Duration::from_secs(7),
            connected: connected_window(&[]),
        }
    );
}

/// A push that waits for its disk for longer than the stall window (an fsync of an object or a ref on a slow volume) moves no
/// byte and uses no processor time,
/// but is not stalled:
/// it finishes.
/// The wait is a thread held in uninterruptible sleep by
/// the probe,
/// so its length is exact and nothing depends on the speed of the disk under the test.
#[test]
fn a_push_in_disk_wait_longer_than_the_stall_window_is_not_stopped() {
    let hold: Duration = Duration::from_millis(5000);
    let started: Instant = Instant::now();
    let attempt: PushAttempt = run_bounded_push(
        disk_wait_command(hold, "exit", None),
        Patience::Progress {
            stall: STALL,
            connected: Duration::ZERO,
        },
        GRACE,
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert!(
        started.elapsed() >= hold,
        "the push waited for its disk the whole hold: {:?}",
        started.elapsed()
    );
    assert_eq!(attempt.exit_code, 0, "{}", attempt.output);
}

/// The name this binary's probe test answers to:
/// the program's own test binary starts it with `--exact`,
/// and the library's probe cannot be started from here, so this sidecar carries the probe.
const PROGRAM_PROBE_NAME: &str = concat!(module_path!(), "::disk_wait_probe");

/// How long the probe's child sleeps before it creates its announcement,
/// so the announcement is made from inside the hold.
const ANNOUNCE_AFTER: Duration = Duration::from_millis(50);

const PROBE_HOLD_VARIABLE: &str = "CLI_GIT_DISK_WAIT_PROBE_HOLD_MILLISECONDS";

/// The variable that says what the probe does when its hold is over:
/// `exit`,
/// or `idle` to sleep as a process waiting on a server.
const PROBE_THEN_VARIABLE: &str = "CLI_GIT_DISK_WAIT_PROBE_THEN";

/// The variable that names a file the probe creates from inside its hold;
/// without it the probe announces nothing.
const PROBE_ANNOUNCE_VARIABLE: &str = "CLI_GIT_DISK_WAIT_PROBE_ANNOUNCE_PATH";

/// What:
///  The window this control's own clock gives a run whose connection to a remote is open.
/// Why:
///   The window is the program's figure,
///  so a control states one of its own rather than naming the program's constant:
///   a control that passed the program's value could not tell a clock that reads the caller's field
///   from one that holds the program's number itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CONNECTED_WINDOW = 90_000;
/// ```
const A_CONNECTED_WINDOW: Duration = Duration::from_secs(90);

/// How long the probe of the disk wait is suspended before it says so,
/// so that the announcement comes from inside the hold and never from a process still on its way into it.

/// What the vfork child of a disk wait is told:
/// how long to sleep,
/// when to announce,
/// and what to create as the announcement.
///  It lives in the memory the child shares with the thread that started it,
/// and that thread's frame outlives the child,
/// so the child reads it and writes nothing.
#[repr(C)]
struct DiskWaitHold {
    /// How long the child sleeps before it ends,
    /// in milliseconds.
    milliseconds: usize,
    /// How long the child sleeps before it announces,
    /// in milliseconds,
    /// so the announcement is made from inside the hold.
    announce_after_milliseconds: usize,
    /// A NUL-terminated path the child creates once the thread that holds is suspended,
    /// or null for no announcement.
    announce: *const libc::c_char,
}

/// Sleep for `milliseconds` in a way that only the async-signal-safe calls of a vfork child may use:
/// the child shares the memory of a suspended thread,
/// so it may not allocate,
/// take a lock or return.
extern "C" fn sleep_for_the_hold(milliseconds: usize) {
    let pause: libc::timespec = libc::timespec {
        tv_sec: libc::time_t::try_from(milliseconds / 1000).unwrap_or(0),
        tv_nsec: libc::c_long::try_from((milliseconds % 1000) * 1_000_000).unwrap_or(0),
    };
    // SAFETY: `nanosleep` touches only the `timespec` it is given and the thread that calls it.
    unsafe {
        libc::nanosleep(&pause, std::ptr::null_mut());
    }
}

/// What the probe's child does for its hold:
/// sleep in each of two phases,
/// create the announcement between them,
/// and end.
/// The probe's thread is blocked in `clone` with
///  `CLONE_VFORK`,
/// which the kernel waits out in uninterruptible sleep (state `D`) without any disk,
/// byte or processor time.
///  The announcement is created in the second phase,
/// so it says that the calling thread is suspended in that wait and not that it is on its way into it.
extern "C" fn hold_in_vfork_child(note: *mut libc::c_void) -> libc::c_int {
    // SAFETY: `note` points at the `DiskWaitHold` of the frame that called `clone`, which outlives this child (that frame
    //  returns only after this child ended); the child calls only `nanosleep`, `open`, `close` and `_exit`, all
    //  async-signal-safe and none of them allocating. The child shares the parent's memory until it ends, so it touches
    //  nothing of the parent but the read-only note and the stack this child owns.
    unsafe {
        let hold: &DiskWaitHold = &*note.cast::<DiskWaitHold>();
        sleep_for_the_hold(hold.announce_after_milliseconds);
        if !hold.announce.is_null() {
            let made: libc::c_int = libc::open(
                hold.announce,
                libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC,
                0o644 as libc::mode_t,
            );
            if made >= 0 {
                let _closed: libc::c_int = libc::close(made);
            }
        }
        sleep_for_the_hold(hold.milliseconds);
        libc::_exit(0);
    }
}

/// Hold the calling thread in uninterruptible sleep for `milliseconds`:
/// no I/O,
/// no processor time,
/// no byte moved,
/// which is
///  what a wait for a slow disk looks like to `/proc` and what no file system,
/// device or FUSE mount is needed to make.
///  `announce` is created from inside the hold,
/// so whoever waits for that file knows the thread is suspended.
fn hold_in_disk_wait(
    milliseconds: usize,
    announce: Option<&std::path::Path>,
) {
    let path: Option<std::ffi::CString> = announce.map(|named: &std::path::Path| {
        return std::ffi::CString::new(named.as_os_str().as_encoded_bytes())
            .expect("a path without a nul byte");
    });
    let note: DiskWaitHold = DiskWaitHold {
        milliseconds,
        announce_after_milliseconds: usize::try_from(ANNOUNCE_AFTER.as_millis()).unwrap_or(0),
        announce: path
            .as_ref()
            .map_or(std::ptr::null(), |held: &std::ffi::CString| {
                return held.as_ptr();
            }),
    };
    let mut stack: Vec<u8> = vec![0; 64 * 1024];
    // SAFETY: the child gets its own stack (`stack` outlives the call, which returns only after the child ended) and runs
    //  `hold_in_vfork_child`, which only sleeps, creates one file and exits; the parent waits for it with `waitpid` so no
    //  zombie is left, and the note it reads lives in this frame, which is unmoved while the child runs.
    unsafe {
        let top: *mut libc::c_void = stack.as_mut_ptr().add(stack.len()).cast();
        let held: *mut libc::c_void = std::ptr::from_ref(&note).cast_mut().cast();
        let child: libc::pid_t = libc::clone(
            hold_in_vfork_child,
            top,
            libc::CLONE_VM | libc::CLONE_VFORK | libc::SIGCHLD,
            held,
        );
        assert!(
            child > 0,
            "clone failed: {}",
            std::io::Error::last_os_error()
        );
        libc::waitpid(child, std::ptr::null_mut(), 0);
    }
}

/// The process these controls start when they need a tree in disk wait:
/// this test binary's own probe,
/// it does nothing unless the
///  variable names a hold,
/// and then holds a thread in uninterruptible sleep for that long and either ends or sleeps on.
///  It creates the file `PROBE_ANNOUNCE_VARIABLE` names from inside the hold,
/// so a control that reads it knows the tree is
/// suspended rather than still starting up.
#[test]
fn disk_wait_probe() {
    let Some(hold) = std::env::var(PROBE_HOLD_VARIABLE).ok().and_then(|text| {
        return text.parse::<usize>().ok();
    }) else {
        return;
    };
    let announce: Option<std::path::PathBuf> =
        std::env::var_os(PROBE_ANNOUNCE_VARIABLE).map(std::path::PathBuf::from);
    hold_in_disk_wait(hold, announce.as_deref());
    if std::env::var(PROBE_THEN_VARIABLE).as_deref() == Ok("idle") {
        std::thread::sleep(Duration::from_secs(600));
    }
}

/// The command that runs the probe:
/// this test binary,
/// the probe only,
/// holding for `hold`,
/// then `then`,
/// and creating `announce` from inside the hold when it names a path.
fn disk_wait_command(
    hold: Duration,
    then: &str,
    announce: Option<&std::path::Path>,
) -> Command {
    let hold_text: String = hold.as_millis().to_string();
    let mut environment: Vec<(&str, &std::ffi::OsStr)> = vec![
        (
            PROBE_HOLD_VARIABLE,
            std::ffi::OsStr::new(hold_text.as_str()),
        ),
        (PROBE_THEN_VARIABLE, std::ffi::OsStr::new(then)),
    ];
    if let Some(path) = announce {
        environment.push((PROBE_ANNOUNCE_VARIABLE, path.as_os_str()));
    }
    // The words are the one place's; one control writes them into a shell line and one release-code run starts them
    //  with bounds of its own, so the probe's streams stay the ones that run had before.
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::command_of(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: PROGRAM_PROBE_NAME,
            environment: environment.as_slice(),
            standard_output: Stdio::inherit(),
            standard_error: Stdio::inherit(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
}
