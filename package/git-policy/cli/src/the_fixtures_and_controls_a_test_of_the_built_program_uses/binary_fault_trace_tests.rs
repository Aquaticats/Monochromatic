//! What:
//!  Slow storage,
//! a full disk,
//! failing writes and a process killed at any call,
//! injected into the commit service and into the
//!  wrapper's own merge and worktree-copy flows with `strace --inject` (a `ptrace` of the program:
//! no privilege,
//! no load).
//! Why:
//!  The README promises that a full disk,
//! slow storage and a process killed at any instruction do not strand the repository.
//!  A kill at a chosen phase marker or journal point shows that the recovery for that point works;
//! these controls cover the places between them.
//! Each control counts the calls of one kind that the flow makes (a run with no fault),
//! then repeats the flow with the fault at a spread of those positions,
//! first and last included,
//! and requires after every run that the command ended on its own,
//! that the next ordinary command succeeds without a person repairing anything,
//! that the repository passes `git fsck`,
//! and that nothing of the wrapper stays behind.
//! The counters of `strace` are per process,
//! so a position is the `n`th call of the busiest process.
//! A sweep that faults a service arms its fault on the start the command makes itself,
//!  which is the service that writes the commit,
//!  and gives the command the fixture's stand-in for this session's manager for that start.
//! A control whose run has no `strace` fails with both ways forward,
//! or names itself and passes when the run states that the absence is known (`CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED`,
//! `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/strace_the_controls_run_under.rs`),
//! as the budget controls do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const n of spread(await countCalls('write', flow))) { await runWithFault({ call: 'write', nth: n, effect: 'ENOSPC' }, flow); await expectRecovered(); }
//! ```

use super::commit::{
    packs_a_directory_holds_complete,
    remove_settled,
};
use super::fault::{
    COMMIT_ARGUMENTS,
    Effect,
    Injection,
    When,
    fsck_after_a_fault,
    recovery_query_text,
    staged_repository,
    verify_recovery_with_the_packs_before,
};
use super::fault_limits::check_limited_run;
use super::fault_run::{
    end_the_pressure,
    run_unsettled,
    run_watched,
    spawn_watched,
    unbounded_wrapper,
};
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use super::support::{
    hermetic,
    wrapper_first_path,
};
use crate::fault_run_a_stand_in_for_the_manager::{
    a_manager_that_traces_the_service_it_starts,
    with_manager,
    with_the_fixtures_manager,
};
use crate::fault_run_a_sweep_of_fault_cases::in_batches;
use crate::support_btrfs_controls::ABSENT_ACKNOWLEDGED_VARIABLE;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_directories::fixture_root;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::service_runtime;
use crate::support_program_names_and_time_bound::NATIVE_GIT_BOUND_SECONDS;
use crate::support_resource_limits::ServiceLaunch;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    git_within,
};
use git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::may_clone;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// How many runs one sweep makes at most:
/// the positions are spread over the calls the flow makes,
/// first and last included.
const POSITIONS_PER_SWEEP: usize = 48;

/// How many runs one call's own kill control makes at most.
/// A position cost up to about twenty seconds with its fixture and the recovery commands under the host's load
/// (on 2026-11-09 the copy flow's 12 `pwrite64` positions took 234.1 s while its 16 `openat` ones took 2.3 s,
/// so the spread is the host's and not the control's),
/// and twelve positions keep the worst measured rate inside the five-minute per-test limit.
const POSITIONS_PER_CALL: usize = 12;

/// The switch a control sets to shorten the wait for a commit service to greet.
const SERVICE_START_WAIT_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_START_WAIT_MS";

/// The whole milliseconds the fault controls of this file give that wait.
const CONTROL_SERVICE_START_WAIT_MILLIS: &str = "200";

/// How long each call of the slow-storage control returns late,
/// in microseconds:
/// a slow disk's flush.
const SLOW_FLUSH_MICROSECONDS: u64 = 100_000;

/// The calls that write to storage or set a name,
/// for the sweeps of a service.
/// Removing a name is left out:
/// a disk that is full
///  or failing makes a write,
/// a flush or a rename fail,
/// while the lock files that a failed removal would leave behind need a person to remove them,
/// with native Git as with the wrapper.
/// `fdatasync` is not listed:
/// the measured commit made no `fdatasync` in the service or in the Git it starts (2026-11-09),
///  so injecting there faulted no call.
const STORAGE_CALLS: &[&str] = &["write", "pwrite64", "fsync", "rename", "renameat2"];

/// The calls a kill of the service is swept over:
/// every state-changing call the service process itself makes in one commit with no forks followed
/// (measured 2026-11-09 with `strace --trace` over the whole set),
/// writes,
/// appends,
/// renames,
/// removals,
/// directory creation,
/// permissions,
/// times and the process start of a Git.
/// `openat` counts every open,
/// reads included,
/// because `strace --inject` names a call and an ordinal over all of them.
/// `copy_file_range`,
/// `fsync`,
/// `fdatasync`,
/// `mkdirat` and `vfork` are not listed:
/// the service makes none of them itself in this flow,
///  so a kill at each tested nothing while the list said the service was killed there.
const KILL_CALLS: &[&str] = &[
    "write",
    "pwrite64",
    "ftruncate",
    "openat",
    "rename",
    "renameat2",
    "unlink",
    "unlinkat",
    "mkdir",
    "chmod",
    "utimensat",
    "clone3",
];

/// The `strace` words that run a program under a tracer,
/// in front of the program:
/// the tracer,
/// whether its children are traced,
///  the file it writes,
/// the calls it watches and the fault it injects,
/// if any.
/// One `--quiet` suppresses only the attach and personality messages;
/// the `+++ exited with N +++` lines stay,
/// and `busiest_count` reads a line only when it begins with a process ID and a traced call.
fn tracer(
    trace: &Path,
    syscall: &str,
    fault: Option<&Injection>,
    follow: bool,
) -> Vec<OsString> {
    let mut words: Vec<OsString> = vec![
        strace_program()
            .expect("strace is installed")
            .into_os_string(),
    ];
    if follow {
        words.push(OsString::from("--follow-forks"));
    }
    words.push(OsString::from("--quiet"));
    words.push(OsString::from(format!("--output={}", trace.display())));
    words.push(OsString::from(format!("--trace={syscall}")));
    if let Some(injection) = fault {
        words.push(OsString::from(format!(
            "--inject={}",
            injection.specification()
        )));
    }
    return words;
}

/// How many calls of `syscall` the busiest process of a trace made:
/// the trace of a followed tree has the process ID first on each line,
/// and a trace of one process has none.
fn busiest_count(
    trace: &str,
    syscall: &str,
) -> usize {
    let mut per_process: HashMap<&str, usize> = HashMap::new();
    for line in trace.lines() {
        let (process, call): (&str, &str) = match line.split_once(' ') {
            // Some builds of `strace` pad the process ID with spaces, so the call starts after any number of them.
            Some((first, rest))
                if first.bytes().all(|byte| {
                    return byte.is_ascii_digit();
                }) && !first.is_empty() =>
            {
                (first, rest.trim_start())
            }
            _ => ("", line),
        };
        if call.starts_with(syscall) && call[syscall.len()..].starts_with('(') {
            *per_process.entry(process).or_insert(0) += 1;
        }
    }
    return per_process.values().copied().max().unwrap_or(0);
}

/// Up to `budget` positions in `1..=count`,
/// evenly spread,
/// the first and the last included.
fn positions(
    count: usize,
    budget: usize,
) -> Vec<usize> {
    if count <= budget {
        return (1..=count).collect();
    }
    let mut spread: Vec<usize> = (0..budget)
        .map(|step| {
            return 1 + (count - 1) * step / (budget - 1);
        })
        .collect();
    spread.dedup();
    return spread;
}

/// Fails when a sweep's list names a call its flow never makes:
/// nothing would be faulted at that name,
/// so the list would claim a coverage it never had.
fn require_every_listed_call_is_made(
    label: &str,
    counts: &[(&'static str, usize)],
) {
    let absent: Vec<&'static str> = counts
        .iter()
        .filter(|(_, count)| {
            return *count == 0;
        })
        .map(|(syscall, _)| {
            return *syscall;
        })
        .collect();
    assert!(
        absent.is_empty(),
        "{label} lists calls its flow never makes, so faulting them would test nothing: {absent:?} (measured {counts:?})"
    );
}

/// Every `(call, position)` of a sweep over `counts`,
/// the budget shared in proportion to how often each call is made,
/// each call that is made at all getting at least its first and last.
fn sweep_points(
    counts: &[(&'static str, usize)],
    budget: usize,
) -> Vec<(&'static str, usize)> {
    let total: usize = counts
        .iter()
        .map(|(_, count)| {
            return *count;
        })
        .sum();
    let mut points: Vec<(&'static str, usize)> = Vec::new();
    for (syscall, count) in counts {
        if *count == 0 {
            continue;
        }
        let share: usize = (budget * *count / total.max(1)).max(2);
        points.extend(positions(*count, share).into_iter().map(|position| {
            return (*syscall, position);
        }));
    }
    return points;
}

/// What must hold after the first run met its fault and the pressure ended:
/// the label,
/// the repository,
/// what the first run said,
///  and the packs the pack directory held complete before that run started.
type Recovery = fn(&Fixture, &Path, &str, &str, &[String]) -> Result<(), String>;

/// Recovery as the first commands a person runs after a full or failing disk:
/// stage another file,
/// commit it.
fn recovers_any_way(
    fixture: &Fixture,
    repo: &Path,
    label: &str,
    said: &str,
    packs_before: &[String],
) -> Result<(), String> {
    return verify_recovery_with_the_packs_before(
        fixture,
        repo,
        label,
        said,
        run_unsettled,
        packs_before,
    );
}

/// Recovery after the service itself was killed.
/// A service killed holding Git's index lock leaves the lock with its mark and its process identity;
/// the next landing removes it,
/// because only the service can prove the lock is its own dead instance's
///  (`service_index_lock.rs`).
/// A `git add` before that landing meets the lock as Git does,
/// so the first command after the kill is the commit,
/// and the staging of another file follows it.
fn recovers_after_service_death(
    fixture: &Fixture,
    repo: &Path,
    label: &str,
    said: &str,
    packs_before: &[String],
) -> Result<(), String> {
    let status = run_unsettled(fixture, repo, &["status", "--porcelain"]);
    if status.code != Some(0) {
        return Err(format!(
            "{label}: the next command must succeed, exit {:?}: {}\nfirst run said: {said}",
            status.code,
            String::from_utf8_lossy(status.stderr.as_slice())
        ));
    }
    let commits: String = recovery_query_text(fixture, repo, &["rev-list", "--count", "HEAD"]);
    let shown: String = String::from_utf8_lossy(status.stdout.as_slice()).into_owned();
    match commits.trim() {
        "1" if shown == "A  a.txt\n" => {
            let landed = run_unsettled(
                fixture,
                repo,
                &["commit", "--quiet", "--message=x", "--", "a.txt"],
            );
            if landed.code != Some(0) {
                return Err(format!(
                    "{label}: the commit after the kill must land, exit {:?}: {}\nfirst run said: {said}",
                    landed.code,
                    String::from_utf8_lossy(landed.stderr.as_slice())
                ));
            }
        }
        "2" if shown.is_empty() => {}
        other => {
            return Err(format!(
                "{label}: {other} commits with status {shown:?}; first run said: {said}"
            ));
        }
    }
    return verify_recovery_with_the_packs_before(
        fixture,
        repo,
        label,
        said,
        run_unsettled,
        packs_before,
    );
}

/// What a sweep of a service found:
/// how many runs the fault reached,
/// and how many commits landed despite it.
struct Found {
    /// Runs in which the tracer reports an injected call or a killed process.
    reached: AtomicUsize,
    /// Runs whose commit landed.
    landed: AtomicUsize,
}

/// Whether the trace shows the fault took effect.
fn took_effect(trace: &str) -> bool {
    return trace.contains("(INJECTED)")
        || trace.contains("(DELAYED)")
        || trace.contains("+++ killed by SIGKILL +++");
}

/// What:
///  Wait until the trace shows the fault,
///  for as long as the tracer may still be writing the calls' endings.
/// Why:
///   A traced call that is held is written in two lines:
/// `fsync(13 <unfinished ...>` while it is held,
/// and `... fsync resumed>) = 0 (DELAYED)` when it returns.
/// A trace read as soon as the commit is answered,
/// or as soon as the service is stopped,
/// can hold every held call unfinished and no mark at all,
/// which is what this control reported on 2026-11-09 in a run of the nine `fault_trace` controls
/// (`no flush was delayed, so nothing was tested: 114642 +++ exited with 0 +++`,
/// with the only flush lines reading `fsync(13 <unfinished ...>`) while a run of the control alone passed.
/// The fault is its own clock:
/// a held call returns after `SLOW_FLUSH_MICROSECONDS`,
/// and this waits a hundred of those before it calls the trace broken.
fn wait_for_the_fault(trace: &Path) -> String {
    let mut tracing: String = std::fs::read_to_string(trace).unwrap_or_default();
    let mut looked: u32 = 0;
    while !took_effect(tracing.as_str()) && looked < 100 {
        std::thread::sleep(std::time::Duration::from_micros(SLOW_FLUSH_MICROSECONDS));
        looked += 1;
        let now: String = std::fs::read_to_string(trace).unwrap_or_default();
        tracing = now;
    }
    return tracing;
}

/// Which service one storage sweep arms its fault on:
/// the one the fixture starts in front of the commit,
/// or the one the command starts itself when nothing answers at its worktree's address.
#[derive(Clone, Copy)]
enum WhichService {
    /// The fixture starts it,
    /// and it answers the commit,
    /// as `serve` does for every control that gives the service no manager.
    TheFixturesOwn,
    /// The command finds nothing and starts it,
    /// as every path of the program does on a machine with no service manager
    /// (`d2457a556a`,
    /// merged as `b959010279`),
    /// and the fixture's stand-in manager runs that start under the tracer.
    TheCommandsOwn,
}

/// What:
///  A fixture and one staged repository whose commit's service is started by `service`,
///  with the tracer in front of it,
///  the file the trace is written to,
///  and the runtime directory of the manager the fixture gives the command where the command starts the service.
/// Why:
///  The file a fault is armed in and the service that serves the commit are one arrangement,
///  and a sweep that measured its call counts in one and faulted the other would name positions of a service it
///  never traced.
fn a_fixture_whose_service_is_started_by(
    label: &str,
    service: WhichService,
    syscall: &str,
    fault: Option<&Injection>,
    follow: bool,
) -> (Fixture, PathBuf, PathBuf, Option<PathBuf>) {
    let fixture: Fixture = fixture(label);
    let trace: PathBuf = fixture.root.join("service-trace.txt");
    *fixture.service_launch.lock().expect("the service launch") = match service {
        WhichService::TheFixturesOwn => ServiceLaunch {
            prefix: tracer(trace.as_path(), syscall, fault, follow),
            may_fail_to_start: fault.is_some(),
            ..ServiceLaunch::default()
        },
        WhichService::TheCommandsOwn => ServiceLaunch {
            the_command_starts_it: true,
            ..ServiceLaunch::default()
        },
    };
    let repo: PathBuf = staged_repository(&fixture, "repo");
    let manager: Option<PathBuf> = match service {
        WhichService::TheFixturesOwn => None,
        WhichService::TheCommandsOwn => {
            // The runtime directory the command looks for a service in, which the manager's bus address must lie inside.
            let runtime: PathBuf =
                service_runtime(&fixture).expect("the fixture's runtime directory");
            a_manager_that_traces_the_service_it_starts(
                &fixture,
                tracer(trace.as_path(), syscall, fault, follow).as_slice(),
            );
            Some(runtime)
        }
    };
    return (fixture, trace, repo, manager);
}

/// The commit one case runs,
/// with the fixture's manager named where the case gives one.
fn the_commit_of_a_case(
    fixture: &Fixture,
    repo: &Path,
    manager: Option<&Path>,
) -> Command {
    let mut command: Command = unbounded_wrapper(fixture, repo, COMMIT_ARGUMENTS);
    command.env(
        SERVICE_START_WAIT_VARIABLE,
        CONTROL_SERVICE_START_WAIT_MILLIS,
    );
    if let Some(runtime) = manager {
        with_the_fixtures_manager(&mut command, runtime);
    }
    return command;
}

/// One commit whose service `service` starts under a tracer that injects `fault`,
/// then the fault ends (the service is stopped,
/// the next one runs as in production,
///  with no tracer and no manager),
/// and the repository must recover.
fn service_case(
    label: &str,
    fault: &Injection,
    service: WhichService,
    found: &Found,
    recover: Recovery,
) -> Result<(), String> {
    let (fixture, trace, repo, manager) = a_fixture_whose_service_is_started_by(
        label,
        service,
        fault.syscall,
        Some(fault),
        fault.follow_forks,
    );
    // What: the packs the pack directory held complete before the faulted command starts.
    // Why:  a finished pack that loses its index after this listing is one Git's own removal was cut in,
    //       and a pack with no index that this listing never held whole is a new one, which the read reports.
    let packs_before: Vec<String> =
        packs_a_directory_holds_complete(repo.join(".git/objects/pack").as_path());
    // A service that is killed is started again by the user manager at the client's next connection; a failing disk does not end it.
    let run = || {
        return run_watched(
            &fixture,
            &mut the_commit_of_a_case(&fixture, repo.as_path(), manager.as_deref()),
        );
    };
    let output: Output = if matches!(fault.effect, Effect::Kill) {
        with_manager(&fixture, run)
    } else {
        run()
    };
    let said: String =
        String::from_utf8_lossy(&[output.stdout.as_slice(), output.stderr.as_slice()].concat())
            .into_owned();
    // What: The services this fixture started, read before its stop forgets them.
    // Why:  A case's claim is that the fault is armed on the process that writes its commit;
    //       a service this fixture started in front of the commit is not that process,
    //       because the commit uses it only while it lives and starts its own once it has ended.
    let started_by_the_fixture: Vec<u32> = fixture
        .service
        .lock()
        .expect("the fixture's service lock")
        .as_ref()
        .map(|services| {
            return services.process_ids();
        })
        .unwrap_or_default();
    end_the_pressure(&fixture);
    let traced: String = std::fs::read_to_string(&trace).unwrap_or_default();
    if matches!(service, WhichService::TheCommandsOwn) {
        assert!(
            started_by_the_fixture.is_empty(),
            "{label}: the fixture started the service {started_by_the_fixture:?} of this commit, so the fault was armed on a process the commit does not write through"
        );
        // The limit: a start the wrapper made outside the manager that bound the address before the traced one
        //  would leave a call in the trace as well, so this names the arrangement and not every way round it.
        assert!(
            !traced.trim().is_empty(),
            "{label}: the traced service made no call at all, so nothing of this commit ran under the tracer"
        );
    }
    if took_effect(traced.as_str()) {
        found.reached.fetch_add(1, Ordering::SeqCst);
    }
    if output.status.code() == Some(0) {
        found.landed.fetch_add(1, Ordering::SeqCst);
    }
    let verdict: Result<(), String> = check_limited_run(label, &output, false)
        .and_then(|()| {
            return recover(
                &fixture,
                repo.as_path(),
                label,
                said.as_str(),
                packs_before.as_slice(),
            );
        })
        .map_err(|message| {
            // The fault this case armed, so a red says which calls its kill or break plan hit as well as what it left.
            return format!("{message}\nthe fault: {}", fault.specification());
        });
    remove_settled(&fixture);
    return verdict;
}

/// The busiest process's number of calls of `syscall` in one commit whose service is started by `service`
/// under the tracer.
fn service_call_count(
    syscall: &'static str,
    follow: bool,
    service: WhichService,
) -> usize {
    let (fixture, trace, repo, manager) =
        a_fixture_whose_service_is_started_by("count-service", service, syscall, None, follow);
    let output: Output = run_watched(
        &fixture,
        &mut the_commit_of_a_case(&fixture, repo.as_path(), manager.as_deref()),
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the counting commit lands: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    end_the_pressure(&fixture);
    let traced: Result<String, std::io::Error> = std::fs::read_to_string(&trace);
    let count: usize = busiest_count(traced.as_deref().unwrap_or_default(), syscall);
    assert!(
        count > 0 || syscall != "write",
        "the counting commit's trace holds no write at all: {:?}",
        traced.as_ref().map(|text| {
            return text.chars().take(400).collect::<String>();
        })
    );
    remove_settled(&fixture);
    return count;
}

/// The busiest process's number of calls of each of `calls` in one commit whose service is started by `service`
/// under the tracer,
/// counted from one trace.
fn service_call_counts(
    calls: &[&'static str],
    follow: bool,
    service: WhichService,
) -> Vec<(&'static str, usize)> {
    let watched: String = calls.join(",");
    let (fixture, trace, repo, manager) = a_fixture_whose_service_is_started_by(
        "count-service",
        service,
        watched.as_str(),
        None,
        follow,
    );
    let output: Output = run_watched(
        &fixture,
        &mut the_commit_of_a_case(&fixture, repo.as_path(), manager.as_deref()),
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the counting commit lands: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    end_the_pressure(&fixture);
    let traced: String = std::fs::read_to_string(&trace).unwrap_or_default();
    let counts: Vec<(&'static str, usize)> = calls
        .iter()
        .map(|syscall| return (*syscall, busiest_count(traced.as_str(), syscall)))
        .collect();
    remove_settled(&fixture);
    return counts;
}

/// Sweeps one fault over the calls of the service `service` starts:
/// `effect` at each position of each call in `calls`.
fn sweep_service(
    label: &str,
    calls: &[&'static str],
    effect: Effect,
    when: fn(usize) -> When,
    follow: bool,
    service: WhichService,
    recover: Recovery,
) {
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let counts: Vec<(&'static str, usize)> = service_call_counts(calls, follow, service);
    require_every_listed_call_is_made(label, counts.as_slice());
    let points: Vec<(&'static str, usize)> = sweep_points(counts.as_slice(), POSITIONS_PER_SWEEP);
    assert!(
        !points.is_empty(),
        "the commit made none of the calls {calls:?}: {counts:?}"
    );
    let found: Found = Found {
        reached: AtomicUsize::new(0),
        landed: AtomicUsize::new(0),
    };
    let failures: Vec<String> = in_batches(points.as_slice(), &|(syscall, position): &(
        &'static str,
        usize,
    )| {
        let fault: Injection = Injection {
            syscall,
            effect,
            when: when(*position),
            follow_forks: follow,
        };
        return service_case(
            format!("{label}-{syscall}-{position}").as_str(),
            &fault,
            service,
            &found,
            recover,
        );
    });
    assert!(
        failures.is_empty(),
        "{} of {} faults left the repository unrecovered (call counts {counts:?}):\n{}",
        failures.len(),
        points.len(),
        failures.join("\n")
    );
    assert!(
        found.reached.load(Ordering::SeqCst) > 0,
        "no run reached its fault, so the sweep tested nothing (call counts {counts:?})"
    );
    // The manager starts a killed service again, so the client's resend must land at least some of the commits it interrupted.
    assert!(
        !matches!(effect, Effect::Kill) || found.landed.load(Ordering::SeqCst) > 0,
        "no commit landed through the restarted service, so the resend after a kill was not tested (call counts {counts:?})"
    );
}

/// Sweeps a kill of the service over the positions of one call of one commit.
/// One control covers one call,
/// so each call's positions stay inside the per-test limit.
/// The resend after a kill is covered on its own by
/// `binary_service_tests.rs` (`a_client_that_disappears_after_sending_still_lands_once`),
/// so this control does not require one of its own kills to land a commit.
fn sweep_service_call(
    label: &str,
    syscall: &'static str,
    recover: Recovery,
) {
    if !strace_available_or_acknowledged(label) {
        return;
    }
    assert!(
        KILL_CALLS.contains(&syscall),
        "{label} has no kill control for {syscall}, so a control here would test what its list does not name"
    );
    let count: usize = service_call_count(syscall, false, WhichService::TheFixturesOwn);
    require_every_listed_call_is_made(label, &[(syscall, count)]);
    let points: Vec<(&'static str, usize)> = sweep_points(&[(syscall, count)], POSITIONS_PER_CALL);
    let found: Found = Found {
        reached: AtomicUsize::new(0),
        landed: AtomicUsize::new(0),
    };
    let failures: Vec<String> = in_batches(points.as_slice(), &|(_, position): &(
        &'static str,
        usize,
    )| {
        let fault: Injection = Injection {
            syscall,
            effect: Effect::Kill,
            when: When::Nth(*position),
            follow_forks: false,
        };
        return service_case(
            format!("{label}-{syscall}-{position}").as_str(),
            &fault,
            WhichService::TheFixturesOwn,
            &found,
            recover,
        );
    });
    assert!(
        failures.is_empty(),
        "{} of {} kills left the repository unrecovered ({syscall} count {count}):\n{}",
        failures.len(),
        points.len(),
        failures.join("\n")
    );
    assert!(
        found.reached.load(Ordering::SeqCst) > 0,
        "no run was killed, so the sweep tested nothing ({syscall} count {count})"
    );
}

/// Requires that every call the service kill list names is one the commit makes.
fn require_the_service_kill_list_is_made() {
    if !strace_available_or_acknowledged("the service kill list") {
        return;
    }
    let counts: Vec<(&'static str, usize)> =
        service_call_counts(KILL_CALLS, false, WhichService::TheFixturesOwn);
    require_every_listed_call_is_made("the service kill list", counts.as_slice());
}

/// What:
///  The disk is full from the `n`th write on:
///  every write,
///  in the service and in each Git it starts,
///  fails with no space left.
/// Why the sweep arms it on the start the command makes:
///  the process that writes the commit is the service that answers it,
///  and since `d2457a556a` (merged as `b959010279`) a commit that finds nothing at its worktree's address starts
///  that service itself.
///  A fault armed on a service the fixture started in front of the commit therefore reached nothing whenever that
///  one had ended,
///  and the commit landed through the untraced start the command made.
#[test]
fn a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository() {
    sweep_service(
        "full-disk",
        STORAGE_CALLS,
        Effect::Fail("ENOSPC"),
        When::FromNth,
        true,
        WhichService::TheCommandsOwn,
        recovers_any_way,
    );
}

/// The storage fails with an input/output error from the `n`th call on,
/// in the service and in each Git it starts,
/// and that service is the one the command starts itself.
#[test]
fn storage_that_fails_during_a_commit_leaves_a_recoverable_repository() {
    sweep_service(
        "io-error",
        STORAGE_CALLS,
        Effect::Fail("EIO"),
        When::FromNth,
        true,
        WhichService::TheCommandsOwn,
        recovers_any_way,
    );
}

/// Every call the service kill list names is one the commit makes.
#[test]
fn the_service_kill_list_names_only_calls_the_flow_makes() {
    require_the_service_kill_list_is_made();
}

/// The service is killed at each `write` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_write_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "write", recovers_after_service_death);
}

/// The service is killed at each `pwrite64` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_pwrite64_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "pwrite64", recovers_after_service_death);
}

/// The service is killed at each `ftruncate` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_ftruncate_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "ftruncate", recovers_after_service_death);
}

/// The service is killed at each `openat` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_openat_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "openat", recovers_after_service_death);
}

/// The service is killed at each `rename` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_rename_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "rename", recovers_after_service_death);
}

/// The service is killed at each `renameat2` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_renameat2_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "renameat2", recovers_after_service_death);
}

/// The service is killed at each `unlink` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_unlink_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "unlink", recovers_after_service_death);
}

/// The service is killed at each `unlinkat` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_unlinkat_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "unlinkat", recovers_after_service_death);
}

/// The service is killed at each `mkdir` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_mkdir_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "mkdir", recovers_after_service_death);
}

/// The service is killed at each `chmod` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_chmod_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "chmod", recovers_after_service_death);
}

/// The service is killed at each `utimensat` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_utimensat_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "utimensat", recovers_after_service_death);
}

/// The service is killed at each `clone3` it makes in a commit:
/// the manager starts a new service,
/// the client's request is answered or fails plainly,
/// and no commit is lost or doubled.
#[test]
fn a_service_killed_at_each_clone3_leaves_a_recoverable_repository() {
    sweep_service_call("service-kill", "clone3", recovers_after_service_death);
}

/// Every flush returns late,
/// as on slow storage with a slow fsync:
/// the commit lands,
/// later than it would,
/// and leaves nothing.
#[test]
fn slow_flushes_delay_a_commit_and_change_nothing_else() {
    if !strace_available_or_acknowledged("slow_flushes_delay_a_commit_and_change_nothing_else") {
        return;
    }
    let fixture: Fixture = fixture("slow-flush");
    let trace: PathBuf = fixture.root.join("service-trace.txt");
    let fault: Injection = Injection {
        syscall: "fsync,fdatasync",
        effect: Effect::SlowReturn(SLOW_FLUSH_MICROSECONDS),
        when: When::FromNth(1),
        follow_forks: true,
    };
    *fixture.service_launch.lock().expect("the service launch") = ServiceLaunch {
        prefix: tracer(trace.as_path(), fault.syscall, Some(&fault), true),
        ..ServiceLaunch::default()
    };
    let repo: PathBuf = staged_repository(&fixture, "repo");
    // The packs the pack directory holds complete before the faulted command starts.
    let packs_before: Vec<String> =
        packs_a_directory_holds_complete(repo.join(".git/objects/pack").as_path());
    let output: Output = run_watched(
        &fixture,
        &mut unbounded_wrapper(&fixture, repo.as_path(), COMMIT_ARGUMENTS),
    );
    let said: String =
        String::from_utf8_lossy(&[output.stdout.as_slice(), output.stderr.as_slice()].concat())
            .into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "a slow flush only delays the commit: {said}"
    );
    end_the_pressure(&fixture);
    let traced: String = wait_for_the_fault(trace.as_path());
    assert!(
        took_effect(traced.as_str()),
        "no flush was delayed, so nothing was tested: {traced}"
    );
    assert_eq!(
        verify_recovery_with_the_packs_before(
            &fixture,
            repo.as_path(),
            "slow-flush",
            said.as_str(),
            run_unsettled,
            packs_before.as_slice()
        ),
        Ok(())
    );
    remove_settled(&fixture);
}

/// One commit through the service while every call in `calls` fails from the first on with `EOPNOTSUPP`,
/// in the service and in each Git it starts:
/// the commit still lands.
/// The native control runs the same commit with real Git under the same fault,
/// and must land too ("what Git completes,
/// we complete").
fn commit_lands_while_calls_are_refused(
    label: &str,
    calls: &'static str,
) {
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let fault: Injection = Injection {
        syscall: calls,
        effect: Effect::Fail("EOPNOTSUPP"),
        when: When::FromNth(1),
        follow_forks: true,
    };
    let native: Fixture = fixture(format!("{label}-native").as_str());
    let native_trace: PathBuf = native.root.join("native-trace.txt");
    let native_repo: PathBuf = staged_repository(&native, "repo");
    let words: Vec<OsString> = tracer(native_trace.as_path(), fault.syscall, Some(&fault), true);
    let mut control: Command = Command::new(&words[0]);
    control
        .args(&words[1..])
        .arg("/usr/bin/git")
        .args(COMMIT_ARGUMENTS);
    hermetic(
        &mut control,
        &native,
        OsString::from("/usr/bin:/bin").as_os_str(),
    );
    control.current_dir(native_repo.as_path());
    let native_output: Output = run_watched(&native, &mut control);
    assert_eq!(
        native_output.status.code(),
        Some(0),
        "the control: real Git lands the commit while links are refused: {}",
        String::from_utf8_lossy(native_output.stderr.as_slice())
    );
    remove_settled(&native);
    let fixture: Fixture = fixture(label);
    let trace: PathBuf = fixture.root.join("service-trace.txt");
    *fixture.service_launch.lock().expect("the service launch") = ServiceLaunch {
        prefix: tracer(trace.as_path(), fault.syscall, Some(&fault), true),
        ..ServiceLaunch::default()
    };
    let repo: PathBuf = staged_repository(&fixture, "repo");
    // The packs the pack directory holds complete before the faulted command starts.
    let packs_before: Vec<String> =
        packs_a_directory_holds_complete(repo.join(".git/objects/pack").as_path());
    let output: Output = run_watched(
        &fixture,
        &mut unbounded_wrapper(&fixture, repo.as_path(), COMMIT_ARGUMENTS),
    );
    let said: String =
        String::from_utf8_lossy(&[output.stdout.as_slice(), output.stderr.as_slice()].concat())
            .into_owned();
    end_the_pressure(&fixture);
    let traced: String = std::fs::read_to_string(&trace).unwrap_or_default();
    assert!(
        took_effect(traced.as_str()),
        "no link was refused, so nothing was tested: {traced}"
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the commit lands although links are refused: {said}"
    );
    assert_eq!(
        verify_recovery_with_the_packs_before(
            &fixture,
            repo.as_path(),
            label,
            said.as_str(),
            run_unsettled,
            packs_before.as_slice()
        ),
        Ok(())
    );
    remove_settled(&fixture);
}

/// A state directory on a filesystem that refuses hard links (a FUSE server such as `s3fs-fuse` answers `ENOTSUP`) must not stop
///  a commit:
/// the service's decision file is published without a link where the kernel's exclusive rename works.
#[test]
fn a_filesystem_that_refuses_hard_links_does_not_stop_a_commit() {
    commit_lands_while_calls_are_refused("links-refused", "link,linkat");
}

/// A repository on a filesystem that makes neither a hard link nor a rename that does not replace (a FUSE server such as `s3fs-fuse`
///  answers `ENOTSUP` to both) must not stop a commit:
/// Git creates `index.lock` by exclusive creation and needs neither call,
/// so the service takes its lock that way too.
/// The native control lands the same commit with real Git under the same fault.
#[test]
fn a_filesystem_with_neither_no_replace_rename_nor_links_does_not_stop_a_commit() {
    commit_lands_while_calls_are_refused("neither-refused", "link,linkat,renameat2");
}

/// The service killed at each step of taking the lock on a filesystem that places no file whole,
/// and at each point of a batch.
#[path = "binary_fault_trace_lock_without_links_tests.rs"]
mod lock_without_links;

/// The copy an interrupted add owes,
/// stopped at its ceiling and killed at each call the stop makes,
/// so a kill inside the removal of its journal and its stage still leaves a record that names the worktree.
#[path = "binary_fault_trace_owed_copy_tests.rs"]
mod owed_copy;

/// The wrapper under a tracer that injects `fault`,
/// for the flow in `repo`.
fn traced_wrapper(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
    trace: &Path,
    syscall: &str,
    fault: Option<&Injection>,
    environment: &[(&str, &str)],
) -> Command {
    let words: Vec<OsString> = tracer(trace, syscall, fault, false);
    let mut command: Command = Command::new(&words[0]);
    command
        .args(&words[1..])
        .arg(fixture.root.join("bin/git"))
        .args(arguments);
    hermetic(
        &mut command,
        fixture,
        wrapper_first_path(fixture).as_os_str(),
    );
    if let Some(runtime) = service_runtime(fixture) {
        command.env("XDG_RUNTIME_DIR", runtime);
    }
    for (name, value) in environment {
        command.env(name, value);
    }
    command.env(
        SERVICE_START_WAIT_VARIABLE,
        CONTROL_SERVICE_START_WAIT_MILLIS,
    );
    command.current_dir(directory);
    return command;
}

/// A flow of the wrapper that runs in its own process:
/// a way to set up a fresh fixture,
/// the command line,
/// and what must hold
///  after the wrapper was killed in it and the next commands ran.
struct Flow {
    /// The name of the flow,
    /// for labels.
    name: &'static str,
    /// Makes the repository the flow runs in,
    /// and returns it.
    setup: fn(&Fixture) -> PathBuf,
    /// The command line the wrapper runs.
    arguments: &'static [&'static str],
    /// The calls the wrapper is killed at in this flow,
    /// measured as the calls it makes itself with no forks followed,
    /// on one file system that makes every call of the list.
    killed_at: &'static [&'static str],
    /// The calls of `killed_at` that the fixture root's file system decides,
    /// each with the fact that has the flow make it.
    /// A call whose fact does not hold for the root a run measures is left out of that run's list,
    /// so a flow that behaves one way on a cloning file system and another way elsewhere is covered on both.
    decided_by_the_file_system: &'static [(&'static str, fn(&Path) -> bool)],
    /// Runs the next commands and requires that the repository recovered;
    /// the command line's first run is `killed`.
    recovered: fn(&Fixture, &Path, &Output) -> Result<(), String>,
    /// The variables the flow's own command runs with,
    /// each a control's switch that reaches a state a release reaches only after minutes or not at all.
    environment: &'static [(&'static str, &'static str)],
}

/// How many calls of `syscall` the wrapper makes in a flow with no fault.
fn flow_call_count(
    flow: &Flow,
    syscall: &'static str,
) -> usize {
    let fixture: Fixture = fixture(format!("count-{}", flow.name).as_str());
    let repo: PathBuf = (flow.setup)(&fixture);
    let trace: PathBuf = fixture.root.join("wrapper-trace.txt");
    let output: Output = run_watched(
        &fixture,
        &mut traced_wrapper(
            &fixture,
            repo.as_path(),
            flow.arguments,
            trace.as_path(),
            syscall,
            None,
            flow.environment,
        ),
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the counting run of {} ends well: {}",
        flow.name,
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let count: usize = busiest_count(
        std::fs::read_to_string(&trace).unwrap_or_default().as_str(),
        syscall,
    );
    remove_settled(&fixture);
    return count;
}

/// The number of calls of each of `syscalls` the busiest process of `flow`'s wrapper makes with no fault,
/// counted from one trace.
fn flow_call_counts(
    flow: &Flow,
    syscalls: &[&'static str],
) -> Vec<(&'static str, usize)> {
    let watched: String = syscalls.join(",");
    let fixture: Fixture = fixture(format!("count-{}", flow.name).as_str());
    let repo: PathBuf = (flow.setup)(&fixture);
    let trace: PathBuf = fixture.root.join("wrapper-trace.txt");
    let output: Output = run_watched(
        &fixture,
        &mut traced_wrapper(
            &fixture,
            repo.as_path(),
            flow.arguments,
            trace.as_path(),
            watched.as_str(),
            None,
            flow.environment,
        ),
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the counting run of {} ends well: {}",
        flow.name,
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let traced: String = std::fs::read_to_string(&trace).unwrap_or_default();
    let counts: Vec<(&'static str, usize)> = syscalls
        .iter()
        .map(|syscall| return (*syscall, busiest_count(traced.as_str(), syscall)))
        .collect();
    remove_settled(&fixture);
    return counts;
}

/// Whether a fixture root on `root`'s file system has `flow` make `call`:
/// every call but the ones a file-system fact decides,
/// which that fact answers.
fn flow_makes(
    flow: &Flow,
    call: &str,
    root: &Path,
) -> bool {
    return flow
        .decided_by_the_file_system
        .iter()
        .all(|(decided, holds)| {
            return *decided != call || holds(root);
        });
}

/// The calls of `flow`'s kill list for a fixture root on `root`'s file system.
fn kill_calls(
    flow: &Flow,
    root: &Path,
) -> Vec<&'static str> {
    return flow
        .killed_at
        .iter()
        .copied()
        .filter(|call| {
            return flow_makes(flow, call, root);
        })
        .collect();
}

/// The wrapper is killed at the `n`th call of `syscall` in `flow`;
/// the processes it started end by themselves;
/// the next commands recover the repository.
/// One control covers one call,
/// so each call's positions stay inside the per-test limit.
fn sweep_wrapper_kill(
    flow: &Flow,
    syscall: &'static str,
) {
    if !strace_available_or_acknowledged(flow.name) {
        return;
    }
    assert!(
        flow.killed_at.contains(&syscall),
        "{} has no kill control for {syscall}, so a control here would test what its list does not name",
        flow.name
    );
    let count: usize = flow_call_count(flow, syscall);
    require_every_listed_call_is_made(flow.name, &[(syscall, count)]);
    let points: Vec<(&'static str, usize)> = sweep_points(&[(syscall, count)], POSITIONS_PER_CALL);
    let killed: AtomicUsize = AtomicUsize::new(0);
    let failures: Vec<String> = in_batches(points.as_slice(), &|(_, position): &(
        &'static str,
        usize,
    )| {
        let label: String = format!("kill-{}-{syscall}-{position}", flow.name);
        let fixture: Fixture = fixture(label.as_str());
        let repo: PathBuf = (flow.setup)(&fixture);
        let trace: PathBuf = fixture.root.join("wrapper-trace.txt");
        let fault: Injection = Injection {
            syscall,
            effect: Effect::Kill,
            when: When::Nth(*position),
            follow_forks: false,
        };
        let mut command: Command = traced_wrapper(
            &fixture,
            repo.as_path(),
            flow.arguments,
            trace.as_path(),
            syscall,
            Some(&fault),
            flow.environment,
        );
        let output: Output = spawn_watched(&fixture, &mut command).finish_after_stragglers();
        if took_effect(std::fs::read_to_string(&trace).unwrap_or_default().as_str()) {
            killed.fetch_add(1, Ordering::SeqCst);
        }
        let verdict: Result<(), String> = (flow.recovered)(&fixture, repo.as_path(), &output)
            .map_err(|message| {
                // The fault this case armed, so a red says which call its kill plan hit as well as what it left.
                return format!("{label}: {message}\nthe fault: {}", fault.specification());
            });
        remove_settled(&fixture);
        return verdict;
    });
    assert!(
        failures.is_empty(),
        "{} of {} kills left the repository unrecovered ({syscall} count {count}):\n{}",
        failures.len(),
        points.len(),
        failures.join("\n")
    );
    assert!(
        killed.load(Ordering::SeqCst) > 0,
        "no run was killed, so the sweep tested nothing ({syscall} count {count})"
    );
}

/// Requires that every call a flow's kill controls cover is one the flow makes,
/// so a list cannot name a call whose positions would be empty.
fn require_the_kill_list_is_made(flow: &Flow) {
    if !strace_available_or_acknowledged(flow.name) {
        return;
    }
    let root: PathBuf = fixture_root();
    let calls: Vec<&'static str> = kill_calls(flow, root.as_path());
    let counts: Vec<(&'static str, usize)> = flow_call_counts(flow, calls.as_slice());
    require_every_listed_call_is_made(flow.name, counts.as_slice());
}

/// A repository with another session's work staged and a feature branch to merge,
/// as the merge controls make it.
fn merge_setup(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = super::merge_isolation::diverged(fixture, "repo");
    super::merge_isolation::stage_unrelated_work(fixture, repo.as_path());
    return repo;
}

/// After a merge killed anywhere:
/// the next command recovers;
/// either nothing changed or the merge is whole;
/// the other session's staged work is intact;
/// nothing is left;
/// the merge can be asked for again.
fn merge_recovered(
    fixture: &Fixture,
    repo: &Path,
    killed: &Output,
) -> Result<(), String> {
    let status = run_unsettled(fixture, repo, &["status", "--porcelain=v1"]);
    if status.code != Some(0) {
        return Err(format!(
            "the next command must succeed, exit {:?}: {} (the killed run: {:?})",
            status.code,
            String::from_utf8_lossy(status.stderr.as_slice()),
            killed.status
        ));
    }
    let merges: String =
        recovery_query_text(fixture, repo, &["rev-list", "--count", "--merges", "HEAD"]);
    let shown: String = String::from_utf8_lossy(status.stdout.as_slice()).into_owned();
    let staged_lines: Vec<&str> = shown.lines().collect();
    let other_work_intact: bool = staged_lines.len() == 3
        && staged_lines.iter().any(|line| {
            return line.starts_with("M  u.txt");
        })
        && staged_lines.iter().any(|line| {
            return line.starts_with("A  new.txt");
        })
        && staged_lines.iter().any(|line| {
            return line.starts_with("D  v.txt");
        });
    if merges.trim() == "1" && !other_work_intact {
        return Err(format!(
            "the merge landed but the other session's staged work is not what it was: {shown:?}"
        ));
    }
    if merges.trim() == "0" && shown.lines().count() < 3 {
        return Err(format!(
            "no merge landed but staged work is missing: {shown:?}"
        ));
    }
    if repo.join(".git/index.lock").exists() {
        return Err(String::from("the index lock stays"));
    }
    // A record being written is a dot-file that is renamed into place; one left by a kill is no record, no reader takes it, and
    //  a later merge does not trip on it.
    let records: Vec<PathBuf> = super::merge_isolation::records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    )
    .into_iter()
    .filter(|path| {
        return path.extension().is_none_or(|extension| {
            return extension != "partial";
        });
    })
    .collect();
    if !records.is_empty() {
        return Err(format!("the merge's records stay: {records:?}"));
    }
    let checked: Output = fsck_after_a_fault(fixture, repo);
    if !checked.status.success() || !checked.stderr.is_empty() {
        return Err(format!(
            "git fsck: {}",
            String::from_utf8_lossy(&checked.stderr)
        ));
    }
    let again = run_unsettled(fixture, repo, &["merge", "--no-edit", "feature"]);
    if again.code != Some(0) {
        return Err(format!(
            "the merge asked for again must end well, exit {:?}: {}",
            again.code,
            String::from_utf8_lossy(again.stderr.as_slice())
        ));
    }
    return Ok(());
}

/// The calls the merge flow's kill controls cover:
/// what the wrapper itself makes in it with no forks followed (measured 2026-11-09).
/// `unlinkat`,
/// `mkdirat` and `vfork` are not listed:
/// the wrapper removes with `unlink`,
/// creates directories with `mkdir` and starts Git with `clone3` there,
///  and made none of the three.
/// `openat`,
/// `ftruncate` and `mkdir` are every other state-changing call the flow makes,
/// and `openat` counts reads too because `strace --inject` names a call and an ordinal over all of them.
const MERGE_KILL_CALLS: &[&str] = &[
    "write",
    "pwrite64",
    "fsync",
    "ftruncate",
    "openat",
    "rename",
    "renameat2",
    "unlink",
    "mkdir",
    "clone3",
];

/// The merge flow's shape,
/// shared by each of its kill controls.
fn merge_flow() -> Flow {
    return Flow {
        name: "merge",
        setup: merge_setup,
        arguments: &["merge", "--no-edit", "feature"],
        killed_at: MERGE_KILL_CALLS,
        decided_by_the_file_system: &[],
        recovered: merge_recovered,
        environment: &[],
    };
}

/// Every call the merge flow's kill controls cover is one the flow makes.
#[test]
fn the_merge_kill_list_names_only_calls_the_flow_makes() {
    require_the_kill_list_is_made(&merge_flow());
}

/// A merge over another session's staged work,
/// killed at each `write` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_write_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "write");
}

/// A merge over another session's staged work,
/// killed at each `pwrite64` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_pwrite64_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "pwrite64");
}

/// A merge over another session's staged work,
/// killed at each `fsync` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_fsync_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "fsync");
}

/// A merge over another session's staged work,
/// killed at each `rename` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_rename_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "rename");
}

/// A merge over another session's staged work,
/// killed at each `renameat2` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_renameat2_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "renameat2");
}

/// A merge over another session's staged work,
/// killed at each `unlink` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_unlink_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "unlink");
}

/// A merge over another session's staged work,
/// killed at each `clone3` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_clone3_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "clone3");
}

/// A merge over another session's staged work,
/// killed at each `mkdir` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_mkdir_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "mkdir");
}

/// A merge over another session's staged work,
/// killed at each `ftruncate` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_ftruncate_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "ftruncate");
}

/// A merge over another session's staged work,
/// killed at each `openat` the wrapper makes in it.
#[test]
fn a_merge_killed_at_each_openat_leaves_a_recoverable_checkout() {
    sweep_wrapper_kill(&merge_flow(), "openat");
}

/// A repository whose committed configuration names an ignored rules file,
/// as the worktree-copy controls make it;
/// and whose index the placement ladder's clone rung may vouch for.
/// Why:
///  The rung refuses every tracked entry whose stat data proves nothing;
///  Git's own rule is that an entry as new as the index is racy
///  (`worktree_clean_stat_verdicts::stat_finding`).
///  A fixture that writes its files and commits them inside one second therefore makes its entries racy;
///  the rung ends and Git's own checkout writes the worktree instead;
///  so the calls these controls count are not the calls the rung makes.
///  The flow's `ioctl` is the `FICLONE` of that rung and of the ignored-state copy;
///  a round whose fixture read as racy therefore counted the calls of one route;
///  a round whose fixture read clean counted the calls of the other
///  (measured on 2026-12-01,
/// the report of this round).
fn copy_setup(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = super::worktree_copy::repository_with_rules(fixture, true);
    rewrite_the_index_after_the_files_it_records(fixture, repo.as_path());
    return repo;
}

/// How long the wait for the clock to pass the index's own second may last.
/// Why:
///  A wait has a bound and says what it waited for;
///  this one waits on the system clock's own second,
///  which nothing of ours can hurry.
const CLOCK_SECOND_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// How long one turn of that wait sleeps.
const CLOCK_SECOND_PAUSE: std::time::Duration = std::time::Duration::from_millis(10);

/// How much later than its entries an index must be written for the clone rung to vouch for them,
/// which is one whole second:
/// the rule compares the whole seconds of the two times (`stored.mtime_seconds >= index_seconds`),
/// so an index written in the same second as its entries proves nothing,
/// and one written in any later second proves them.
const A_WHOLE_SECOND_LATER: std::time::Duration = std::time::Duration::from_secs(1);

/// Rewrites `repo`'s index once the clock's own second is past the one the index was written in,
/// which is what makes each tracked file provably clean to the clone rung.
/// Why:
///  The racy rule compares a file's whole modification second with the index file's own second;
///  so the index has to be written in a later second than its files were.
///  `git update-index --force-write-index` rewrites the same entries,
///  and gives the index file that later time.
fn rewrite_the_index_after_the_files_it_records(
    fixture: &Fixture,
    repo: &Path,
) {
    let index: PathBuf = repo.join(".git/index");
    let written: std::time::SystemTime = std::fs::metadata(index.as_path())
        .and_then(|held| return held.modified())
        .expect("the index's own time");
    let began: std::time::Instant = std::time::Instant::now();
    while std::time::SystemTime::now()
        .duration_since(written)
        .unwrap_or_default()
        < A_WHOLE_SECOND_LATER
    {
        assert!(
            began.elapsed() < CLOCK_SECOND_WAIT,
            "the clock did not pass the second the index of {} was written in, so its entries stay racy",
            repo.display()
        );
        std::thread::sleep(CLOCK_SECOND_PAUSE);
    }
    git(fixture, repo, &["update-index", "--force-write-index"]);
}

/// The names a directory holds,
/// or none when it does not exist.
fn names_in(directory: &Path) -> Vec<String> {
    return std::fs::read_dir(directory)
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
}

/// Real Git's answer to `git -C directory arguments`,
/// under the fixture's own bound,
/// which is what a walk of a checkout's ignored entries needs.
///  A read of a checkout that a killed copy left carried no bound before,
///  so a Git waiting there held the control until the test runner ended the run
///  (cause P of `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
///  It keeps the fixture's shared bound rather than the shorter one a recovery's query carries:
///  it lists a whole checkout,
///  and no measurement of this round sized a window of its own.
fn real_git_text(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> Vec<u8> {
    let output: Output = git_within(fixture, directory, arguments, NATIVE_GIT_BOUND_SECONDS);
    return output.stdout;
}

/// What one ignored entry of a checkout is:
/// its kind,
/// its permission bits,
/// and its bytes or its link target.
/// Why:
///   A worktree whose copy finished holds exactly what its source ignores,
/// so a comparison of the two sets is the whole promise the copy makes,
/// and a file that is present but empty or truncated is not the source's entry.
fn ignored_state(
    fixture: &Fixture,
    where_: &Path,
) -> std::collections::BTreeMap<Vec<u8>, String> {
    use std::os::unix::ffi::OsStrExt as _;
    let mut state: std::collections::BTreeMap<Vec<u8>, String> = std::collections::BTreeMap::new();
    if !where_.join(".git").exists() {
        return state;
    }
    let listed: Vec<u8> = real_git_text(
        fixture,
        where_,
        &[
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ],
    );
    for name in listed.split(|byte| {
        return *byte == 0_u8;
    }) {
        if name.is_empty() {
            continue;
        }
        let text: &Path = Path::new(std::ffi::OsStr::from_bytes(
            name.strip_suffix(b"/").unwrap_or(name),
        ));
        visit_ignored(where_, text, &mut state);
    }
    return state;
}

/// What one ignored entry of a checkout is,
/// and every entry below it when it is a directory.
/// Why:
///   A comparison of two checkouts must see the files a copy installs,
/// not the directory a listing collapses them into.
fn visit_ignored(
    where_: &Path,
    relative: &Path,
    state: &mut std::collections::BTreeMap<Vec<u8>, String>,
) {
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::MetadataExt as _;
    let path: PathBuf = where_.join(relative);
    let Ok(held) = std::fs::symlink_metadata(path.as_path()) else {
        return;
    };
    let name: Vec<u8> = relative.as_os_str().as_bytes().to_vec();
    if held.file_type().is_symlink() {
        state.insert(
            name,
            format!(
                "link:{}",
                std::fs::read_link(path.as_path())
                    .expect("target")
                    .to_string_lossy()
            ),
        );
        return;
    }
    if held.is_dir() {
        state.insert(name, format!("dir:{:o}", held.mode() & 0o7777));
        for entry in std::fs::read_dir(path.as_path())
            .expect("directory")
            .flatten()
        {
            visit_ignored(where_, relative.join(entry.file_name()).as_path(), state);
        }
        return;
    }
    let bytes: Vec<u8> = std::fs::read(path.as_path()).expect("bytes");
    state.insert(
        name,
        format!(
            "file:{:o}:{}:{}",
            held.mode() & 0o7777,
            bytes.len(),
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
                bytes.as_slice()
            )
        ),
    );
}

/// The words the wrapper's own report gives for finishing an interrupted add's checkout;
/// `worktree_finish_commands::finish_and_remove`'s `reset` line without the program and the path.
/// Why:
///  The control runs that command;
///  so the words come from one place,
///  and a change to them is a change the control meets here.
const FINISH_THE_CHECKOUT: &[&str] = &[
    "reset",
    "--no-enforce-worktree",
    "--hard",
    "--no-recurse-submodules",
];

/// What:
///  The check that a worktree whose own checkout the kill cut short was named as such,
///  with the command that finishes it.
/// Why:
///   The promise for that state is the report,
///   never a worktree that looks ordinary;
///   a control that accepted the state silently would let a wrapper that stopped saying so pass;
///   one that demanded the finished state would ask the wrapper to replace bytes it cannot prove are the add's own.
fn require_the_finish_line(
    told: &str,
    worktree: &Path,
) -> Result<(), String> {
    if !told.contains("registered and possibly incomplete") {
        return Err(format!(
            "a worktree whose checkout an interrupted add never finished must be named as such: the next commands said {told:?} about {}",
            worktree.display()
        ));
    }
    if !told.contains("reset --no-enforce-worktree --hard") {
        return Err(format!(
            "the line naming {} must give the command that finishes its checkout: the next commands said {told:?}",
            worktree.display()
        ));
    }
    return Ok(());
}

/// After a worktree add killed anywhere:
/// the next command in the repository answers;
/// a command in the new worktree recovers what a dead owner left and names it;
/// a worktree whose own checkout the kill cut short is named as possibly incomplete,
/// with the command that finishes it,
/// and running that command and then a command in the worktree leaves it whole and holding the copy;
/// the worktree,
/// if Git made it,
/// holds exactly the ignored entries its source holds,
/// so no worktree is left looking ordinary and holding less than its source ignores;
/// and no journal,
/// claim,
/// record or stage of a copy into it stays.
/// A kill before Git made the destination leaves a record the recovery keeps until the window in which that Git may
/// still be creating it has passed,
/// and the same command works again.
///
/// Why the checkout is one of the shapes:
///   A kill inside the placement ladder's own copies leaves a tracked file holding part of its source's bytes;
///   `worktree_clone_entry::clone_one_entry` creates the file and then clones into it;
///   and the recovery may not finish that checkout,
///   because `worktree_copy_interrupted_checkout` writes only where every entry standing at the destination
///   holds the source's bytes,
///   so a file of other bytes is named and never replaced
///   (`worktree_copy_interrupted_checkout_tests::a_file_of_other_bytes_stops_the_checkout`).
///   The promise for that state is the wrapper's own report and the two commands it prints
///   (`worktree_copy_interrupted_add_settlement` and `worktree_finish_commands`),
///   which the README states for a kill inside the rung:
///   "the next command reports as an add that is possibly incomplete and follows with the commands that finish it".
///   A control that demanded the finished state there would be asking the wrapper to replace bytes it cannot
///   prove are the add's own;
///   one that accepted the state silently would let a wrapper that stopped naming it pass.
fn copy_recovered(
    fixture: &Fixture,
    repo: &Path,
    killed: &Output,
) -> Result<(), String> {
    let status = run_unsettled(fixture, repo, &["status", "--porcelain=v1"]);
    if status.code != Some(0) {
        return Err(format!(
            "the next command must succeed, exit {:?}: {} (the killed run: {:?})",
            status.code,
            String::from_utf8_lossy(status.stderr.as_slice()),
            killed.status
        ));
    }
    let worktree: PathBuf = fixture.root.join("one");
    // Whether Git made the worktree at all: a kill before its Git ran leaves a record whose Git process was never named,
    // and the recovery keeps that record for the window in which that Git may still be creating the destination.
    let made_by_git: bool = worktree.join(".git").exists();
    // What a recovery pass told the person: the first command in the repository settles a dead add's records and says
    // which worktree it filled or left unfilled, and a linked worktree runs such a pass before it forwards too.
    let mut told: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    if made_by_git {
        let inside = run_unsettled(
            fixture,
            worktree.as_path(),
            &["rev-parse", "--is-inside-work-tree"],
        );
        if inside.code != Some(0) {
            return Err(format!(
                "the worktree Git made must answer, exit {:?}: {}",
                inside.code,
                String::from_utf8_lossy(inside.stderr.as_slice())
            ));
        }
        told.push_str(String::from_utf8_lossy(inside.stderr.as_slice()).as_ref());
    } else {
        // Git had not made it (or its half-made directory was removed by Git's own cleanup): the same command works again.
        let _pruned = run_unsettled(fixture, repo, &["worktree", "prune"]);
        let _removed = std::fs::remove_dir_all(&worktree);
        let again = run_unsettled(
            fixture,
            repo,
            &["worktree", "add", "--quiet", "-b", "one-again", "../one"],
        );
        told.push_str(String::from_utf8_lossy(again.stderr.as_slice()).as_ref());
        if again.code != Some(0) {
            // The branch name of the killed run may exist: that is Git's answer, not a wrapper defect, when it says so.
            let words: String = String::from_utf8_lossy(again.stderr.as_slice()).into_owned();
            if !words.contains("already exists") {
                return Err(format!(
                    "the worktree add asked for again must end well, exit {:?}: {words}",
                    again.code
                ));
            }
        }
    }
    let made: bool = worktree.join(".git").exists();
    if !made {
        return Err(format!(
            "the next commands made no worktree at {}: {told:?}",
            worktree.display()
        ));
    }
    // What: the checkout the add never finished, finished by the command the wrapper's own report prints.
    // Why: the report names that state and gives the command, and the copy is owed to a worktree whose checkout is
    //  whole, so the report's command comes first and the command that makes the copy after it; a control that
    //  stopped at the report would leave the ignored state missing and call the wrapper's own promise a failure.
    if told.contains("registered and possibly incomplete") {
        require_the_finish_line(told.as_str(), worktree.as_path())?;
        let finished: crate::support_observation::Observed =
            run_unsettled(fixture, worktree.as_path(), FINISH_THE_CHECKOUT);
        told.push_str(String::from_utf8_lossy(finished.stderr.as_slice()).as_ref());
        if finished.code != Some(0) {
            return Err(format!(
                "the command the report gives to finish an interrupted add must end well, exit {:?}: {}",
                finished.code,
                String::from_utf8_lossy(finished.stderr.as_slice())
            ));
        }
        // The copy is made by a command that runs in the worktree it fills, and the report says the first command run
        // there makes it, so one more command is asked for now that the checkout is whole.
        let again: crate::support_observation::Observed = run_unsettled(
            fixture,
            worktree.as_path(),
            &["rev-parse", "--is-inside-work-tree"],
        );
        told.push_str(String::from_utf8_lossy(again.stderr.as_slice()).as_ref());
        if again.code != Some(0) {
            return Err(format!(
                "a command in the worktree must answer after the report's command finished its checkout, exit {:?}: {}",
                again.code,
                String::from_utf8_lossy(again.stderr.as_slice())
            ));
        }
    }
    let source_state: std::collections::BTreeMap<Vec<u8>, String> = ignored_state(fixture, repo);
    let worktree_state: std::collections::BTreeMap<Vec<u8>, String> =
        ignored_state(fixture, worktree.as_path());
    if source_state != worktree_state {
        let missing: Vec<String> = source_state
            .keys()
            .filter(|name| {
                return !worktree_state.contains_key(*name);
            })
            .map(|name| {
                return String::from_utf8_lossy(name).into_owned();
            })
            .collect();
        let differing: Vec<String> = source_state
            .iter()
            .filter(|(name, value)| {
                return worktree_state.get(*name).is_some_and(|found| {
                    return found != *value;
                });
            })
            .map(|(name, value)| {
                return format!(
                    "{}: {} is not {value}",
                    String::from_utf8_lossy(name),
                    worktree_state.get(name).cloned().unwrap_or_default()
                );
            })
            .collect();
        let extra: Vec<String> = worktree_state
            .keys()
            .filter(|name| {
                return !source_state.contains_key(*name);
            })
            .map(|name| {
                return String::from_utf8_lossy(name).into_owned();
            })
            .collect();
        return Err(format!(
            "the worktree does not hold the ignored state of its source: missing {missing:?}, differing {differing:?}, extra {extra:?}; the next commands said {told:?}"
        ));
    }
    // A record of an add whose Git never made its destination may stay: the recovery keeps a record that names no Git until
    // the window in which that Git may still be creating the destination has passed, and settles it then, saying nothing
    // about a worktree nothing needs.
    if !made_by_git {
        return Ok(());
    }
    let journal_root: PathBuf = repo.join(".git/monochromatic-git-policy-cli-worktree-copy/v1");
    let left: Vec<String> = names_in(journal_root.as_path());
    if !left.is_empty() {
        return Err(format!(
            "records of the copy stay after the next commands: {left:?}"
        ));
    }
    let staging: Vec<String> = names_in(fixture.root.as_path())
        .into_iter()
        .filter(|name| {
            return name.starts_with(".cli-git-worktree-copy-");
        })
        .collect();
    if !staging.is_empty() {
        return Err(format!(
            "a stage of the copy stays beside the worktree: {staging:?}; the next commands said {told:?}"
        ));
    }
    return Ok(());
}

/// A repository with the copy flow's own ignored state,
/// and a worktree Git registered without a checkout,
/// whose one tracked file holds no bytes at all,
/// which is the shape a kill at the `FICLONE` of the placement ladder's own copy leaves:
/// `worktree_clone_entry::clone_one_entry` creates the file and then clones into it.
/// The add's own records are planted as a killed add leaves them,
/// because the report the wrapper gives is read from them.
fn half_checked_out_worktree_setup(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = copy_setup(fixture);
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--no-checkout",
            "--quiet",
            "-b",
            "one",
            "../one",
        ],
    );
    let destination: PathBuf =
        std::fs::canonicalize(fixture.root.join("one")).expect("canonical worktree");
    std::fs::write(destination.join("a.txt"), b"").expect("the file the killed clone left empty");
    let source: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical source");
    let owed: git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy =
        git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy {
            source,
            selection:
                git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedSelection::MainCheckout,
        };
    let claim =
        git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
            repo.join(".git").as_path(),
            destination.as_path(),
            &super::support::dead_copy_owner(),
            Some(&owed),
        )
        .expect("the claim an interrupted add leaves");
    // The add's process died here, so neither record is released nor dropped cleanly.
    std::mem::forget(claim);
    return destination;
}

/// What:
///  The whole promise for a worktree whose own checkout the kill cut short:
///  the next commands either finish that checkout themselves and make the copy,
///  or name the worktree as possibly incomplete with the command that finishes it,
///  and either way the worktree ends whole and holding the ignored state of its source.
/// Why:
///   The state is planted rather than reached by a kill,
///   so this control holds in every run of the target and on every file system,
///   and it fails when the wrapper stops naming that state,
///   when the recovery stops finishing a checkout that stands provably as the add's own,
///   or when the command the report prints stops finishing it.
#[test]
fn a_worktree_whose_own_checkout_a_kill_cut_short_is_named_and_the_command_it_prints_finishes_it() {
    let fixture: Fixture = fixture("half-checked-out");
    let worktree: PathBuf = half_checked_out_worktree_setup(&fixture);
    let repo: PathBuf = fixture.root.join("repo");
    let status: crate::support_observation::Observed =
        run_unsettled(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let inside: crate::support_observation::Observed = run_unsettled(
        &fixture,
        worktree.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    let mut told: String = format!(
        "{}{}",
        String::from_utf8_lossy(status.stderr.as_slice()),
        String::from_utf8_lossy(inside.stderr.as_slice())
    );
    let mut finished: Option<crate::support_observation::Observed> = None;
    let mut after: Option<crate::support_observation::Observed> = None;
    if told.contains("registered and possibly incomplete") {
        finished = Some(run_unsettled(
            &fixture,
            worktree.as_path(),
            FINISH_THE_CHECKOUT,
        ));
        if let Some(answer) = finished.as_ref() {
            told.push_str(String::from_utf8_lossy(answer.stderr.as_slice()).as_ref());
        }
        after = Some(run_unsettled(
            &fixture,
            worktree.as_path(),
            &["rev-parse", "--is-inside-work-tree"],
        ));
        if let Some(answer) = after.as_ref() {
            told.push_str(String::from_utf8_lossy(answer.stderr.as_slice()).as_ref());
        }
    }
    let whole: crate::support_observation::Observed =
        crate::support_running_a_command_and_reading_the_answer::run_direct(
            &fixture,
            worktree.as_path(),
            &["status", "--porcelain=v1"],
        );
    let source_state: std::collections::BTreeMap<Vec<u8>, String> =
        ignored_state(&fixture, repo.as_path());
    let worktree_state: std::collections::BTreeMap<Vec<u8>, String> =
        ignored_state(&fixture, worktree.as_path());
    let verdict: Result<(), String> = (|| {
        for (command, ran) in [
            ("the next command in the repository", Some(&status)),
            ("a command in the worktree Git registered", Some(&inside)),
            ("the command the report gives", finished.as_ref()),
            (
                "a command in the worktree once its checkout is finished",
                after.as_ref(),
            ),
        ] {
            let Some(answer) = ran else {
                continue;
            };
            if answer.code != Some(0) {
                return Err(format!(
                    "{command} must answer, exit {:?}: {}",
                    answer.code,
                    String::from_utf8_lossy(answer.stderr.as_slice())
                ));
            }
        }
        if finished.is_some() {
            require_the_finish_line(told.as_str(), worktree.as_path())?;
        }
        if !told.contains("finished the checkout an interrupted `git worktree add` left incomplete")
        {
            return Err(format!(
                "a command must name the checkout an interrupted add left incomplete in {}: the next commands said {told:?}",
                worktree.display()
            ));
        }
        if whole.code != Some(0) || !whole.stdout.is_empty() {
            return Err(format!(
                "the worktree must hold every tracked file once the commands ran, exit {:?}: {}",
                whole.code,
                String::from_utf8_lossy(whole.stdout.as_slice())
            ));
        }
        if source_state == worktree_state {
            return Ok(());
        }
        return Err(format!(
            "the worktree must hold the ignored state of its source once the commands ran: missing {:?}, extra {:?}; the commands said {told:?}",
            names_missing(&source_state, &worktree_state),
            names_missing(&worktree_state, &source_state)
        ));
    })();
    remove_settled(&fixture);
    if let Err(reason) = verdict {
        panic!("{reason}");
    }
}

/// The names `wanted` holds that `found` does not,
/// as text,
/// so a refusal says which entries of the ignored state are missing or extra.
fn names_missing(
    wanted: &std::collections::BTreeMap<Vec<u8>, String>,
    found: &std::collections::BTreeMap<Vec<u8>, String>,
) -> Vec<String> {
    return wanted
        .keys()
        .filter(|name| {
            return !found.contains_key(*name);
        })
        .map(|name| {
            return String::from_utf8_lossy(name).into_owned();
        })
        .collect();
}

/// The calls the worktree-copy flow's kill controls cover:
/// what the wrapper itself makes in it with no forks followed (measured 2026-11-09).
/// `unlinkat`,
/// `mkdirat` and `vfork` are not listed:
/// the wrapper removes with `unlink` and `rmdir`,
/// creates directories with `mkdir` and starts Git with `clone3` there,
///  and made none of the three.
/// `openat`,
/// `openat2`,
/// `ftruncate`,
/// `rmdir`,
/// `mkdir`,
/// `chmod` and `ioctl` are every other state-changing call it makes;
/// `ioctl` carries the btrfs subvolume creation and the `FICLONE` calls of the placement ladder's own copies,
/// which run on the add's thread;
/// it stands in this list only where the fixture root's file system shares data blocks between files,
/// because the ladder clones there and lets Git check the worktree out everywhere else
/// (`may_clone` in `fs_kind`,
/// recorded in `copy_flow`).
/// The `FICLONE` calls of the ignored-state copy's stage are not among them:
/// that copy runs as a job of the process's blocking pool,
/// and `strace` without `--follow-forks` traces the calling thread alone,
/// so those calls are neither counted nor killed (measured 2026-12-01,
/// `package/git-policy/cli/doc/git-policy-cli-a-fault-trace-sweep-counts-one-thread-and-a-racy-index-changes-the-route.md`).
/// `openat` counts reads too,
/// because `strace --inject` names a call and an ordinal over all of them.
const COPY_KILL_CALLS: &[&str] = &[
    "write",
    "pwrite64",
    "fsync",
    "ftruncate",
    "openat",
    "openat2",
    "rename",
    "renameat2",
    "unlink",
    "rmdir",
    "mkdir",
    "chmod",
    "ioctl",
    "clone3",
];

/// The worktree-copy flow's shape,
/// shared by each of its kill controls.
fn copy_flow() -> Flow {
    return Flow {
        name: "copy",
        setup: copy_setup,
        arguments: &["worktree", "add", "--quiet", "-b", "one", "../one"],
        killed_at: COPY_KILL_CALLS,
        decided_by_the_file_system: &[("ioctl", may_clone)],
        recovered: copy_recovered,
        environment: &[],
    };
}

/// Every call the worktree-copy flow's kill controls cover is one the flow makes.
#[test]
fn the_worktree_copy_kill_list_names_only_calls_the_flow_makes() {
    require_the_kill_list_is_made(&copy_flow());
}

/// A worktree add with the ignored-state copy,
/// killed at each `write` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_write_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "write");
}

/// A worktree add with the ignored-state copy,
/// killed at each `pwrite64` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_pwrite64_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "pwrite64");
}

/// A worktree add with the ignored-state copy,
/// killed at each `fsync` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_fsync_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "fsync");
}

/// A worktree add with the ignored-state copy,
/// killed at each `rename` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_rename_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "rename");
}

/// A worktree add with the ignored-state copy,
/// killed at each `renameat2` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_renameat2_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "renameat2");
}

/// A worktree add with the ignored-state copy,
/// killed at each `unlink` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_unlink_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "unlink");
}

/// A worktree add with the ignored-state copy,
/// killed at each `clone3` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_clone3_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "clone3");
}

/// A worktree add with the ignored-state copy,
/// killed at each `openat` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_openat_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "openat");
}

/// A worktree add with the ignored-state copy,
/// killed at each `openat2` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_openat2_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "openat2");
}

/// A worktree add with the ignored-state copy,
/// killed at each `ftruncate` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_ftruncate_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "ftruncate");
}

/// A worktree add with the ignored-state copy,
/// killed at each `rmdir` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_rmdir_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "rmdir");
}

/// A worktree add with the ignored-state copy,
/// killed at each `mkdir` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_mkdir_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "mkdir");
}

/// A worktree add with the ignored-state copy,
/// killed at each `chmod` the wrapper makes in it.
#[test]
fn a_worktree_copy_killed_at_each_chmod_leaves_a_recoverable_repository() {
    sweep_wrapper_kill(&copy_flow(), "chmod");
}

/// A worktree add with the ignored-state copy,
/// killed at each `ioctl` the wrapper makes in it.
///
/// The copy flow clones each staged file only where the fixture root's file system shares data blocks between files
/// (`may_clone`);
/// every other file system has Git check the worktree out instead,
/// so there is no `ioctl` to be killed at and the control says it did not run rather than passing as coverage it has
/// not.
/// It fails with the fixture root it found unless the run states that the absence is known
/// (`CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`,
/// which the gate image sets because its fixture root is a tmpfs that shares no data blocks).
#[test]
fn a_worktree_copy_killed_at_each_ioctl_leaves_a_recoverable_repository() {
    let root: PathBuf = fixture_root();
    if !flow_makes(&copy_flow(), "ioctl", root.as_path()) {
        let acknowledged: bool =
            std::env::var_os(ABSENT_ACKNOWLEDGED_VARIABLE).is_some_and(|value| {
                return !value.is_empty();
            });
        assert!(
            acknowledged,
            "the control needs a fixture root on a file system that shares data blocks between files, so the copy flow \
             clones and makes an ioctl, but {} shares none; set CLI_GIT_TEST_ROOT to a directory on such a file system, \
             or set {ABSENT_ACKNOWLEDGED_VARIABLE}=1 to state that this run has none",
            root.display()
        );
        eprintln!(
            "skipped: the fixture root {} is on a file system that shares no data blocks between files, so the copy flow clones nothing and makes no ioctl",
            root.display()
        );
        return;
    }
    sweep_wrapper_kill(&copy_flow(), "ioctl");
}
