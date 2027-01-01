//! What:
//!  The lock files a killed wrapper command leaves behind,
//!  and what the next command does with each:
//!  cleared when the wrapper's own record proves the holder gone,
//!  kept when it does not,
//!  and never waited out to a ceiling that must not be reached.
//! Why:
//!  On this machine a process can be killed at any instruction.
//!  An audit of 0.6.1-alpha.14 ended a merge's process group while its checkout waited on a stalled download,
//!  and `index.lock` stood with a record naming a process that no longer existed:
//!  the next commit waited sixty seconds and was withdrawn.
//!  A lock whose holder is proven gone protects nothing,
//!  so the next command clears it and goes on;
//!  a lock whose holder is not proven gone keeps the bounded wait it always had,
//!  and the words say what is known.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plantDeadHolderLock(repo, 'index.lock'); expect(runWrapped(repo, ['add', 'a.txt']).code).toBe(0);
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    started,
};
use super::support::{
    hermetic,
    wrapper_first_path,
};
use crate::support_fixture_directories::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
    run_wrapped,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::{
    own_group,
    spawn_owned,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    folder_of,
    identity_of_process,
    record_text,
};
/// The crate's command wait that keeps a ceiling.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// The crate's one way to wait for a child within a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// The grace the crate gives a child it has just killed to be reaped,
/// which is the bound every reap of this file carries.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use std::os::unix::process::CommandExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a command that must go on is given,
/// so a regression to the sixty second wait fails the control instead of passing slowly.
const GOES_ON_WITHIN: Duration = Duration::from_secs(20);

/// How long a control waits for a fixture's Git to reach the point where it holds a lock.
const HOLD_PATIENCE: Duration = Duration::from_secs(60);

/// How long one command this file runs may take before the control ends it.
/// Why this value:
///  `PLUMBING_STEP_CEILING` is the crate's own ceiling for one quick Git command
///  (`git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits`),
///  measured at twelve times the slowest read step of the service's 1,651 landings (9,663 ms),
///  and every command this bound holds is one such step:
/// `status`,
/// `add`,
/// `mkfifo`.
///  It is far below the ten-minute backstop the command's own `timeout` line states,
/// so this wait answers first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMAND_CEILING: Duration = PLUMBING_STEP_CEILING;
/// ```
const A_COMMAND_CEILING: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;

/// What:
///  The bound the live commit of these controls runs under,
///  read as a span from the text its own line states.
/// Why:
///  `COMMIT_BOUND_SECONDS` is this target's own bound for one commit under host load (`binary_commit_tests.rs`),
///  and the live commit is a real Git commit waiting on an editor this control lets go,
///  so the control's wait for its ending names that same bound rather than a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommitCeiling(): Duration { return seconds(Number(COMMIT_BOUND_SECONDS)); }   // throws when it is no number
/// ```
fn a_commit_ceiling() -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(COMMIT_BOUND_SECONDS);
    // ```
    let seconds: u64 = super::commit::COMMIT_BOUND_SECONDS
        .parse()
        .expect("the commit bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the waits below take a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// The smallest birth tick a control arms the command it judges with:
/// one second,
/// which is a file system's own tick.
/// Two files one Git writes at once can still fall on both sides of a full second,
/// so a control takes the tick [`the_tick_both_files_were_born_in`] gives.
const ONE_SECOND_TICK: Duration = Duration::from_secs(1);

/// How long a control waits before writing a lock's PID file again,
/// in milliseconds:
/// fifty,
/// the pause this file's another-program control measured to separate two birth stamps of this volume in twenty pairs.
/// The volume's clock stamps two files written back to back with one nanosecond,
/// so a control that needs one stamp after the other has to write the second file after a pause.
const APART_ENOUGH_FOR_TWO_STAMPS: Duration = Duration::from_millis(50);

/// The lock files a killed command can leave,
/// each with the PID file Git writes beside it under `core.lockfilePid`.
const EVERY_LOCK: &[&str] = &[
    "index.lock",
    "HEAD.lock",
    "shallow.lock",
    "packed-refs.lock",
    "refs/heads/topic.lock",
    "reftable/tables.list.lock",
];

/// What:
///  Start `program` with empty standard input and output,
///  so a helper that writes nothing never holds the test's own pipes.
/// Why:
///  A helper outliving the control is ended by `Helper`'s drop,
///  and a helper that writes into a pipe nobody reads would wait instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, { stdio: 'ignore' })
/// ```
fn quiet(program: &str) -> Command {
    let mut command: Command = Command::new(program);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return command;
}

/// What:
///  The identity of a process that ran and is now gone,
///  read while it still ran.
/// Why:
///  A record naming such an identity is exactly what a killed command leaves:
///  the birth is one this boot had,
/// and no process has it now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = deadHolderIdentity(); // 'linux:1234#<boot>#<scope>#<machine>'
/// ```
pub(super) fn a_dead_holder() -> (i64, String) {
    // A program that waits for its own end, so its identity is readable until this control ends it: a helper that is
    //  already gone (`git --version`) made two of the unit controls fail for the machine's speed in a review of
    //  `d189162e3e`, and nothing here should depend on that.
    let mut child: Child = spawn_owned(quiet("sleep").arg("600")).expect("a helper starts");
    let pid: i64 = i64::from(child.id());
    let identity: String =
        identity_of_process(pid).expect("the helper's identity is readable while it waits");
    let _killed = child.kill();
    // What: `wait_within` reaps the helper it just killed, under the crate's own stop grace.
    // Why:  `Child::wait` waits with no end, and a helper that would not die must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(child, STOP_GRACE);
    // ```
    wait_within(child, STOP_GRACE)
        .expect("the helper ends within the grace a killed child is given");
    return (pid, identity);
}

/// What:
///  The PID file beside a lock,
/// as Git writes it.
/// Why:
///  The proof begins with the number Git recorded in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pidFileOf('/repo/.git/index.lock') // '/repo/.git/index~pid.lock'
/// ```
fn pid_file_of(lock: &Path) -> PathBuf {
    let name: String = lock
        .file_name()
        .expect("a lock has a name")
        .to_string_lossy()
        .into_owned();
    return lock.with_file_name(format!(
        "{}~pid.lock",
        name.strip_suffix(".lock").expect("a lock ends in .lock")
    ));
}

/// What:
///  Write the record a killed command would have left:
///  `holders` in one file of the repository's record folder.
/// Why:
///  A control plants the state a kill leaves,
///  so it can name a holder that is gone,
/// alive,
/// or a number now used by another process,
///  which no real kill can be made to produce on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeRecord(repo, [['child', pid, identity]]);
/// ```
fn plant_record(
    repo: &Path,
    holders: &[(&str, i64, String)],
    name: &str,
) {
    let folder: PathBuf = folder_of(repo.join(".git").as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    std::fs::write(folder.join(name), record_text(holders)).expect("the record");
}

/// What:
/// What:
///  Write the PID file beside `lock`,
/// again if need be,
///  until its birth is strictly after the lock's.
/// Why:
///  A control that means to see a removal must give the gate a proven order;
///  this volume gives two files written microseconds apart one birth tick most of the time,
///  so the file is made again after a pause until the two stamps differ,
///  and a file system that records no birth time fails the control naming what it said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAfterTheLock(lock, 'pid 42\n')
/// ```
fn write_after_the_lock(
    lock: &Path,
    content: &str,
) {
    let pid_file: PathBuf = pid_file_of(lock);
    let began: Instant = Instant::now();
    loop {
        let _ = std::fs::remove_file(pid_file.as_path());
        std::thread::sleep(Duration::from_millis(2));
        std::fs::write(pid_file.as_path(), content.as_bytes()).expect("the PID file");
        let lock_born = std::fs::symlink_metadata(lock).ok().and_then(|metadata| {
            return metadata.created().ok();
        });
        let pid_born = std::fs::symlink_metadata(pid_file.as_path())
            .ok()
            .and_then(|metadata| {
                return metadata.created().ok();
            });
        if let (Some(lock_at), Some(pid_at)) = (lock_born, pid_born)
            && pid_at > lock_at
        {
            return;
        }
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "this file system cannot show that {} was born after {}: the lock is {:?} and the PID file {:?}",
            pid_file.display(),
            lock.display(),
            lock_born,
            pid_born
        );
    }
}

///  Plant one lock file,
/// the PID file Git writes beside it,
///  and the record a killed command leaves.
/// Why:
///  One helper plants every lock this control judges,
///  so each lock is judged by the same state and the same proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantLock(repo, 'index.lock', { pid, identity });
/// ```
pub(super) fn plant_lock(
    repo: &Path,
    name: &str,
    pid: i64,
    identity: Option<&String>,
    record_name: &str,
) {
    let lock: PathBuf = repo.join(".git").join(name);
    std::fs::create_dir_all(lock.parent().expect("the lock's folder")).expect("the lock's folder");
    // A Git writes the new index, the reference list or HEAD into the lock before it renames it, so a lock left by a kill
    //  holds bytes rather than nothing.
    std::fs::write(
        lock.as_path(),
        b"a half-written copy the dead holder never renamed\n",
    )
    .expect("the lock");
    // The gate names a holder only when the PID file is born strictly after the lock, which this volume gives two files
    //  written at once only sometimes: the helper makes the file again until the order is proven, and a file system that
    //  records no birth time fails the control naming what it said.
    write_after_the_lock(lock.as_path(), format!("pid {pid}\n").as_str());
    if let Some(recorded) = identity {
        plant_record(repo, &[("child", pid, recorded.clone())], record_name);
    }
}

/// What:
///  What a control asks of a lock after a command ran.
/// Why:
///  One shape says the same thing about every lock of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type After = { lockStands: boolean; said: string; code: number | null };
/// ```
struct After {
    /// Whether the lock file still stands.
    lock_stands: bool,
    /// What the command wrote to standard error.
    said: String,
    /// Its exit status.
    code: Option<i32>,
}

/// What:
///  Run a wrapped command and report what became of `name`'s lock.
/// Why:
///  Every control of this file asks the same question,
///  and the elapsed time is the claim that matters:
/// a command that goes on spends a moment,
///  and one that waits spends the sixty seconds nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = afterRunning(fixture, repo, ['add', 'a.txt'], 'index.lock');
/// ```
fn after_running(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    name: &str,
) -> (After, Duration) {
    return after_running_with(fixture, repo, arguments, name, &[]);
}

/// What:
///  `after_running` with variables for the wrapper's own process,
///  which a control uses to report birth times as another file system would.
/// Why:
///  The gate's answer depends on the two birth times,
///  and this volume gives them one tick or two;
///  a variable that fixes them makes the control state a fact instead of the machine's speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterRunningWith(fixture, repo, ['status'], 'index.lock', [['CLI_GIT_TEST_ONLY_BIRTH_TIME', 'none']]);
/// ```
fn after_running_with(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    name: &str,
    environment: &[(&str, &str)],
) -> (After, Duration) {
    let began: Instant = Instant::now();
    let mut command: Command = super::support::wrapped(fixture);
    for (variable, value) in environment {
        command.env(variable, value);
    }
    command.current_dir(repo).args(arguments);
    let observed: Observed = crate::support_observation::observe(&mut command, b"");
    let elapsed: Duration = began.elapsed();
    return (
        After {
            lock_stands: repo.join(".git").join(name).exists(),
            said: stderr_of(&observed),
            code: observed.code,
        },
        elapsed,
    );
}

/// What:
///  Whether a lock and the PID file beside it carry one stamp at the tick a control armed,
///  which is the state a kill leaves and the state the two times prove no order in.
/// Why:
///  The control states the state it tests rather than hoping the volume gives it:
///  it floors both birth times to the command's own tick exactly as the wrapper's arm does,
///  and fails naming both when the two fall in different ticks,
///  so a red run says which state it met instead of looking like a defect of the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sameBirthTick(lock, pidFile, 1000) // btime/1000ms of both equal
/// ```
fn the_two_files_share_one_birth_tick(
    lock: &Path,
    pid_file: &Path,
    tick: Duration,
) -> (
    bool,
    Option<std::time::SystemTime>,
    Option<std::time::SystemTime>,
) {
    let born = |path: &Path| {
        return std::fs::symlink_metadata(path).ok().and_then(|metadata| {
            return metadata.created().ok();
        });
    };
    let lock_born: Option<std::time::SystemTime> = born(lock);
    let pid_born: Option<std::time::SystemTime> = born(pid_file);
    let bucket = |time: Option<std::time::SystemTime>| {
        return time.map(|at| {
            return at
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
                / tick.as_nanos().max(1);
        });
    };
    return (bucket(lock_born) == bucket(pid_born), lock_born, pid_born);
}

/// What:
///  The smallest tick,
///  from one second on and doubled each time,
///  in which a lock and the PID file beside it were born together.
/// Why:
///  A fixed tick has edges:
///  one Git wrote the two files four milliseconds apart around a full second,
///  and the control that states one stamp for both was red with nothing wrong.
///  A longer tick has no edge between them;
///  the loop ends,
///  because a tick longer than the time since 1970 holds every file.
///  Nothing when one of the two files has no birth time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let tick = 1000; while (!sameBirthTick(lock, pidFile, tick)) tick *= 2; return tick;
/// ```
fn the_tick_both_files_were_born_in(
    lock: &Path,
    pid_file: &Path,
) -> Option<Duration> {
    let mut tick: Duration = ONE_SECOND_TICK;
    loop {
        let (shared, lock_born, pid_born) =
            the_two_files_share_one_birth_tick(lock, pid_file, tick);
        if lock_born.is_none() || pid_born.is_none() {
            return None;
        }
        if shared {
            return Some(tick);
        }
        tick = tick.checked_mul(2)?;
    }
}

/// What:
///  The tick a control found is one in which two files on both sides of a full second fall together.
/// Why:
///  The controls that state one stamp for a lock and its PID file rest on it,
///  and the edge they once met comes about once in two hundred and fifty runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sameBirthTick(before, after, tickBothWereBornIn(before, after))).toBe(true);
/// ```
#[test]
fn two_files_on_both_sides_of_a_full_second_share_the_tick_a_control_takes() {
    let fixture: Fixture = fixture("births-around-a-full-second");
    let before: PathBuf = fixture.root.join("before");
    let after: PathBuf = fixture.root.join("after");
    std::fs::write(before.as_path(), b"").expect("the first file");
    let now: Duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock after 1970");
    std::thread::sleep(
        ONE_SECOND_TICK.saturating_sub(Duration::from_nanos(u64::from(now.subsec_nanos()))),
    );
    std::thread::sleep(APART_ENOUGH_FOR_TWO_STAMPS);
    std::fs::write(after.as_path(), b"").expect("the second file");
    let (in_one_second, _before_born, _after_born) =
        the_two_files_share_one_birth_tick(before.as_path(), after.as_path(), ONE_SECOND_TICK);
    assert!(
        !in_one_second,
        "the two files lie on both sides of a full second"
    );
    let tick: Duration = the_tick_both_files_were_born_in(before.as_path(), after.as_path())
        .expect("both files have a birth time");
    let (together, before_born, after_born) =
        the_two_files_share_one_birth_tick(before.as_path(), after.as_path(), tick);
    assert!(
        together,
        "one tick of {tick:?} holds {before_born:?} and {after_born:?}"
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A fixture repository with one commit,
///  a staged change the next commit can land,
///  and a file an `add` can stage.
/// Why:
///  Every control needs a repository whose next commit is a real one,
///  and hooks off means the fixture's Git takes no hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = stagedFixture('index-lock');
/// ```
fn staged_fixture(name: &str) -> (Fixture, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("staged.txt"), "the person's change\n").expect("the person's change");
    git(&fixture, repo.as_path(), &["add", "staged.txt"]);
    std::fs::write(repo.join("later.txt"), "a later change\n").expect("a later change");
    return (fixture, repo);
}

/// What:
///  Commit the staged change through the wrapper and require that it landed.
/// Why:
///  The commit is the command the audit's report says waited and was withdrawn,
///  so it is the command every control's ending is judged by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = runWrapped(repo, ['commit', '--message', 'next', '--', 'staged.txt']); expect(commit.code).toBe(0);
/// ```
fn commit_lands(
    fixture: &Fixture,
    repo: &Path,
    label: &str,
) -> Duration {
    let began: Instant = Instant::now();
    // The commit's work happens in the commit service, outside the command's own tree, so it runs under the commit bound the
    //  sibling commit controls use rather than the shared bound of a forwarded command.
    let observed: Observed = super::commit::run_commit(
        fixture,
        repo,
        &["commit", "--message", "next", "--", "staged.txt"],
    );
    let elapsed: Duration = began.elapsed();
    assert_eq!(
        observed.code,
        Some(0),
        "{label}: the commit must land now, not be withdrawn; standard output {:?}, standard error {:?}",
        String::from_utf8_lossy(observed.stdout.as_slice()),
        stderr_of(&observed)
    );
    assert!(
        elapsed < GOES_ON_WITHIN,
        "{label}: the commit took {elapsed:?}, which is the wait this change removes"
    );
    assert!(
        !repo.join(".git/index.lock").exists(),
        "{label}: the lock must be gone after the commit"
    );
    return elapsed;
}

/// What:
///  An index lock left by a merge whose checkout stalled,
///  with the wrapper and its whole process group killed at `SIGKILL`.
/// Why:
///  This is the state the audit of alpha.14 recorded (finding D8),
///  produced by a real kill rather than planted,
///  so the proof is exercised on the shape a kill really leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killGroup(aMergeWithAStalledCheckout(repo)); // leaves index.lock + index~pid.lock + the wrapper's record
/// ```
fn a_merge_killed_while_its_checkout_stalled(
    fixture: &Fixture,
    repo: &Path,
) -> PathBuf {
    let ready: PathBuf = fixture.root.join("filter-started");
    std::fs::write(repo.join(".gitattributes"), "*.dat filter=slow\n").expect("the attributes");
    std::fs::write(repo.join("big.dat"), "from main\n").expect("the file");
    git(fixture, repo, &["add", ".gitattributes", "big.dat"]);
    git(
        fixture,
        repo,
        &[
            "-c",
            "filter.slow.smudge=cat",
            "-c",
            "filter.slow.clean=cat",
            "commit",
            "--quiet",
            "--message=main",
        ],
    );
    git(fixture, repo, &["checkout", "--quiet", "-b", "other"]);
    std::fs::write(repo.join("big.dat"), "from other\n").expect("the other branch's file");
    git(fixture, repo, &["add", "big.dat"]);
    git(
        fixture,
        repo,
        &[
            "-c",
            "filter.slow.smudge=cat",
            "-c",
            "filter.slow.clean=cat",
            "commit",
            "--quiet",
            "--message=other",
        ],
    );
    git(fixture, repo, &["checkout", "--quiet", "main"]);
    // The filter stalls inside the checkout, which is inside the index lock.
    git(
        fixture,
        repo,
        &[
            "config",
            "filter.slow.smudge",
            format!("sh -c 'touch {}; sleep 600; cat'", ready.display()).as_str(),
        ],
    );
    git(fixture, repo, &["config", "filter.slow.clean", "cat"]);
    let mut command: Command = Command::new(fixture.root.join("bin/git"));
    hermetic(
        &mut command,
        fixture,
        wrapper_first_path(fixture).as_os_str(),
    );
    if let Some(runtime) = crate::support_fixture_service_start::service_runtime(fixture) {
        command.env("XDG_RUNTIME_DIR", runtime);
    }
    command
        .current_dir(repo)
        .args(["merge", "--no-edit", "other"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // The merge leads its own process group, so the kill reaches the wrapper, its Git and the stalled filter together.
    command.process_group(0);
    let child: Child = command.spawn().expect("the merge starts");
    own_group(&child);
    let began: Instant = Instant::now();
    while !ready.exists() {
        assert!(
            began.elapsed() < HOLD_PATIENCE,
            "the merge never reached its stalled checkout"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // SAFETY: `killpg` takes a group number and a signal and touches no memory; the group is the one this control started.
    unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
    // What: the merge is reaped under the crate's stop grace rather than waited for with no end.
    // Why:  the group was just killed, so what is left is the kernel finishing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(child, STOP_GRACE);
    // ```
    let _waited: std::io::Result<ExitStatus> = wait_within(child, STOP_GRACE);
    // The wrapper led the group, so the kill reached the wrapper, its Git and the stalled filter together.
    let lock: PathBuf = repo.join(".git/index.lock");
    assert!(
        lock.exists(),
        "the kill must leave the index lock the merge's Git held"
    );
    git(fixture, repo, &["config", "filter.slow.smudge", "cat"]);
    return lock;
}

/// What:
///  The lock a killed merge left is cleared,
///  and the next command goes on,
///  when the lock and its PID file carry one birth stamp and the wrapper's own record names the number.
/// Why:
///  This is the state a kill leaves on this volume.
///  Measured 2026-11-30 on this host's `zfs` home:
///  eight files made one after another carry one birth stamp,
///  and a Git killed while it holds a lock leaves its lock and its PID file equal.
///  Before this change the pass read that state as "nothing proves the order",
///  kept the lock,
///  and the next `commit` was withdrawn over it;
///  the audit's eight kills on each branch cleared 0 of 8 for exactly that reason (issue 6414).
///  The wrapper's own record is what decides it:
///  a record of this repository names the number the PID file holds,
///  with a birth identity this boot no longer has,
///  and no live process has that number,
///  so the writer of the PID file is a Git that ended.
///  The control states the equal stamp rather than waiting for the volume to give it,
///  through `CLI_GIT_TEST_ONLY_BIRTH_TIME`,
///  which only a build made for a control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lock = aMergeKilledWhileItsCheckoutStalled();
/// const after = runWrapped(['status'], { CLI_GIT_TEST_ONLY_BIRTH_TIME: String(tickBothWereBornIn(lock, pidFile)) });
/// expect(after.said).toContain('cleared'); expect(after.lockStands).toBe(false);
/// ```
#[test]
fn an_index_lock_a_killed_merge_left_is_cleared_when_its_births_are_one_stamp() {
    let fixture: Fixture = fixture("killed-merge-lock-one-stamp");
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        &fixture,
        std::ffi::OsStr::new("repo"),
    );
    let lock: PathBuf = a_merge_killed_while_its_checkout_stalled(&fixture, repo.as_path());
    let pid_file: PathBuf = pid_file_of(lock.as_path());
    assert!(
        pid_file.exists(),
        "the kill leaves the PID file the lock's holder was named in"
    );
    // A file system of one-second ticks, which this control states rather than waits for: the two files one Git writes at
    //  once then carry one birth stamp, and the order of their births is not proven.
    let tick: Duration = the_tick_both_files_were_born_in(lock.as_path(), pid_file.as_path())
        .expect("this control states the state a kill leaves: both files have a birth time");
    let tick_in_milliseconds: String = tick.as_millis().to_string();
    let (after, elapsed) = after_running_with(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
        &[(
            git_policy_cli::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::BIRTH_TIME_VARIABLE,
            tick_in_milliseconds.as_str(),
        )],
    );
    assert!(
        !after.lock_stands,
        "one birth stamp and a record naming the holder's number prove it gone: {}",
        after.said
    );
    assert!(
        !pid_file.exists(),
        "the PID file of a cleared lock goes with it"
    );
    assert!(
        after.said.contains("cleared"),
        "one line says what was cleared: {}",
        after.said
    );
    assert!(
        after.said.contains("carries the lock's own birth stamp"),
        "the line says the two times prove no order and that the record decided: {}",
        after.said
    );
    assert_eq!(after.code, Some(0), "the command goes on: {}", after.said);
    assert!(
        elapsed < GOES_ON_WITHIN,
        "the command that meets it goes on at once: {elapsed:?}"
    );
    std::fs::write(repo.join("staged.txt"), "the person's change\n").expect("the person's change");
    git(&fixture, repo.as_path(), &["add", "staged.txt"]);
    commit_lands(&fixture, repo.as_path(), "after a killed merge");
    super::commit::remove_settled(&fixture);
}

/// What:
///  The lock a killed merge left is cleared,
/// and the next commit lands,
///  when the order the gate asks for is proven.
/// Why:
///  This is what the change exists for,
/// on the state a real group kill leaves:
///  the PID file names the Git the wrapper's own record names,
///  and with the two births told apart the next command clears the lock and the person's commit lands.
///  The control makes the order provable the way a file system of a finer clock would,
///  because this volume gives the two files one tick most of the time
///  (the control beside this one pins that half).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lock = aMergeKilledWhileItsCheckoutStalled(); rewritePidFileLater(lock); expect(runWrapped(['status']).cleared).toBe(true);
/// expect(commit(['-m', 'next']).code).toBe(0);
/// ```
#[test]
fn an_index_lock_a_killed_merge_left_is_cleared_and_the_next_commit_lands() {
    let fixture: Fixture = fixture("killed-merge-lock-proven");
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        &fixture,
        std::ffi::OsStr::new("repo"),
    );
    let lock: PathBuf = a_merge_killed_while_its_checkout_stalled(&fixture, repo.as_path());
    let pid_file: PathBuf = pid_file_of(lock.as_path());
    let named: String =
        std::fs::read_to_string(pid_file.as_path()).expect("the PID file the kill left");
    // The same number the kill left, written once more so that its birth is strictly after the lock's.
    write_after_the_lock(lock.as_path(), named.as_str());
    let (after, elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
    );
    assert!(
        !after.lock_stands,
        "a proven order and a dead recorded writer clear the lock: {}",
        after.said
    );
    assert!(
        !pid_file.exists(),
        "the PID file of a cleared lock goes with it"
    );
    assert!(
        after.said.contains("cleared"),
        "one line must say what was cleared: {}",
        after.said
    );
    assert!(
        elapsed < GOES_ON_WITHIN,
        "the next command took {elapsed:?}"
    );
    assert_eq!(
        after.code,
        Some(0),
        "the command must go on: {}",
        after.said
    );
    std::fs::write(repo.join("staged.txt"), "the person's change\n").expect("the person's change");
    git(&fixture, repo.as_path(), &["add", "staged.txt"]);
    commit_lands(&fixture, repo.as_path(), "after a killed merge");
    super::commit::remove_settled(&fixture);
}

/// What:
///  A lock whose file system records no birth time is kept,
///  and the line names the file and the fact that nothing shows the PID file was written for it.
/// Why:
///  This is the other file system the review named:
///  one whose `statx` gives no birth time at all.
///  Nothing can prove the order there,
///  so the pass must keep every lock whose PID file it cannot pin,
///  and tell the person what stands and what clears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = afterRunningWith(fixture, repo, ['status'], 'index.lock', [['CLI_GIT_TEST_ONLY_BIRTH_TIME', 'none']]);
/// expect(after.said).toContain('no birth time');
/// ```
#[test]
fn a_lock_whose_file_system_records_no_birth_time_is_kept_and_named() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("no-birth-time-lock");
    let (pid, identity) = a_dead_holder();
    plant_lock(
        repo.as_path(),
        "index.lock",
        pid,
        Some(&identity),
        "record-no-birth-time",
    );
    let (after, elapsed) = after_running_with(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
        &[("CLI_GIT_TEST_ONLY_BIRTH_TIME", "none")],
    );
    assert_eq!(after.code, Some(0), "the command goes on: {}", after.said);
    assert!(
        after.lock_stands,
        "nothing proves the order, so the lock stays: {}",
        after.said
    );
    assert!(
        after.said.contains("no birth time"),
        "the line says the file system records none: {}",
        after.said
    );
    assert!(
        after.said.contains("removing the file"),
        "the line says what a person can do: {}",
        after.said
    );
    assert!(elapsed < GOES_ON_WITHIN, "the command took {elapsed:?}");
    super::commit::remove_settled(&fixture);
}

/// What:
///  Each lock file a killed command can leave,
///  with the record a kill leaves,
///  is cleared by the next command.
/// Why:
///  The index lock is not the only one:
///  `HEAD`,
/// the shallow file,
/// the packed references,
/// a reference and the reftable backend's list are all filled and renamed the same way,
///  so the same proof and the same removal apply to every one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of EVERY_LOCK) { plantLock(repo, name, dead); expect(clearWithUpdateIndex(name)).toBe('cleared'); }
/// ```
#[test]
fn every_lock_file_a_killed_command_can_leave_is_cleared_on_the_same_proof() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("every-lock-file");
    for (index, name) in EVERY_LOCK.iter().enumerate() {
        let (pid, identity) = a_dead_holder();
        plant_lock(
            repo.as_path(),
            name,
            pid,
            Some(&identity),
            format!("record-{index}").as_str(),
        );
        let (after, elapsed) = after_running(
            &fixture,
            repo.as_path(),
            &["update-index", "--refresh"],
            name,
        );
        assert!(
            !after.lock_stands,
            "{name}: a lock of a proven dead holder must be cleared: {}",
            after.said
        );
        assert!(
            after.said.contains("cleared"),
            "{name}: the removal is told once: {}",
            after.said
        );
        assert!(
            elapsed < GOES_ON_WITHIN,
            "{name}: the command took {elapsed:?}"
        );
        assert_eq!(
            after.code,
            Some(0),
            "{name}: the command must go on: {}",
            after.said
        );
    }
    super::commit::remove_settled(&fixture);
}

/// What:
///  Every command that writes a reference clears a reference lock a dead holder left,
///  and keeps a reference lock a living holder holds,
///  while a lock-shaped file in a hidden drawn copy is never searched.
/// Why:
///  A killed Git leaves `refs/heads/main.lock` or `refs/tags/v1.lock`,
///  and the next commit,
///  branch,
///  tag or update-ref must clear it and go on,
///  while a live holder's lock protects its writer's work and stays.
///  The narrowed walk looks only at the Git directory's top level,
///  its `refs` and its reftable list,
///  so the hidden drawn copies of worktrees and the wrapper's own folders are never searched for a lock that could stop
///  the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [command, lock] of referenceWriters) { plantDead(lock); expect(run(command).code).toBe(0); expect(lock).not.toExist(); expect(hidden).toExist(); plantLive(lock); expect(run(command)). ...; expect(lock).toExist(); }
/// ```
#[test]
fn reference_writing_commands_clear_a_dead_reference_lock_and_keep_a_living_one() {
    // The commands whose answer writes a reference, with the lock each one meets.
    let cases: &[(&[&str], &str)] = &[
        (
            &["commit", "--message", "next", "--", "staged.txt"],
            "refs/heads/main.lock",
        ),
        (
            &["update-ref", "refs/heads/topic", "HEAD"],
            "refs/heads/topic.lock",
        ),
        // The wrapper refuses branch creation in a worktree unless its own hatch is given.
        (
            &["branch", "--no-enforce-worktree-branch", "topic"],
            "refs/heads/topic.lock",
        ),
        (&["tag", "v1"], "refs/tags/v1.lock"),
    ];
    for (index, (arguments, lock_name)) in cases.iter().enumerate() {
        // The dead arm: the dead holder's reference lock is cleared and the command writes its reference.
        let (fixture, repo): (Fixture, PathBuf) =
            staged_fixture(format!("dead-reference-writer-{index}").as_str());
        let (pid, identity): (i64, String) = a_dead_holder();
        plant_lock(
            repo.as_path(),
            lock_name,
            pid,
            Some(&identity),
            format!("dead-reference-writer-{index}").as_str(),
        );
        // A lock-shaped file under a hidden drawn copy, explained by the same dead record.
        let hidden: String =
            format!("monochromatic-git-policy-cli-shadow-drawn/worktree-x/drawn-1/{lock_name}");
        plant_lock(repo.as_path(), hidden.as_str(), pid, None, "unused");
        let observed: Observed = match arguments.first() {
            Some(&"commit") => super::commit::run_commit(&fixture, repo.as_path(), arguments),
            _ => run_wrapped(&fixture, repo.as_path(), arguments),
        };
        let said: String = stderr_of(&observed);
        assert_eq!(
            observed.code,
            Some(0),
            "{lock_name}: a dead holder's reference lock is cleared and `{arguments:?}` goes on: {said}"
        );
        assert!(
            !repo.join(".git").join(lock_name).exists(),
            "{lock_name}: the reference lock of a proven dead holder is cleared: {said}"
        );
        assert!(
            said.contains("cleared"),
            "{lock_name}: the removal is told: {said}"
        );
        assert!(
            repo.join(".git").join(hidden.as_str()).exists(),
            "{lock_name}: the hidden drawn copy is never searched for a lock that stops the command: {said}"
        );
        super::commit::remove_settled(&fixture);
        // The living arm: the living holder's reference lock stays and nothing says it was cleared.
        let (living_fixture, living_repo): (Fixture, PathBuf) =
            staged_fixture(format!("live-reference-writer-{index}").as_str());
        let mut holder: Child = spawn_owned(quiet("sleep").arg("600")).expect("a live holder");
        let living_pid: i64 = i64::from(holder.id());
        let living_identity: String =
            identity_of_process(living_pid).expect("the live holder's identity");
        plant_lock(
            living_repo.as_path(),
            lock_name,
            living_pid,
            Some(&living_identity),
            format!("live-reference-writer-{index}").as_str(),
        );
        let living_observed: Observed = match arguments.first() {
            Some(&"commit") => {
                super::commit::run_commit(&living_fixture, living_repo.as_path(), arguments)
            }
            _ => run_wrapped(&living_fixture, living_repo.as_path(), arguments),
        };
        let living_said: String = stderr_of(&living_observed);
        assert!(
            living_repo.join(".git").join(lock_name).exists(),
            "{lock_name}: a living holder's reference lock stays: {living_said}"
        );
        assert!(
            !living_said.contains("cleared"),
            "{lock_name}: nothing may claim a living holder's lock was cleared: {living_said}"
        );
        let _killed = holder.kill();
        // What: the killed holder is reaped under the crate's stop grace.
        // Why:  a `Child::wait` here waits with no end, and a holder that would not die must fail this control.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = waitWithin(holder, STOP_GRACE);
        // ```
        let _waited: std::io::Result<ExitStatus> = wait_within(holder, STOP_GRACE);
        super::commit::remove_settled(&living_fixture);
    }
}

/// The same dead process can explain the numbers beside a saved file and a Git lock.
/// A command that takes a lock must clear the reference lock and preserve both saved files byte for byte.
#[test]
fn a_dead_holder_only_clears_the_reference_lock_beside_a_saved_pair() {
    use git_policy_cli::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;

    let (fixture, repo) = staged_fixture("saved-files-with-a-lock-and-pid-suffix");
    let (pid, identity) = a_dead_holder();
    let saved = format!("{SAVED_DIRECTORY}/kept/topic.lock");
    let reference = format!("refs/heads/{saved}");
    let record = "one-dead-holder";
    plant_lock(&repo, &saved, pid, None, record);
    plant_lock(&repo, &reference, pid, Some(&identity), record);
    let copy = repo.join(".git").join(&saved);
    let sidecar = pid_file_of(&copy);
    let copy_bytes = std::fs::read(&copy).expect("a saved file");
    let sidecar_bytes = std::fs::read(&sidecar).expect("a saved file named like a PID file");
    let (after, _) = after_running(&fixture, &repo, &["update-index", "--refresh"], &reference);
    assert_eq!(after.code, Some(0), "{}", after.said);
    assert!(
        !after.lock_stands,
        "the reference lock stood: {}",
        after.said
    );
    assert!(!pid_file_of(&repo.join(".git").join(&reference)).exists());
    assert_eq!(
        std::fs::read(&copy).expect("keep the saved copy"),
        copy_bytes
    );
    assert_eq!(
        std::fs::read(&sidecar).expect("keep the saved PID file"),
        sidecar_bytes
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A lock whose record names a process that still runs is kept,
///  and the words name the lock and what a person can do.
/// Why:
///  A live holder's lock protects its writer's work,
///  so nothing is removed,
///  and a command that cannot use the index says what stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = spawnOwned('sleep 600'); plantLock(repo, 'index.lock', live.pid); expect(add.code).not.toBe(0);
/// ```
#[test]
fn a_lock_whose_record_names_a_live_process_is_kept() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("live-holder-lock");
    let mut holder: Child = spawn_owned(quiet("sleep").arg("600")).expect("a live holder");
    let pid: i64 = i64::from(holder.id());
    let identity: String = identity_of_process(pid).expect("the live holder's identity");
    plant_lock(
        repo.as_path(),
        "index.lock",
        pid,
        Some(&identity),
        "record-live",
    );
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["add", "later.txt"],
        "index.lock",
    );
    assert!(
        after.lock_stands,
        "a lock of a live holder must stay: {}",
        after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim a live holder's lock was cleared: {}",
        after.said
    );
    assert!(
        after.said.contains("index.lock"),
        "the refusal must name the lock: {}",
        after.said
    );
    let _killed = holder.kill();
    // What: the killed holder is reaped under the crate's stop grace.
    // Why:  a `Child::wait` here waits with no end, and a holder that would not die must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(holder, STOP_GRACE);
    // ```
    let _waited: std::io::Result<ExitStatus> = wait_within(holder, STOP_GRACE);
    super::commit::remove_settled(&fixture);
}

/// What:
///  A forwarded command's own record is swept once that command has ended,
///  so the folder does not grow with every command run in a repository.
/// Why:
///  The writer put two spaces after `self` and the reader parsed one,
///  so a forwarded command's own record named nobody and the sweep never removed it:
///  every command left a file,
/// and past 512 files a lookup reads only the first 512
///  (a review of `675771e759`,
/// finding 1).
///  Eight forwarded commands must leave at most the records of the commands still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let n = 0; n < 8; n++) expect(runWrapped(['update-index', '--refresh']).code).toBe(0);
/// expect(countRecords(repo)).toBeLessThanOrEqual(1);
/// ```
#[test]
fn a_forwarded_commands_own_record_is_swept_so_the_folder_does_not_grow() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("record-folder-growth");
    let folder: PathBuf =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of(repo.join(".git").as_path());
    for _ in 0..8 {
        let observed: Observed =
            run_wrapped(&fixture, repo.as_path(), &["update-index", "--refresh"]);
        assert_eq!(
            observed.code,
            Some(0),
            "a forwarded command goes on: {}",
            stderr_of(&observed)
        );
    }
    let left: Vec<String> = std::fs::read_dir(folder.as_path())
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    assert!(
        left.len() <= 1,
        "eight forwarded commands leave at most the record of the command that is running, not eight: {left:?}"
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A record a writer has created and not yet written a holder line into survives a lock-taking start's pass.
/// Why:
///  The writer makes a record with one exclusive create and writes its first line afterwards
///  (`lock_holder_records.rs`'s `note`),
///  so a start in another process reads a zero-length file there,
///  and one that wrote its header and no line leaves a file naming nobody as well.
///  A pass that kept such a record in its picture and swept what names nobody would unlink it,
///  and the record of a holder that still runs would be gone:
///  that holder's own lock could then never be cleared by a later pass,
///  and the proof of it waits for a person.
///  So the reading leaves a record that names nobody alone,
///  and the sweep never meets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeRecord(folder + '/not-yet-written', ''); writeRecord(folder + '/header-only', HEADER + '\n'); expect(runWrapped(['add', 'later.txt']).code).toBe(0); expect(existsSync(both)).toBe(true);
/// ```
#[test]
fn a_record_no_writer_has_written_a_holder_into_yet_survives_a_pass() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("record-before-its-first-line");
    let folder: PathBuf = folder_of(repo.join(".git").as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    // The two states a writer leaves before its first holder line: a file it has created and not written, and one whose
    //  header stands alone.
    let empty: PathBuf = folder.join("not-yet-written");
    let header_only: PathBuf = folder.join("header-only");
    std::fs::write(empty.as_path(), b"").expect("a record created and not written");
    std::fs::write(
        header_only.as_path(),
        b"monochromatic-git-policy-cli lock-holder-record v1\n",
    )
    .expect("a record whose header stands alone");
    // The start that runs the pass: an add takes the index lock, and its sweep is what this control holds.
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["add", "later.txt"]);
    assert_eq!(
        observed.code,
        Some(0),
        "the add goes on: {}",
        stderr_of(&observed)
    );
    assert!(
        empty.exists(),
        "a record a writer has created and not yet written its first line into is left alone, and the sweep removed it"
    );
    assert!(
        header_only.exists(),
        "a record whose header stands alone and names nobody is left alone, and the sweep removed it"
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A named pipe at a lock's PID-file name does not hold a command.
/// Why:
///  The pass reads a PID file on every command now,
///  and a read that opens a pipe waits for a writer that may never come
///  (a review of `675771e759`,
/// finding 2).
///  The read goes through `plain_file`,
/// which refuses everything but a plain file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantFifo('.git/index~pid.lock'); expect(runWrapped(['status']).code).toBe(0); // within the bound
/// ```
#[test]
fn a_fifo_at_a_pid_file_name_does_not_hold_the_command() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("fifo-pid-file");
    let lock: PathBuf = repo.join(".git/index.lock");
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    std::fs::write(lock.as_path(), whole).expect("the lock");
    let fifo: PathBuf = pid_file_of(lock.as_path());
    let mut mkfifo: Command = Command::new("mkfifo");
    mkfifo.arg(fifo.as_path());
    // What: `output_of_within_bound` waits for `mkfifo` and ends it at this file's own command ceiling.
    // Why:  `.output()` waits with no end, and this control exists because a pipe held a read for good:
    //  a plant that never answered would be the same hang one step earlier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = outputOfWithinBound(mkfifoCommand, A_COMMAND_CEILING);
    // ```
    let made: Output = output_of_within_bound(&mut mkfifo, A_COMMAND_CEILING)
        .expect("mkfifo runs and ends within this file's own ceiling for one command");
    assert!(
        made.status.success(),
        "the control makes a named pipe: {}",
        String::from_utf8_lossy(made.stderr.as_slice())
    );
    let (after, elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
    );
    assert_eq!(after.code, Some(0), "the command goes on: {}", after.said);
    assert!(
        elapsed < GOES_ON_WITHIN,
        "the command took {elapsed:?}, which is a read that waited on a pipe"
    );
    assert!(
        lock.exists(),
        "a lock whose PID file is not a plain file keeps its place: {}",
        after.said
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A lock below the walk's depth bound keeps its place,
///  and the record of the gone holder that could have explained it is swept like any other litter.
/// Why:
///  The sweep asks two questions and no third:
///  does a standing lock of this pass name the number,
///  and is the holder gone from this boot,
///  this PID namespace and this machine.
///  A lock at `.git/refs/heads/a/b/c/d/e/f/g/h/i.lock` is one name past `MOST_DEPTH`,
///  so no pass visits it,
///  and its number never stands beside a lock the pass saw.
///  The review of `675771e759` (finding 3) read a lock the walk did not visit as a reason to keep a record
///  that nothing else needed,
///  and the pass went further than the finding asked:
///  where the walk stopped at all it swept nothing,
///  so a walk that stopped at `MOST_ENTRIES` entries kept every record standing in a Git directory of this
///  checkout's size (issue 6923).
///  So the record of this deep lock's gone holder goes with the rest,
///  and the lock itself stays and keeps the bounded wait and the report it always had,
///  which is what `SPEC.md` says happens for a lock no record explains
///  (the section of `SPEC.md` that holds what cannot be proven and what that keeps).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantDeepRefLock(deadHolder); expect(runWrapped(['update-index', '--refresh']).code).toBe(0);
/// expect(records(repo)).not.toInclude('record-deep-lock'); expect(deepLock).toExist();
/// ```
#[test]
fn a_lock_below_the_walks_depth_stays_and_the_record_of_its_gone_holder_is_swept() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("deep-lock-record");
    let (pid, identity) = a_dead_holder();
    let deep: PathBuf = repo.join(".git/refs/heads/a/b/c/d/e/f/g/h/i.lock");
    std::fs::create_dir_all(deep.parent().expect("the lock's folder")).expect("the deep folders");
    std::fs::write(
        deep.as_path(),
        b"0000000000000000000000000000000000000000\n",
    )
    .expect("the deep lock");
    write_after_the_lock(deep.as_path(), format!("pid {pid}\n").as_str());
    plant_record(
        repo.as_path(),
        &[("child", pid, identity)],
        "record-deep-lock",
    );
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["update-index", "--refresh"]);
    assert_eq!(
        observed.code,
        Some(0),
        "the command goes on: {}",
        stderr_of(&observed)
    );
    let folder: PathBuf =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of(repo.join(".git").as_path());
    let kept: bool = std::fs::read_dir(folder.as_path())
        .map(|entries| {
            return entries.flatten().any(|entry| {
                return entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("record-deep-lock");
            });
        })
        .unwrap_or(false);
    assert!(
        !kept,
        "the record of a gone holder whose lock no pass can visit is swept like any other litter"
    );
    assert!(
        deep.exists(),
        "and the deep lock itself is left exactly where it stood, keeping the wait and the report it always had"
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A lock whose PID file names a number a live process has now is kept,
///  even when a record of a dead process names that number:
///  the number was used before,
///  and a record of that earlier process proves nothing about the program that has it now,
///  which may be the Git that wrote this very PID file.
/// Why:
///  Removing such a lock is the worst kind of defect the project knows:
///  the review of `d4a0803231` held a real `git commit --all` in its editor,
///  planted exactly this record,
///  and the removal made that live commit fail with
///  `fatal: repository has been updated, but unable to write new index file ... "git restore --staged :/" to recover`,
///  which for `commit --only <path>` also discards the only copy of that staging.
///  The control that used to assert the removal now asserts the lock stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reused = deadHolder(); plantLock(repo, 'index.lock', process.pid, reused.identity); expect(kept).toBe(true);
/// ```
#[test]
fn a_lock_whose_number_a_live_process_has_is_kept() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("reused-number-lock");
    let (_dead_pid, dead_identity) = a_dead_holder();
    // The number is this control's own process, which runs now; the identity is a process that ended.
    let live_number: i64 = i64::from(std::process::id());
    plant_lock(
        repo.as_path(),
        "index.lock",
        live_number,
        Some(&dead_identity),
        "record-reused",
    );
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["add", "later.txt"],
        "index.lock",
    );
    assert!(
        after.lock_stands,
        "a number a live process has is never proved gone: {}",
        after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim this lock was cleared: {}",
        after.said
    );
    assert!(
        after.said.contains("live process has now"),
        "the line says a live process has the number: {}",
        after.said
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A live real `git commit --all`,
///  held in its editor,
///  with the lock and the PID file it wrote,
///  and the file that lets its editor finish.
/// Why:
///  Three controls state that a live Git's editor-phase lock is kept,
///  each with another record beside it,
///  and one holder serves them all:
///  a commit that outlived the control would keep the fixture's folder,
///  so every control lets it go and waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = aLiveCommitInItsEditor(fixture, repo); // { child, lock, pidFile, letGo }
/// ```
struct LiveCommit {
    /// The commit process.
    child: Child,
    /// The index lock it holds through its editor.
    lock: PathBuf,
    /// The PID file Git wrote beside that lock.
    pid_file: PathBuf,
    /// The file whose appearance lets the editor finish.
    let_go: PathBuf,
}

impl LiveCommit {
    /// The process number the PID file names.
    fn pid(&self) -> i64 {
        return i64::from(self.child.id());
    }
}

/// What:
///  Start the person's own `git commit --all` straight on real Git,
///  with `core.lockfilePid` on,
///  and return it once its editor holds the index lock.
/// Why:
///  A wrapper commit goes to the commit service,
///  whose lock carries the service's own marker,
///  so the editor-phase lock this shape is about is real Git's alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = aLiveCommitInItsEditor(fixture, repo); await reached(live.ready);
/// ```
fn a_live_commit_in_its_editor(
    fixture: &Fixture,
    repo: &Path,
) -> LiveCommit {
    git(fixture, repo, &["config", "core.lockfilePid", "true"]);
    let ready: PathBuf = fixture.root.join("editor-ready");
    let let_go: PathBuf = fixture.root.join("editor-go");
    let editor: PathBuf = fixture.root.join("editor.sh");
    executable(
        editor.as_path(),
        format!(
            "#!/bin/sh\nprintf 'the live commit\\n' > \"$1\"\necho ready > '{}'\nwhile [ ! -e '{}' ]; do sleep 0.05; done\nexit 0\n",
            ready.display(),
            let_go.display()
        )
        .as_bytes(),
    );
    let lock: PathBuf = repo.join(".git/index.lock");
    let pid_file: PathBuf = pid_file_of(lock.as_path());
    let child: Child = spawn_owned(
        crate::support_native_git_command::direct_held(fixture)
            .current_dir(repo)
            .args(["commit", "--all"])
            .env("GIT_EDITOR", editor.as_path())
            .env("EDITOR", editor.as_path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("the live commit starts");
    let began: Instant = Instant::now();
    while !ready.exists() {
        assert!(
            began.elapsed() < HOLD_PATIENCE,
            "the live commit never opened its editor"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        lock.exists(),
        "the live commit holds index.lock through its editor"
    );
    assert!(pid_file.exists(), "and it wrote the PID file that names it");
    return LiveCommit {
        child,
        lock,
        pid_file,
        let_go,
    };
}

/// What:
///  Let a live commit's editor finish,
///  require that it ended well,
///  and require that its commit landed.
/// Why:
///  A lock removed under a live commit makes the commit fail with Git's index-recovery message,
///  so the control's whole claim is that the commit still lands after the wrapper met its lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// release(live.letGo); expect(await live.child).toHaveExited(0); expect(lastSubject()).toBe('the live commit');
/// ```
fn the_live_commit_finishes_and_lands(
    fixture: &Fixture,
    repo: &Path,
    live: LiveCommit,
    label: &str,
) {
    std::fs::write(live.let_go.as_path(), b"go\n").expect("let the editor finish");
    // What: the live commit's ending, waited for under the bound one commit of this target carries.
    // Why:  `Child::wait` waits with no end, and a commit whose editor never returns must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = waitWithin(live.child, aCommitCeiling());   // throws at the ceiling
    // ```
    let ended: ExitStatus = wait_within(live.child, a_commit_ceiling())
        .expect("the live commit ends within the bound every commit of this target carries");
    assert_eq!(
        ended.code(),
        Some(0),
        "{label}: the live commit must finish with its index"
    );
    let subject: String = String::from_utf8_lossy(
        crate::support_running_a_command_and_reading_the_answer::git(
            fixture,
            repo,
            &["log", "-1", "--format=%s"],
        )
        .stdout
        .as_slice(),
    )
    .into_owned();
    assert_eq!(
        subject.trim(),
        "the live commit",
        "{label}: the live commit landed"
    );
}

/// What:
///  A real `git commit --all` held in its editor keeps its lock and finishes its commit
///  while a wrapper command meets the lock and a record of a dead process names the commit's number.
/// Why:
///  This is the review's finding 1 as a control:
///  the lock is a live Git's editor-phase lock,
///  the number a record names was used by a process that ended,
///  and the commit must not lose the index it wrote into that lock.
///  It is the case the fabricated lock of the rewritten control above cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = heldEditorCommit(repo); plantRecord(commit.pid, deadIdentity); expect(runWrapped(['status']).code).toBe(0);
/// expect(lockStands).toBe(true); releaseEditor(); expect(commitExit).toBe(0);
/// ```
#[test]
fn a_live_commits_editor_phase_lock_is_kept_when_a_dead_record_names_its_number() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("live-editor-lock");
    let live: LiveCommit = a_live_commit_in_its_editor(&fixture, repo.as_path());
    let (_dead_pid, dead_identity) = a_dead_holder();
    plant_record(
        repo.as_path(),
        &[("child", live.pid(), dead_identity)],
        "record-of-a-reused-number",
    );
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
    );
    assert_eq!(
        after.code,
        Some(0),
        "the command that meets the lock goes on: {}",
        after.said
    );
    assert!(
        after.lock_stands,
        "the live commit's lock must stay: {}",
        after.said
    );
    assert!(
        live.pid_file.exists(),
        "the live commit's PID file must stay"
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim the live commit's lock was cleared: {}",
        after.said
    );
    the_live_commit_finishes_and_lands(
        &fixture,
        repo.as_path(),
        live,
        "a dead record of its number",
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A live Git's lock is kept where the lock and its PID file carry one birth stamp
///  and this repository's record names the very process that holds it,
///  alive.
/// Why:
///  The equal birth stamp stops proving any order,
///  so the record decides,
///  and a record that names a process which runs proves nothing gone:
///  the wrapper wrote it before that process could take a lock,
///  and the process is still there holding the file.
///  A removal here would delete a live writer's lock,
///  which is the worst defect the project knows (a review of `d4a0803231`),
///  so the record's own answer is a guard and this control states it.
///  Measured 2026-11-30:
///  two files made back to back on this volume share one birth stamp in sixteen of twenty pairs,
///  and one Git writes its lock and its PID file back to back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = aLiveCommitInItsEditor(); plantRecord(live.pid, identityOf(live.pid));
/// expect(runWrapped(['status'], { CLI_GIT_TEST_ONLY_BIRTH_TIME: String(tickBothWereBornIn(lock, pidFile)) }).lockStands).toBe(true);
/// ```
#[test]
fn a_live_commits_editor_phase_lock_is_kept_when_its_record_names_it_alive() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("live-editor-lock-recorded-alive");
    let live: LiveCommit = a_live_commit_in_its_editor(&fixture, repo.as_path());
    let identity: String = identity_of_process(live.pid()).expect("the live commit's identity");
    plant_record(
        repo.as_path(),
        &[("child", live.pid(), identity)],
        "record-of-a-live-holder",
    );
    let tick: Duration =
        the_tick_both_files_were_born_in(live.lock.as_path(), live.pid_file.as_path())
            .expect("this control states the equal stamp: both files have a birth time");
    let tick_in_milliseconds: String = tick.as_millis().to_string();
    let (after, _elapsed) = after_running_with(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
        &[(
            git_policy_cli::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::BIRTH_TIME_VARIABLE,
            tick_in_milliseconds.as_str(),
        )],
    );
    assert!(
        after.lock_stands,
        "a record of a live holder proves nothing gone, so the lock stays: {}",
        after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim a live holder's lock was cleared: {}",
        after.said
    );
    the_live_commit_finishes_and_lands(
        &fixture,
        repo.as_path(),
        live,
        "a record of its live number",
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A live foreign Git's lock is kept where the lock and its PID file carry one birth stamp
///  and this repository's records name no such process.
/// Why:
///  The equal stamp alone proves nothing,
///  which is what the caution about this volume's one-millisecond tick is for:
///  real Git run directly,
///  an editor and an IDE write no record,
///  and a record of a dead process may name a number a later Git has.
///  So the record is what arms the equal case,
///  and without one the lock stays as it always did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = aLiveCommitInItsEditor(); /* no record */ expect(runWrapped(['status'], { CLI_GIT_TEST_ONLY_BIRTH_TIME: String(tickBothWereBornIn(lock, pidFile)) }).lockStands).toBe(true);
/// ```
#[test]
fn a_live_gits_lock_is_kept_where_the_births_are_equal_and_no_record_names_it() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("live-editor-lock-unrecorded");
    let live: LiveCommit = a_live_commit_in_its_editor(&fixture, repo.as_path());
    let tick: Duration =
        the_tick_both_files_were_born_in(live.lock.as_path(), live.pid_file.as_path())
            .expect("this control states the equal stamp: both files have a birth time");
    let tick_in_milliseconds: String = tick.as_millis().to_string();
    let (after, _elapsed) = after_running_with(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
        &[(
            git_policy_cli::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::BIRTH_TIME_VARIABLE,
            tick_in_milliseconds.as_str(),
        )],
    );
    assert!(
        after.lock_stands,
        "no record names this lock's writer, so nothing proves it gone: {}",
        after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim this lock was cleared: {}",
        after.said
    );
    the_live_commit_finishes_and_lands(&fixture, repo.as_path(), live, "no record at all");
    super::commit::remove_settled(&fixture);
}

/// What:
///  No line names the lock a live Git wrote for itself.
/// Why:
///  A Git writes its own number into the PID file beside the lock it took (`core.lockfilePid`),
///  so a PID file that names a running process whose command name starts with `git` names the holder,
///  and the lock is that Git's own until it ends:
///  nothing here is a person's to hear,
///  and no action of theirs clears it.
///  A line here made a control of the whole executable's target red on `main`'s tip:
///  `program_rename_guard::wrapper_processes_racing_to_move_a_kept_folder_lose_nothing` starts several wrapper
///  commands at once,
///  one of them met a sibling command's own transient `index.lock`,
///  and the control failed on that line rather than on anything it is about.
///  The pass removes nothing either way,
///  so only the words change.
///  This volume's clock stamps the lock and the PID file of one Git with one nanosecond,
///  which is the state that only says nothing proves the order,
///  so this control writes the PID file Git wrote again after a pause and states the later stamp it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = aLiveCommitInItsEditor(fixture, repo); rewritePidFile(live.pidFile, live.pid); const after = afterRunning(fixture, repo, ['status', '--porcelain=v1'], 'index.lock');
/// expect(after.code).toBe(0); expect(after.said).not.toContain(lock); expect(after.lockStands).toBe(true);
/// ```
#[test]
fn no_line_names_a_live_gits_own_lock() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("live-git-own-lock-is-quiet");
    let live: LiveCommit = a_live_commit_in_its_editor(&fixture, repo.as_path());
    let lock_named: String = live.lock.to_string_lossy().into_owned();
    // What: the PID file Git wrote, removed and written again with the number of the Git that holds the lock.
    // Why:  the state this control judges is a PID file born strictly after its lock, which is the only order that proves
    //  the PID file was written for this lock; this volume stamps Git's own two writes with one nanosecond.
    std::fs::remove_file(live.pid_file.as_path()).expect("the PID file the live commit wrote");
    std::thread::sleep(APART_ENOUGH_FOR_TWO_STAMPS);
    std::fs::write(
        live.pid_file.as_path(),
        format!("pid {}\n", live.pid()).as_bytes(),
    )
    .expect("the PID file naming the live commit");
    // What: the two birth stamps of the lock and of the PID file, read by this file's one reader of them; the tick it also
    //  takes is the equality it asks about, which this control does not use.
    // Why:  the control states the order it judges instead of passing on a volume that does not give it.
    let (_shares_a_tick, lock_born, pid_born) = the_two_files_share_one_birth_tick(
        live.lock.as_path(),
        live.pid_file.as_path(),
        ONE_SECOND_TICK,
    );
    assert!(
        matches!((lock_born, pid_born), (Some(lock_at), Some(pid_at)) if pid_at > lock_at),
        "this control states a PID file born after its lock: the lock is {lock_born:?} and its PID file {pid_born:?}"
    );
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
    );
    let named: Vec<&str> = after
        .said
        .lines()
        .filter(|line| return line.contains(lock_named.as_str()))
        .collect();
    assert!(
        named.is_empty(),
        "a live Git's own lock is nobody else's to hear about, and these lines name it: {named:?}"
    );
    assert_eq!(
        after.code,
        Some(0),
        "the command that meets a live Git's lock goes on: {}",
        after.said
    );
    assert!(
        after.lock_stands,
        "the live commit's lock must stay: {}",
        after.said
    );
    the_live_commit_finishes_and_lands(&fixture, repo.as_path(), live, "a live Git's own lock");
    super::commit::remove_settled(&fixture);
}

/// What:
///  A lock whose PID file is another program's is kept.
/// Why:
///  Git creates its PID file with `O_EXCL` and writes none when one is in the way,
///  so a lock can carry the PID file of the process that held the same path before it,
///  which names a program that is not the holder at all.
///  That file is strictly earlier than the lock,
///  and the order of the two births is what proves it is not this lock's.
///  A program of another account,
///  or one that is not Git,
///  writes one all the same.
///  Measured 2026-11-30 on this volume:
///  two files fifty milliseconds apart never share a birth stamp in twenty pairs,
///  so a PID file that outlived the lock it was written for cannot carry a later lock's stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantPidFileFirst(otherProgram); sleep(50); plantLock(); expect(runWrapped(['status']).lockStands).toBe(true);
/// ```
#[test]
fn a_lock_whose_pid_file_is_another_programs_is_kept() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("another-programs-pid-file");
    let mut other: Child = spawn_owned(quiet("sleep").arg("600")).expect("another program");
    let lock: PathBuf = repo.join(".git/index.lock");
    let pid_file: PathBuf = pid_file_of(lock.as_path());
    // The other program's file is written first, as Git's own order is: a PID file it found in the way is one it wrote none
    //  beside.
    std::fs::write(
        pid_file.as_path(),
        format!("pid {}\n", other.id()).as_bytes(),
    )
    .expect("the other program's PID file");
    std::thread::sleep(Duration::from_millis(50));
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    std::fs::write(lock.as_path(), whole).expect("the lock");
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
    );
    assert!(
        after.lock_stands,
        "a PID file older than the lock names an earlier holder: {}",
        after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim this lock was cleared: {}",
        after.said
    );
    let _killed = other.kill();
    // What: the killed holder is reaped under the crate's stop grace.
    // Why:  a `Child::wait` here waits with no end, and a holder that would not die must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(other, STOP_GRACE);
    // ```
    let _waited: std::io::Result<ExitStatus> = wait_within(other, STOP_GRACE);
    super::commit::remove_settled(&fixture);
}

/// The variable that makes this test binary hold a lock open,
/// non-dumpably,
/// for the control below.
const HOLD_NON_DUMPABLY: &str = "CLI_GIT_TEST_NON_DUMPABLE_LOCK";

/// What:
///  The child body:
/// hold the lock open for writing,
/// become non-dumpable,
/// and wait to be killed.
/// Why:
///   `PR_SET_DUMPABLE` is reset by `execve`,
///  so the holder must be a process this binary ran,
///  with no exec after the call:
///  a shell made non-dumpable before its own start is dumpable again after it.
///  Inert unless the control set the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env.HOLD) return; const fd = open(lock, 'r+'); prctl(0); writeFileSync(ready); park();
/// ```
#[test]
fn a_non_dumpable_writer_holds_the_lock_for_the_control() {
    let Ok(lock) = std::env::var(HOLD_NON_DUMPABLY) else {
        return;
    };
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(lock.as_str())
        .expect("open the lock for writing");
    // SAFETY: `prctl` takes integers and touches no memory of this process.
    let refused: libc::c_int = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0) };
    assert_eq!(refused, 0, "the holder must become non-dumpable");
    std::fs::write(format!("{lock}.ready"), b"ready\n").expect("the ready file");
    let _held = file;
    std::thread::park();
}

/// What:
///  A lock a non-dumpable writer of this account holds open is kept.
/// Why:
///  The review's finding 2:
///  the kernel closes `/proc/<pid>/fd` of a process of this account that is not dumpable,
///  and a scan that tolerates every `PID ` reason acts through it.
///  The kernel's read lease is refused while any program has the lock open for writing,
///  so the lock stays without reading any descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = nonDumpableWriter(lock); expect(lockStands).toBe(true);
/// ```
#[test]
fn a_lock_a_non_dumpable_writer_of_this_account_holds_open_is_kept() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("non-dumpable-writer");
    let (pid, identity) = a_dead_holder();
    plant_lock(
        repo.as_path(),
        "index.lock",
        pid,
        Some(&identity),
        "record-dead-writer",
    );
    let lock: PathBuf = repo.join(".git/index.lock");
    let mut holder: Child = start_non_dumpable_holder(lock.as_path());
    assert!(
        unreadable_holder(lock.as_path(), i64::from(holder.id())),
        "the holder must be non-dumpable and hold the lock open"
    );
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
    );
    assert_eq!(after.code, Some(0), "the command goes on: {}", after.said);
    assert!(
        after.lock_stands,
        "a writer this account cannot look into keeps the lock: {}",
        after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim this lock was cleared: {}",
        after.said
    );
    let _killed = holder.kill();
    // What: the killed holder is reaped under the crate's stop grace.
    // Why:  a `Child::wait` here waits with no end, and a holder that would not die must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(holder, STOP_GRACE);
    // ```
    let _waited: std::io::Result<ExitStatus> = wait_within(holder, STOP_GRACE);
    super::commit::remove_settled(&fixture);
}

/// This test binary running the child body on `lock`,
/// owned by this test thread.
fn start_non_dumpable_holder(lock: &Path) -> Child {
    let environment: [(&str, &std::ffi::OsStr); 1] = [(HOLD_NON_DUMPABLY, lock.as_os_str())];
    // The holder answers nothing the parent reads: it records itself through the lock file and its ready marker.
    return started(ChildTest {
        exact_test: "killed_holder_lock::a_non_dumpable_writer_holds_the_lock_for_the_control",
        environment: environment.as_slice(),
        standard_output: Stdio::null(),
        standard_error: Stdio::null(),
        ..ChildTest::default()
    });
}

/// Whether the holder is there and this account cannot read its descriptor directory.
fn unreadable_holder(
    lock: &Path,
    pid: i64,
) -> bool {
    let ready: PathBuf = PathBuf::from(format!("{}.ready", lock.display()));
    let began: Instant = Instant::now();
    while began.elapsed() < Duration::from_secs(10) {
        if ready.exists() {
            return std::fs::read_dir(format!("/proc/{pid}/fd")).is_err();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    return false;
}

/// A process table fixture whose namespace links say a command stands in the computer's first process and user namespaces.
fn process_table_in_first_namespaces(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let table: PathBuf = fixture.root.join(format!("process-table-{name}"));
    let links: PathBuf = table.join("self").join("ns");
    std::fs::create_dir_all(links.as_path()).expect("the namespace folder");
    std::os::unix::fs::symlink("pid:[4026531836]", links.join("pid"))
        .expect("the process namespace link");
    std::os::unix::fs::symlink("user:[4026531837]", links.join("user"))
        .expect("the user namespace link");
    return table;
}

/// A cut index lock left by a command of the wrapper's own that was killed half way is cleared by the next command,
/// as the incident of 2026-12-27 01:59 left it:
/// a `git status` started by our command and killed while Git wrote the index lock.
#[test]
fn a_cut_index_lock_left_by_a_killed_command_of_ours_is_cleared() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("killed-command-cut-lock");
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), cut.as_slice()).expect("the cut lock");
    let (pid, identity) = a_dead_holder();
    write_after_the_lock(lock.as_path(), format!("pid {pid}\n").as_str());
    plant_record(
        repo.as_path(),
        &[("child", pid, identity)],
        "record-killed-status",
    );
    let table: PathBuf = process_table_in_first_namespaces(&fixture, "killed-command");
    let table_text: String = table.to_string_lossy().into_owned();
    let (after, elapsed) = after_running_with(
        &fixture,
        repo.as_path(),
        &["status", "--porcelain=v1"],
        "index.lock",
        &[(
            "CLI_GIT_TEST_ONLY_COMMAND_PROCESS_TABLE",
            table_text.as_str(),
        )],
    );
    assert_eq!(
        after.code,
        Some(0),
        "the next command goes on: {}",
        after.said
    );
    assert!(
        !after.lock_stands,
        "the cut lock of our killed command is cleared: {}",
        after.said
    );
    assert!(
        elapsed < GOES_ON_WITHIN,
        "the lock is cleared at once: {elapsed:?}"
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  A lock the wrapper did not take carries no record,
///  so nothing proves its holder gone and it is kept,
///  with the words naming what is known and what a person can do.
/// Why:
///  Real Git run directly,
/// an editor and an IDE write no record of the wrapper's,
///  and a number in a PID file is not a proof:
///  a Git of another PID namespace writes one this table has never had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantLock(repo, 'index.lock', deadPid); /* no record */ expect(add.code).not.toBe(0); expect(lockStands).toBe(true);
/// ```
#[test]
fn a_lock_with_no_record_of_the_wrapper_is_kept() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("unrecorded-lock");
    let (pid, _identity) = a_dead_holder();
    plant_lock(repo.as_path(), "index.lock", pid, None, "record-unused");
    let (after, _elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["add", "later.txt"],
        "index.lock",
    );
    assert!(
        after.lock_stands,
        "a lock no record explains must stay (exit {:?}): {}",
        after.code, after.said
    );
    assert!(
        !after.said.contains("cleared"),
        "nothing may claim an unproven lock was cleared: {}",
        after.said
    );
    assert!(
        after.said.contains("index.lock"),
        "the message must name the lock (exit {:?}): {}",
        after.code,
        after.said
    );
    assert!(
        after.said.contains("no record"),
        "the message must say no record of the wrapper's commands explains that number: {}",
        after.said
    );
    assert!(
        after.said.contains("removing the file"),
        "the message must say what a person can do: {}",
        after.said
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  Two commands that meet one abandoned lock at the same instant end correctly,
///  and the lock is cleared once:
/// the second finds it gone.
/// Why:
///  Each of them takes the exclusive `flock` of the lock file before its last look,
///  so one removal is the only one that happens,
///  and the other finds no lock to explain and stages its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [reader, writer] = await Promise.all([status(), add('a.txt')]); expect([reader.code, writer.code]).toEqual([0, 0]);
/// ```
/// A writer and a reader,
/// not two writers:
/// Git itself lets one index writer at a time hold `index.lock`,
/// so two simultaneous `git add`s die with Git's own `File exists` whatever the wrapper does (`binary_tests.rs`,
///  `the_second_of_two_adds_at_once_...`).
/// The lock this control is about is the *dead* one,
/// and the reader meets it too.
#[test]
fn two_commands_meeting_one_dead_lock_clear_it_once_and_both_end_correctly() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("two-commands-one-lock");
    let (pid, identity) = a_dead_holder();
    plant_lock(
        repo.as_path(),
        "index.lock",
        pid,
        Some(&identity),
        "record-raced",
    );
    std::fs::write(repo.join("first.txt"), "first\n").expect("the first file");
    std::fs::write(repo.join("second.txt"), "second\n").expect("the second file");
    let mut commands: Vec<Command> = Vec::new();
    for arguments in [vec!["status", "--porcelain=v1"], vec!["add", "first.txt"]] {
        let mut command: Command = super::support::bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            wrapper_first_path(&fixture).as_os_str(),
        );
        command
            .current_dir(repo.as_path())
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        commands.push(command);
    }
    let mut children: Vec<Child> = Vec::new();
    for mut command in commands {
        children.push(spawn_owned(&mut command).expect("a command starts"));
    }
    let mut said: String = String::new();
    let mut codes: Vec<Option<i32>> = Vec::new();
    for mut child in children {
        // What: the two pipes are taken before the wait, so the wait may consume the child and this control still reads
        //  what each command said.
        // Why:  `wait_within` answers the ending alone, and `what_the_pipe_holds` reads a pipe a child that has ended
        //  left behind, which is the pair `child_test_process::finished` makes of the same two steps.
        //  The shape is this site's own: a `try_wait` loop would need the same two reads after it, and rebuilding the
        //  command for `output_of_within_bound` is not possible here, because these children are already started and
        //  the control needs both of them running at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdout = child.stdout; const stderr = child.stderr;
        // ```
        let stdout_pipe: Option<std::process::ChildStdout> = child.stdout.take();
        let stderr_pipe: Option<std::process::ChildStderr> = child.stderr.take();
        let status: ExitStatus = wait_within(child, A_COMMAND_CEILING)
            .expect("the command ends within this file's own ceiling for one command");
        let output: Output = Output {
            status,
            stdout: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(stdout_pipe),
            stderr: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(stderr_pipe),
        };
        codes.push(output.status.code());
        said.push_str(String::from_utf8_lossy(output.stderr.as_slice()).as_ref());
    }
    assert_eq!(
        codes,
        vec![Some(0), Some(0)],
        "both commands must end correctly: {said}"
    );
    assert!(
        !repo.join(".git/index.lock").exists(),
        "the lock must be gone"
    );
    let cleared: usize = said.matches("cleared").count();
    assert!(
        cleared <= 1,
        "one removal is told once, and the other command finds no lock to clear: {said}"
    );
    let staged: String = porcelain(&fixture, repo.as_path());
    assert!(
        staged.contains("first.txt"),
        "the writer's file is staged: {staged}"
    );
    super::commit::remove_settled(&fixture);
}

/// What:
///  The index lock of a commit service that was killed is cleared by the next forwarded command,
///  whose notice of the lock is printed once rather than fifty times.
/// Why:
///  A second audit of alpha.14 found a `git add` printing the same notice fifty times in 110 ms,
///  because the retry loop ran Git again for each attempt without asking what the wait proved.
///  The service's own marker proves its holder gone,
/// so its own reclaimer removes the lock,
///  and the command goes on at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantMarkedLock(repo, deadHolder); const add = runWrapped(repo, ['add', 'later.txt']); expect(add.code).toBe(0);
/// expect(add.stderr.match(/index\.lock/g).length).toBeLessThanOrEqual(2);
/// ```
#[test]
fn the_lock_of_a_killed_commit_service_is_cleared_and_its_notice_is_printed_once() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("killed-service-lock");
    let (pid, identity) = a_dead_holder();
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(
        lock.as_path(),
        format!("cli-git-service v2 1 {pid} {identity}\n").as_bytes(),
    )
    .expect("the service's lock");
    let (after, elapsed) = after_running(
        &fixture,
        repo.as_path(),
        &["add", "later.txt"],
        "index.lock",
    );
    assert_eq!(
        after.code,
        Some(0),
        "the add goes on once the dead service's lock is gone: {}",
        after.said
    );
    assert!(
        !after.lock_stands,
        "the killed service's lock must be cleared"
    );
    let mentions: usize = after.said.matches("index.lock").count();
    assert!(
        mentions <= 2,
        "the lock is named once or twice, not fifty times ({mentions}): {}",
        after.said
    );
    assert!(elapsed < GOES_ON_WITHIN, "the add took {elapsed:?}");
    super::commit::remove_settled(&fixture);
}

/// What:
///  The words of a lock that cannot be proven gone are true:
///  they name the lock,
///  what the PID file holds,
///  and the fact that no record of the wrapper's commands names that number.
/// Why:
///  A message that says "no process here will release it" would be false,
///  because a Git of another PID namespace holds it and writes a number this table has never had.
///  The person deciding what to do needs the difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(message).toContain('no record'); expect(message).not.toContain('no process here will release it');
/// ```
#[test]
fn the_message_about_a_lock_that_cannot_be_proven_gone_says_what_is_known() {
    let (fixture, repo): (Fixture, PathBuf) = staged_fixture("unproven-message");
    let (pid, _identity) = a_dead_holder();
    plant_lock(repo.as_path(), "index.lock", pid, None, "record-unused");
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "main"]);
    let said: String = stderr_of(&observed);
    assert!(
        said.contains("index.lock"),
        "the message names the lock: {said}"
    );
    assert!(
        said.contains(format!("{pid}").as_str()),
        "the message names the number the PID file holds: {said}"
    );
    assert!(
        said.contains("no record"),
        "the message says no record of the wrapper's commands names that number: {said}"
    );
    assert!(
        !said.contains("no process here will release it"),
        "the message must not claim a proof it does not have: {said}"
    );
    super::commit::remove_settled(&fixture);
}
