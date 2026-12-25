//! What:
//! Round 16 tests:
//! the fixes asked for by the certification pass of groups 1 and 2 (`cargo-shadow-cert-sol-1.txt`,
//! `cargo-shadow-cert-sol-2.txt`).
//! Why:
//! The pass found tests that pass although a weaker outcome than the guarantee would also pass them;
//! each test here discriminates the guarantee from the weaker outcome named in the pass,
//! and the planted regression that would have passed before is run as a control where one can be built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('round sixteen', () => { it('a launcher born at the launch boundary is in the wrapper group', ...) })
//! ```

/// A box that can be changed through a shared reference.
/// What:
///     `RefCell` is a standard library wrapper that lets code holding only a shared reference replace what is inside,
///     checking while the program runs that nobody else is using it at that moment.
/// Why:
///     The startup hook is a closure the runner calls later,
/// and the test reads what the hook saw after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: const seen = { current: undefined }
/// ```
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::rc::Rc;
use std::sync::{
    Arc,
    Mutex,
};
/// The handle of a started thread.
/// What:
///     `JoinHandle` is what starting a thread gives back;
/// asking it to `join` waits for the thread and hands over its answer.
///     Its sibling `std::thread::Thread` only names a thread and has no answer to hand over.
/// Why:
///     A thread watches for the held launcher's end,
/// and the test needs the moment that thread saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: const died: Promise<number> = watch(pid)
/// ```
use std::thread::JoinHandle;
use std::time::{
    Duration,
    Instant,
};

use crate::bounded_run::{
    Bound,
    QUIESCE_BOUND,
    RunError,
    on_start_for_test,
    on_startup_for_test,
    open_pidfd,
    output_within,
    take_trace_for_test,
    use_route_settings_for_test,
    wait_for_exit,
};
use crate::cgroup_test_support::{
    gate_patience,
    group_of,
    run_until_the_payload_started,
    start_in_scope,
    v2_path_of_cgroup_file,
    wait_until,
};
use crate::contain_counterexample_tests::{
    read_pid,
    wait_for_file,
};
use crate::control_group::RouteSettings;
use crate::test_scratch::scratch;
/// A process number as a type of its own.
/// What:
///     `rustix` is a library of safe wrappers for the calls of the Linux kernel.
///     `Pid` is a process number that cannot be zero;
/// its sibling is the bare integer `i32`.
/// Why:
///     `open_pidfd` takes a `Pid`,
/// so the number the launcher published is turned into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: const pid: number = child.pid
/// ```
use rustix::process::Pid;

/// A bound for the commands of these tests.
fn bound(limit: Duration) -> Bound {
    return Bound {
        limit,
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// Runs `work` on a thread and requires its answer within `window` while the caller still holds whatever the work contends for.
/// A contender that waits for the holder would answer only after the caller released it,
/// which this observation never does before the answer (certification group 1,
/// V6:
/// a busy lock returns at once).
pub(crate) fn answers_within<T: Send + 'static>(
    what: &str,
    window: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = std::sync::mpsc::channel::<T>();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    return receiver.recv_timeout(window).unwrap_or_else(|_| { panic!("{what} did not answer within {window:?} while the lock was held: it waited for the holder"); });
}

/// The scope a bounded run planned and launched,
/// read from the run's own trace (`launch scope <name>`);
/// the trace is the thread's,
/// so it is taken on the thread that ran.
pub(crate) fn launched_scope(trace: &[String]) -> String {
    let launches: Vec<&String> = trace
        .iter()
        .filter(|event| {
            return event.starts_with("launch scope ");
        })
        .collect();
    assert_eq!(launches.len(), 1, "a run launches one scope: {trace:?}");
    return launches[0].trim_start_matches("launch scope ").to_string();
}

//region the launch boundary
// What the region covers: the actual spawn of the launcher and its association with a scope, held under a handshake.

/// The environment variable that gives the helper process of the control its gate directory.
const FIXTURE_GATES: &str = "CARGO_SHADOW_ROUND_SIXTEEN_GATES";

/// The environment variable that gives the helper process of the control the `cgroup.procs` it moves itself into.
const FIXTURE_MOVE_INTO: &str = "CARGO_SHADOW_ROUND_SIXTEEN_MOVE_INTO";

/// A stand-in for `systemd-run` that holds the launcher at the boundary the manager crosses to put it into its scope:
/// the script takes a numbered slot,
/// publishes its own process id,
/// waits for the gate file of its slot,
/// and only then becomes the real `systemd-run`.
/// A launcher held there has been spawned by the wrapper and is not in a scope yet,
/// so what group it is in is the group the wrapper had at the moment of the spawn.
fn gated_systemd_run(directory: &Path) -> PathBuf {
    let script: PathBuf = directory.join("gated-systemd-run");
    // The gate is one the test opens; where the test fails before it does, the loop counts its looks and gives up on its own, so a
    // stand-in left behind holds no slot for the rest of the machine's uptime (issue 6576).
    let text: String = format!(
        "#!/bin/sh\nd={dir}\ni=1\nwhile ! mkdir \"$d/slot-$i\" 2>/dev/null; do i=$((i+1)); done\necho $$ > \"$d/pid-$i.part\"; mv \"$d/pid-$i.part\" \"$d/pid-$i\"\nn=0\nwhile [ ! -e \"$d/open-$i\" ] && [ \"$n\" -lt {looks} ]; do sleep 0.01; n=$((n+1)); done\nexec systemd-run \"$@\"\n",
        dir = directory.display(),
        looks = crate::cgroup_test_support::gate_looks(Duration::from_millis(10))
    );
    fs::write(&script, text).expect("write the stand-in");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return script;
}

/// What the wrapper and the held launchers were seen in,
/// at the boundary and after it.
struct Seen {
    /// The group the wrapper had before anything started.
    original: String,
    /// The wrapper's group while the first launcher was held.
    wrapper_first: String,
    /// The first launcher's group while it was held.
    launcher_first: String,
    /// The wrapper's group while both launchers were held and the unrelated child had been spawned.
    wrapper_second: String,
    /// The second launcher's group while it was held.
    launcher_second: String,
    /// The unrelated child's group when it was spawned between the two spawns.
    unrelated: String,
    /// Whether the unrelated child lived to the end.
    unrelated_alive: bool,
    /// The control group path the first program reported,
    /// in the file's own format.
    first_scope: String,
    /// The control group path the second program reported.
    second_scope: String,
    /// The scope the first run planned and launched,
    /// from its own trace.
    first_planned: String,
    /// The scope the second run planned and launched.
    second_planned: String,
    /// The wrapper's group at the end.
    wrapper_after: String,
}

/// Runs the scenario of the row A1,
/// V3:
/// a bounded run whose launcher is held at the launch boundary,
/// an unrelated ordinary spawn,
/// and a second bounded run whose launcher is held there too;
/// then both are let go.
/// With `move_into`,
/// the first run's start moves the whole process into that group right before the launcher is spawned (the
/// regression the pass describes,
/// which is not restored),
/// so the launcher is born in the wrong group.
fn at_the_launch_boundary(
    directory: &Path,
    move_into: Option<PathBuf>,
) -> Result<Seen, String> {
    let original: String = group_of("self");
    let refusal: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let settings: RouteSettings = RouteSettings {
        systemd_run: gated_systemd_run(directory).display().to_string(),
        ..RouteSettings::default()
    };
    let first_settings: RouteSettings = settings.clone();
    let refusal_for_move: Arc<Mutex<Option<String>>> = Arc::clone(&refusal);
    let first = std::thread::spawn(move || {
        use_route_settings_for_test(Some(first_settings));
        if let Some(procs) = move_into {
            on_start_for_test(Some(Rc::new(move || {
                if let Err(error) = fs::write(&procs, std::process::id().to_string()) {
                    if error.kind() == std::io::ErrorKind::PermissionDenied {
                        *refusal_for_move.lock().expect("the refusal slot") = Some(format!(
                            "this host refuses writing a member's process number into the scope's cgroup.procs ({error})"
                        ));
                        return;
                    }
                    panic!("move the wrapper: {error}");
                }
            })));
        }
        let _ = take_trace_for_test();
        let output = output_within(
            Command::new("sh").args(["-c", "cat /proc/self/cgroup"]),
            None,
            &bound(Duration::from_secs(60)),
        );
        return (output, take_trace_for_test());
    });
    wait_for_file(&directory.join("pid-1"));
    let first_launcher: String = fs::read_to_string(directory.join("pid-1"))
        .expect("pid")
        .trim()
        .to_string();
    let wrapper_first: String = group_of("self");
    let launcher_first: String = group_of(&first_launcher);

    let second = std::thread::spawn(move || {
        use_route_settings_for_test(Some(settings));
        let _ = take_trace_for_test();
        let output = output_within(
            Command::new("sh").args(["-c", "cat /proc/self/cgroup"]),
            None,
            &bound(Duration::from_secs(60)),
        );
        return (output, take_trace_for_test());
    });
    wait_for_file(&directory.join("pid-2"));
    let second_launcher: String = fs::read_to_string(directory.join("pid-2"))
        .expect("pid")
        .trim()
        .to_string();
    let mut unrelated: Child = Command::new("sleep")
        .arg("600")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("an unrelated child");
    let unrelated_group: String = group_of(&unrelated.id().to_string());
    let wrapper_second: String = group_of("self");
    let launcher_second: String = group_of(&second_launcher);

    fs::write(directory.join("open-2"), "go").expect("let the second launcher go");
    fs::write(directory.join("open-1"), "go").expect("let the first launcher go");
    let (first_result, first_trace) = first.join().expect("first thread");
    let (second_result, second_trace) = second.join().expect("second thread");
    let first_output = first_result.expect("the first run completes");
    let second_output = second_result.expect("the second run completes");
    let unrelated_alive: bool = unrelated.try_wait().expect("asks").is_none();
    let _ = unrelated.kill();
    let _ = unrelated.wait();
    if let Some(reason) = refusal.lock().expect("the refusal slot").take() {
        return Err(reason);
    }
    return Ok(Seen {
        original,
        wrapper_first,
        launcher_first,
        wrapper_second,
        launcher_second,
        unrelated: unrelated_group,
        unrelated_alive,
        first_scope: String::from_utf8_lossy(&first_output.stdout)
            .trim()
            .to_string(),
        second_scope: String::from_utf8_lossy(&second_output.stdout)
            .trim()
            .to_string(),
        first_planned: launched_scope(&first_trace),
        second_planned: launched_scope(&second_trace),
        wrapper_after: group_of("self"),
    });
}

/// Acceptance row "A1,
/// V3 (spawn isolation)" (certification group 2):
/// the actual launch of two bounded runs,
/// each held at the boundary where the manager would put its launcher into a scope,
/// with an unrelated ordinary spawn between them.
/// A launcher is born in the group its spawner has at the spawn,
/// so a launcher held there that is in the wrapper's original group
/// shows that the wrapper was not in another group at the spawn;
/// the wrapper,
/// the unrelated child and both launchers are in that group at the boundary,
/// the two programs then run in separate scopes,
/// and the unrelated child survives both cleanups.
#[test]
fn two_launchers_held_at_the_launch_boundary_and_an_unrelated_spawn_share_the_wrappers_group() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let directory = scratch();

    let seen: Seen =
        at_the_launch_boundary(directory.path(), None).expect("the witness does not move a member");

    assert_eq!(
        seen.wrapper_first, seen.original,
        "the wrapper changed its group at the first launch"
    );
    assert_eq!(
        seen.launcher_first, seen.original,
        "the first launcher was born in another group than the wrapper's"
    );
    assert_eq!(
        seen.unrelated, seen.original,
        "the unrelated child was born in another group than the wrapper's"
    );
    assert_eq!(
        seen.wrapper_second, seen.original,
        "the wrapper changed its group at the second launch"
    );
    assert_eq!(
        seen.launcher_second, seen.original,
        "the second launcher was born in another group than the wrapper's"
    );
    // Each program ran in the scope its own run planned and launched, and in neither the wrapper's group nor the other run's scope; all
    // are compared as the path of their version 2 line (a version 1 line, which this host writes first, is no path).
    let own: String = v2_path_of_cgroup_file(&seen.original);
    let (first, second) = (
        v2_path_of_cgroup_file(&seen.first_scope),
        v2_path_of_cgroup_file(&seen.second_scope),
    );
    assert!(
        first.ends_with(&seen.first_planned) && second.ends_with(&seen.second_planned),
        "{first} / {second} against {} / {}",
        seen.first_planned,
        seen.second_planned
    );
    assert_ne!(
        seen.first_planned, seen.second_planned,
        "the two runs planned one scope"
    );
    assert_ne!(first, second, "the two runs shared a scope");
    assert!(
        first != own && second != own,
        "a program ran in the wrapper's own group: {first} / {second} against {own}"
    );
    assert!(
        seen.unrelated_alive,
        "an unrelated child was stopped by a cleanup"
    );
    assert_eq!(seen.wrapper_after, seen.original);
}

/// The helper process of the control:
/// it is the wrapper,
/// and a regression that moves it into another group right before a launcher is spawned is planted in it.
/// Run on its own it does nothing.
#[test]
#[ignore = "the helper process of a_wrapper_moved_before_the_spawn_puts_the_launcher_in_the_wrong_group_which_the_boundary_test_sees"]
fn moved_wrapper_fixture() {
    let Ok(gates) = std::env::var(FIXTURE_GATES) else {
        return;
    };
    let procs: PathBuf =
        PathBuf::from(std::env::var(FIXTURE_MOVE_INTO).expect("a group to move into"));
    let directory: PathBuf = PathBuf::from(gates);
    let seen: Seen = match at_the_launch_boundary(&directory, Some(procs)) {
        Ok(seen) => seen,
        Err(reason) => {
            fs::write(directory.join("skip-reason"), &reason).expect("write the skip reason");
            return;
        }
    };
    fs::write(
        directory.join("seen"),
        format!(
            "{}\n{}\n{}\n",
            seen.original, seen.launcher_first, seen.wrapper_first
        ),
    )
    .expect("write what was seen");
}

/// Control of the test above (certification group 2):
/// the regression the pass describes,
/// planted,
/// is seen.
/// A wrapper that moves into another group right before it spawns a launcher (and is never restored here,
/// which a spawn-then-restore regression would do afterwards) puts the launcher in that other group,
/// and the launcher held at the boundary shows it;
/// so the equality the test above asserts fails under that regression.
#[test]
fn a_wrapper_moved_before_the_spawn_puts_the_launcher_in_the_wrong_group_which_the_boundary_test_sees()
 {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let holder = start_in_scope(Command::new("sleep").arg("600"));
    let directory = scratch();
    let status = Command::new(std::env::current_exe().expect("this test executable"))
        .args([
            "--ignored",
            "--exact",
            "round_sixteen_tests::moved_wrapper_fixture",
            "--nocapture",
        ])
        .env(FIXTURE_GATES, directory.path())
        .env(
            FIXTURE_MOVE_INTO,
            holder.group.directory().join("cgroup.procs"),
        )
        .status()
        .expect("the helper");

    if let Ok(reason) = fs::read_to_string(directory.path().join("skip-reason")) {
        assert!(!reason.is_empty(), "the helper wrote an empty skip reason");
        crate::test_scratch::skip_or_fail(&reason);
    }
    assert!(status.success(), "the helper failed: {status:?}");
    let seen: String =
        fs::read_to_string(directory.path().join("seen")).expect("what the helper saw");
    let lines: Vec<&str> = seen.lines().collect();
    // The helper writes one version 2 line per group, so a file of any other shape means a group was written as more than its version 2 line.
    assert_eq!(
        lines.len(),
        3,
        "the helper wrote {} lines where it records three groups: {seen:?}",
        lines.len()
    );
    let holder_name: String = holder
        .group
        .directory()
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .to_string();
    assert!(
        lines[1].ends_with(&holder_name) && lines[1] != lines[0],
        "the launcher born after the move was not seen in the holder's group: {seen}"
    );
    assert!(
        lines[2].ends_with(&holder_name),
        "the wrapper was not seen in the holder's group at the boundary: {seen}"
    );
}
//endregion

//region the order of the record and the launch
// What the region covers: the real boundaries of a run's recording and launching, read from the ordered trace of the runner.

/// Acceptance rows "V3,
/// V4" (certification group 2):
/// in a run the record of the containment is written,
/// then made durable (the sync sees the whole record in the file),
/// and only then is the program launched;
/// the launcher line comes after the launch,
/// without a sync,
/// and the end is recorded and synced last.
/// A sync made before the append,
/// followed by an unsynced append,
/// would show as a sync whose file does not hold the record yet.
/// Both containments are run,
/// and the trace says which was attempted.
#[test]
fn the_record_is_written_made_durable_and_only_then_the_program_is_launched() {
    for weaker in [false, true] {
        let plain = scratch();
        if weaker {
            use_route_settings_for_test(Some(RouteSettings {
                cgroup_root: plain.path().to_path_buf(),
                ..RouteSettings::default()
            }));
        } else {
            crate::cgroup_test_support::this_test_needs_a_delegated_scope();
        }
        let root = scratch();
        fs::create_dir_all(root.path().join("package/s/one")).expect("dir");
        fs::write(root.path().join("package/s/one/Cargo.lock"), "lock").expect("lock");
        let transaction = crate::journal::begin(
            root.path(),
            &[crate::crates::LockSnapshot {
                crate_dir: "package/s/one".to_string(),
                source: "lock".to_string(),
            }],
            false,
        )
        .expect("begin");
        let _ = take_trace_for_test();

        output_within(
            &mut Command::new("true"),
            None,
            &bound(Duration::from_secs(30)),
        )
        .expect("runs");
        use_route_settings_for_test(None);
        // The scope's name follows the launch event and the direct child's process id follows the spawned event (both vary per run), and a
        // weaker-path notice comes first and is observed by its own test; the order of the record, its sync, the launch and the spawn is what
        // is compared here.
        let trace: Vec<String> = take_trace_for_test()
            .into_iter()
            .filter(|event| {
                return !event.starts_with("notice ");
            })
            .map(|event| {
                return if event.starts_with("launch scope ") {
                    "launch scope".to_string()
                } else if event.starts_with("spawned ") {
                    "spawned".to_string()
                } else {
                    event
                };
            })
            .collect();

        let kind: &str = if weaker { "pgroup-starting" } else { "scope" };
        let launch: &str = if weaker {
            "launch pgroup"
        } else {
            "launch scope"
        };
        // The spawn of the direct child is traced right after the launch (round 21), before the launcher line or the group record.
        let intended: Vec<String> = vec![
            format!("attempt {kind}"),
            format!("written {kind}"),
            format!("sync {kind} whole=true"),
            format!("synced {kind}"),
            launch.to_string(),
            "spawned".to_string(),
        ];
        assert_eq!(
            trace[..intended.len()],
            intended[..],
            "weaker={weaker}: the order is not record, sync, launch: {trace:?}"
        );
        let rest: Vec<&str> = trace[intended.len()..].iter().map(String::as_str).collect();
        if weaker {
            assert_eq!(
                rest[..4],
                [
                    "attempt pgroup",
                    "written pgroup",
                    "sync pgroup whole=true",
                    "synced pgroup"
                ],
                "weaker: the group record after the launch: {trace:?}"
            );
        } else {
            assert_eq!(
                rest[..2],
                ["attempt launcher", "written launcher"],
                "the launcher line comes after the launch and is not synced: {trace:?}"
            );
            assert!(
                !rest.iter().any(|event| {
                    return event.starts_with("sync launcher");
                }),
                "the launcher line was synced: {trace:?}"
            );
            // The end is recorded only after the authoritative emptiness proof of the stop (fourth certification pass).
            // The stop has two proofs, and which one it gets is decided by how soon systemd removes the ended scope: the
            // scope is still there and the kernel says it holds nothing, or the scope is gone and its absence is verified
            // (`control_group_stop.rs`).
            // Both say that nothing of the run is left, so either is accepted, and nothing else is.
            assert!(
                matches!(rest[2], "scope proved empty" | "scope proved absent"),
                "no proof that nothing of the run is left came before the end was recorded: {trace:?}"
            );
            assert_eq!(
                rest[3..],
                [
                    "attempt settled",
                    "written settled",
                    "sync settled whole=true",
                    "synced settled"
                ],
                "the end is recorded and synced last, after the proof: {trace:?}"
            );
        }
        drop(transaction);
    }
}
//endregion

//region the listing helper
// What the region covers: the shared helper that lists the journals of a workspace fails closed (certification group 3).

/// The helper that lists the journals reads a missing journal directory as no journals and stops on every other failure,
/// so that an unreadable journal parent cannot make "every journal is gone" pass.
#[test]
fn the_journal_listing_helper_stops_on_an_unreadable_directory_and_reads_only_absence_as_empty() {
    let root = scratch();
    assert!(
        crate::journal_support::journal_dirs(root.path()).is_empty(),
        "an absent journal directory is no journals"
    );
    let journals: PathBuf = root.path().join(crate::journal::JOURNAL_DIR);
    fs::create_dir_all(journals.join("one")).expect("a journal");
    assert_eq!(crate::journal_support::journal_dirs(root.path()).len(), 1);
    fs::set_permissions(&journals, fs::Permissions::from_mode(0o000))
        .expect("make the journals unreadable");
    if fs::read_dir(&journals).is_ok() {
        fs::set_permissions(&journals, fs::Permissions::from_mode(0o755)).expect("restore");
        eprintln!(
            "SKIPPED: this user reads a directory without permission, so the schedule cannot be made"
        );
        return;
    }
    let outcome = std::panic::catch_unwind(|| {
        return crate::journal_support::journal_dirs(root.path());
    });
    fs::set_permissions(&journals, fs::Permissions::from_mode(0o755)).expect("restore");
    assert!(
        outcome.is_err(),
        "an unreadable journal directory was read as an empty listing"
    );
}
//endregion

//region reaping of the direct child
// What the region covers: the direct child is reaped, observed by a checked wait (certification group 1, A1).

/// Acceptance row A1 (certification group 1):
/// after an ordinary return and after a timeout,
/// the program the wrapper started (the direct child,
/// which publishes its own process id) can no longer be waited for:
/// a checked `waitpid` gives `ECHILD`.
/// The run used a delegated scope (its journal records one).
#[test]
fn the_direct_child_is_reaped_after_a_normal_return_and_after_a_timeout() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    for at_the_bound in [false, true] {
        let root = scratch();
        fs::create_dir_all(root.path().join("package/s/one")).expect("dir");
        fs::write(root.path().join("package/s/one/Cargo.lock"), "lock").expect("lock");
        let transaction = crate::journal::begin(
            root.path(),
            &[crate::crates::LockSnapshot {
                crate_dir: "package/s/one".to_string(),
                source: "lock".to_string(),
            }],
            false,
        )
        .expect("begin");
        let journal: PathBuf = crate::journal_support::journal_dirs(root.path())
            .into_iter()
            .next()
            .expect("a journal");
        let direct: PathBuf = root.path().join("direct");
        let script: String = format!(
            "echo $$ > {file}.part; mv {file}.part {file}; {finish}",
            file = direct.display(),
            finish = if at_the_bound {
                "exec sleep 600"
            } else {
                "echo done"
            }
        );

        // What: `run_until_the_payload_started` runs the closure `|limit| { ... }` with the first bound, and again with a
        // doubled bound for as long as the closure `started` answers no.
        // Why: the bound counts from the start of the run, so on a slow computer 3 s can end before the program has run its
        // first line, and then there is no program to ask about.
        // Gotcha: `&|| ...` and `&mut |limit| ...` are closures lent to the helper, the second one allowed to change things.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [[result, events]] = runUntilThePayloadStarted(3000, () => {}, () => existsSync(direct), limit => run(limit))
        // ```
        let ((result, events), _limit, _judged) = run_until_the_payload_started(
            Duration::from_secs(if at_the_bound { 3 } else { 30 }),
            // An attempt whose program did not start published nothing, so there is nothing to clear before the next one.
            &|| {},
            &|| {
                return direct.exists();
            },
            &mut |limit| {
                // Only the judged attempt's own events are kept.
                let _ = take_trace_for_test();
                let result = output_within(
                    Command::new("sh").args(["-c", &script]),
                    None,
                    &bound(limit),
                );
                return (result, take_trace_for_test());
            },
        );

        crate::cgroup_test_support::assert_scope_record(
            &journal.join("groups").display().to_string(),
        );
        if at_the_bound {
            assert!(
                matches!(result, Err(RunError::TimedOut { .. })),
                "{result:?}"
            );
        } else {
            result.expect("runs");
        }
        crate::contain_counterexample_tests::assert_spawned_child_is_the_program_and_reaped(
            read_pid(&direct),
            &events,
            if at_the_bound {
                "at the bound"
            } else {
                "after a normal return"
            },
        );
        drop(transaction);
    }
}
//endregion

//region recovery and admission (V2, certification group 1)
// What the region covers: schedules where the blocking cause must be the one the test claims.

/// The crate root the journals of this region snapshot.
const CRATE_DIR: &str = "package/s/one";

/// A snapshot of the lockfile of the case.
fn snapshot(source: &str) -> crate::crates::LockSnapshot {
    return crate::crates::LockSnapshot {
        crate_dir: CRATE_DIR.to_string(),
        source: source.to_string(),
    };
}

/// A disposable repository whose crate root holds the output of a killed run.
fn repository() -> tempfile::TempDir {
    let root = scratch();
    fs::create_dir_all(root.path().join(CRATE_DIR)).expect("dir");
    fs::write(
        root.path().join(CRATE_DIR).join("Cargo.lock"),
        "unchecked output of the killed run",
    )
    .expect("lock");
    return root;
}

/// A judge that refuses the live lockfile,
/// so that a recovery that goes ahead restores the snapshot.
fn refusing(
    _before: &[crate::crates::LockSnapshot],
    _live: &[crate::crates::LockSnapshot],
) -> Vec<String> {
    return vec!["dep@1.0.1 refused".to_string()];
}

/// The text of the live lockfile.
fn live_lock(root: &Path) -> String {
    return fs::read_to_string(root.join(CRATE_DIR).join("Cargo.lock")).expect("lock");
}

/// Acceptance row "V2,
/// amended c" (certification group 1):
/// a journal whose only containment record is malformed is a possible survivor:
/// the recovery keeps it and the lockfile and says that the record is not understood.
/// An implementation that ignored malformed lines would recover it (nothing else in the journal blocks),
/// so the cause of the refusal is the malformed record;
/// the control is the acknowledgement,
/// after which the same recovery settles the journal.
#[test]
fn a_journal_whose_only_record_is_malformed_is_kept_with_its_diagnostic_until_it_is_acknowledged() {
    let root = repository();
    let journal: PathBuf = crate::journal_support::plant(root.path(), &[snapshot("original")], &[]);
    fs::write(journal.join("groups"), "not a number\n").expect("write a malformed record");

    let messages: Vec<String> = crate::journal::recover(root.path(), &refusing);

    assert_eq!(
        live_lock(root.path()),
        "unchecked output of the killed run",
        "a journal with a malformed record was recovered: {messages:?}"
    );
    assert_eq!(
        crate::journal_support::journal_dirs(root.path()).len(),
        1,
        "the journal was not kept"
    );
    assert!(
        messages.iter().any(|message| {
            return message.contains("not understood")
                && message.contains("cargo-shadow acknowledge");
        }),
        "the diagnostic of the malformed record is missing: {messages:?}"
    );
    crate::acknowledge::acknowledge(&journal).expect("acknowledges");
    let after: Vec<String> = crate::journal::recover(root.path(), &refusing);
    assert_eq!(
        live_lock(root.path()),
        "original",
        "the control: the acknowledged journal was not settled: {after:?}"
    );
    assert!(crate::journal_support::journal_dirs(root.path()).is_empty());
}

/// A scope with a live descendant and a journal that records it with a resolved lifecycle (the scope and its settled end),
/// so the member is the only thing that can block.
fn journal_with_a_scope_that_has_a_member(
    root: &Path
) -> (crate::cgroup_test_support::TestScope, PathBuf) {
    let scope = start_in_scope(Command::new("sleep").arg("600"));
    let journal: PathBuf = crate::journal_support::plant(root, &[snapshot("first")], &[]);
    fs::write(
        journal.join("groups"),
        format!(
            "{}\nsettled {}\n",
            scope.group.record(),
            scope.group.directory().display()
        ),
    )
    .expect("record the scope");
    assert!(
        scope.group.members().is_ok_and(|found| {
            return !found.is_empty();
        }),
        "the scope has no member, so the schedule is not made"
    );
    return (scope, journal);
}

/// Stops a scope and waits until it is gone.
fn end_scope(scope: &crate::cgroup_test_support::TestScope) {
    let _ = scope.group.stop(Duration::from_secs(10));
    let directory: PathBuf = scope.group.directory().to_path_buf();
    wait_until("the scope to be collected", &|| {
        return !directory.exists();
    });
}

/// Acceptance row "V2,
/// amended c" (certification group 1):
/// a positively observed member of one journal's scope stops the recovery of another journal.
/// The scope's lifecycle is resolved (its end is recorded),
/// so nothing but the live member blocks;
/// once the member is gone the same recovery settles both journals,
/// which is the control that no other uncertainty was blocking.
#[test]
fn a_member_in_the_scope_of_one_journal_stops_the_recovery_of_another_until_it_ends() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository();
    // The other journal is planted first: planting begins a transaction, which a journal with a live member would refuse.
    let _other = crate::journal_support::plant(root.path(), &[snapshot("second")], &[]);
    let (scope, _journal) = journal_with_a_scope_that_has_a_member(root.path());

    let before_journals: Vec<PathBuf> = crate::journal_support::journal_dirs(root.path());
    let blocked: Vec<String> = crate::journal::recover(root.path(), &refusing);
    let kept: String = live_lock(root.path());
    // Both journals stay while the member lives (certification, third pass): checked before the scope ends and the control runs, so
    // a recovery that deleted them while refusing could not pass through the control's empty listing.
    let retained: Vec<PathBuf> = crate::journal_support::journal_dirs(root.path());
    end_scope(&scope);
    let after: Vec<String> = crate::journal::recover(root.path(), &refusing);
    assert_eq!(before_journals.len(), 2, "the case needs two journals");
    assert_eq!(
        retained, before_journals,
        "the blocked recovery removed or changed a journal: {blocked:?}"
    );

    assert_eq!(
        kept, "unchecked output of the killed run",
        "a live member did not stop the recovery: {blocked:?}"
    );
    assert!(
        blocked.iter().any(|message| {
            return message.contains("still running");
        }),
        "the refusal does not name the member: {blocked:?}"
    );
    assert!(
        crate::journal_support::journal_dirs(root.path()).is_empty(),
        "the control: with the member gone the journals were not settled: {after:?}"
    );
}

/// Acceptance row "V2,
/// amended c" (certification group 1):
/// a new transaction does not start while a journal's scope has a member,
/// and starts once it is gone (the control).
#[test]
fn a_new_transaction_does_not_start_beside_a_scope_with_a_member_until_it_ends() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository();
    let (scope, journal) = journal_with_a_scope_that_has_a_member(root.path());
    let journals_before: Vec<PathBuf> = crate::journal_support::journal_dirs(root.path());
    let record_before: String = fs::read_to_string(journal.join("groups")).expect("the record");
    let snapshot_before: String = fs::read_to_string(journal.join("0.lock")).expect("the snapshot");

    let refused = crate::journal::begin(root.path(), &[snapshot("second")], false);
    // While the member is alive, the refused admission changed nothing and a second attempt is refused again: a first refusal
    // that deleted the blocking journal would otherwise let the control below succeed for the wrong reason (sixth pass, group 11).
    let retained: Vec<PathBuf> = crate::journal_support::journal_dirs(root.path());
    let record_after: String = fs::read_to_string(journal.join("groups")).expect("the record");
    let snapshot_after: String = fs::read_to_string(journal.join("0.lock")).expect("the snapshot");
    let refused_again = crate::journal::begin(root.path(), &[snapshot("second")], false);
    end_scope(&scope);
    let started = crate::journal::begin(root.path(), &[snapshot("second")], false);

    assert!(
        refused.as_ref().is_err_and(|error| {
            return error.to_string().contains("still running");
        }),
        "a transaction started beside a live member, or the refusal does not name it: {:?}",
        refused.as_ref().err()
    );
    assert_eq!(
        retained, journals_before,
        "the refused admission removed or changed a journal"
    );
    assert_eq!(
        record_after, record_before,
        "the refused admission changed the blocking record"
    );
    assert_eq!(
        snapshot_after, snapshot_before,
        "the refused admission changed the blocking snapshot"
    );
    assert!(
        refused_again.as_ref().is_err_and(|error| {
            return error.to_string().contains("still running");
        }),
        "the second admission beside the same live member was not refused: {:?}",
        refused_again.as_ref().err()
    );
    assert!(
        started.is_ok(),
        "the control: with the member gone the transaction was still refused: {:?}",
        started.err()
    );
}
//endregion

//region deadlines of the scope (V6, certification group 1)
// What the region covers: a stalled scope startup and an unsuccessful shutdown, at their real boundaries, with elapsed-time bounds.

/// What:
/// The launcher held at its gate,
/// as the test saw it between the start of the run and the run's first wait.
/// Why:
/// The test judges the end of the run against these moments and not against the start of the call,
/// so what the computer does before the launcher runs (finding the route,
/// saving the record,
/// starting a shell) is not counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldLauncher = { pid: number; hookEntered: number; hookLeft: number; died: Promise<number> };
/// ```
struct HeldLauncher {
    /// The process number the launcher published.
    pid: i32,
    /// When the startup hook was entered.
    /// The run fixed its deadline before this moment.
    hook_entered: Instant,
    /// When the startup hook returned and the run could go on to wait.
    hook_left: Instant,
    /// The thread that waits for the launcher to end and answers when it did.
    /// `JoinHandle<Instant>` is a thread whose answer is a moment of the steady clock (`Instant`,
    /// not the wall clock `SystemTime`,
    /// which can be set back).
    died: JoinHandle<Instant>,
}

/// What:
/// Holds the run at its startup until the launcher has published its process number,
/// then starts a thread that notes the moment the launcher ends.
/// Why:
/// The bound of a run counts from its start,
/// so on a slow computer it can end before the launcher has run its first line,
/// and the run then stops a launcher that never reached the gate.
/// Waiting here for the launcher itself makes the test stall the startup it means to stall,
/// however slow the computer is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdUntilTheLauncherIsAtItsGate(pidFile: string): HeldLauncher
/// ```
fn hold_until_the_launcher_is_at_its_gate(pid_file: &Path) -> HeldLauncher {
    // What: `Instant::now()` reads the steady clock.
    // Why: the run's deadline is earlier than this moment plus the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookEntered = performance.now()
    // ```
    let hook_entered: Instant = Instant::now();
    wait_for_file(pid_file);
    let pid: i32 = read_pid(pid_file);
    // What: `Pid::from_raw` answers `Some(pid)` or `None` for zero, and `open_pidfd` answers a file descriptor that stands
    // for that one process, or `None`.
    // `.and_then(...)` passes the first answer on only if there is one, and `.expect(...)` ends the test where there is none.
    // Why: a descriptor cannot come to mean another process when the number is used again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watch = openPidfd(pid)!
    // ```
    let watch = Pid::from_raw(pid)
        .and_then(open_pidfd)
        .expect("a descriptor of the held launcher");
    // What: `std::thread::spawn(move || { ... })` runs the closure beside this one, and `move` gives it the descriptor to keep.
    // `wait_for_exit(Some(&watch), ...)` sleeps until the process of the descriptor has ended; `&` only lends the descriptor.
    // Why: the moment of the end is noted while the run is still doing its own work, before the run can return.
    // The wait is given longer than the launcher's own patience, so a run that never stops the launcher is still answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const died = waitForExit(watch, gatePatience() * 2).then(() => performance.now())
    // ```
    let died: JoinHandle<Instant> = std::thread::spawn(move || {
        wait_for_exit(Some(&watch), gate_patience() * 2);
        return Instant::now();
    });
    return HeldLauncher {
        pid,
        hook_entered,
        hook_left: Instant::now(),
        died,
    };
}

/// Acceptance row V6 (certification group 1):
/// a scope startup that stalls before the payload runs is bounded.
/// The launcher (the stand-in for `systemd-run` that the manager would answer) is held at its gate and never released,
/// so the program never runs;
/// the run ends at its bound with `TimedOut`,
/// the payload never started,
/// the direct child (the held launcher) was reaped,
/// and quiescence was shown (nothing could have started),
/// so the transaction reports no writers that may remain.
#[test]
fn a_scope_startup_that_stalls_before_the_payload_ends_at_the_bound() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let directory = scratch();
    let root = scratch();
    fs::create_dir_all(root.path().join("package/s/one")).expect("dir");
    fs::write(root.path().join("package/s/one/Cargo.lock"), "lock").expect("lock");
    let transaction = crate::journal::begin(
        root.path(),
        &[crate::crates::LockSnapshot {
            crate_dir: "package/s/one".to_string(),
            source: "lock".to_string(),
        }],
        false,
    )
    .expect("begin");
    let journal: PathBuf = crate::journal_support::journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    use_route_settings_for_test(Some(RouteSettings {
        systemd_run: gated_systemd_run(directory.path()).display().to_string(),
        ..RouteSettings::default()
    }));
    let marker: PathBuf = directory.path().join("payload-ran");
    let limit: Duration = Duration::from_secs(2);
    // What: `Rc<RefCell<Option<HeldLauncher>>>` is a box two owners share (`Rc`, not the thread-safe `Arc`: the hook runs
    // on this thread), whose content can be replaced (`RefCell`), and which starts out empty (`None`).
    // `Rc::clone` makes the second owner of the same box and copies nothing.
    // Why: the hook puts what it saw into the box and the test reads it after the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen: { current?: HeldLauncher } = {}
    // ```
    let seen: Rc<RefCell<Option<HeldLauncher>>> = Rc::new(RefCell::new(None));
    let seen_by_the_hook: Rc<RefCell<Option<HeldLauncher>>> = Rc::clone(&seen);
    let pid_file: PathBuf = directory.path().join("pid-1");
    // What: `on_startup_for_test` takes a closure the runner calls on this thread, once the launcher is spawned and before
    // the run waits for it; answering `false` lets the run go on.
    // `*... .borrow_mut() = Some(...)` writes into the shared box.
    // Why: the run is held until the launcher stands at its gate, so the stall does not depend on the computer's speed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onStartupForTest(() => { seen.current = holdUntilTheLauncherIsAtItsGate(pidFile); return false })
    // ```
    on_startup_for_test(Some(Rc::new(move || {
        *seen_by_the_hook.borrow_mut() = Some(hold_until_the_launcher_is_at_its_gate(&pid_file));
        return false;
    })));
    let started: Instant = Instant::now();

    let _ = take_trace_for_test();
    let result = output_within(
        Command::new("sh").args(["-c", &format!(": > {}", marker.display())]),
        None,
        &bound(limit),
    );
    let events: Vec<String> = take_trace_for_test();
    let elapsed: Duration = started.elapsed();
    on_startup_for_test(None);
    use_route_settings_for_test(None);

    // What: `.take()` moves what is in the box out of it and leaves `None`; `.expect(...)` ends the test if there was nothing.
    // Why: the run called the hook, so the startup was held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launcher = seen.current!
    // ```
    let launcher: HeldLauncher = seen
        .borrow_mut()
        .take()
        .expect("the run never reached its startup, so the startup was not held");
    assert!(
        matches!(result, Err(RunError::TimedOut { .. })),
        "a stalled startup did not end as a timeout: {result:?}"
    );
    assert!(
        elapsed >= limit,
        "the run returned after {elapsed:?}: before its bound of {limit:?}"
    );
    // The end of the launcher is the run acting on its bound. It is the later of the deadline (fixed before the hook was
    // entered) and the hook's return, plus nothing but a wake and a kill: no file is saved and the service manager is not
    // asked in between. The margin is the one the program gives a stop, so a run that waits for something else than its
    // bound (the launcher giving up its gate, a longer deadline) is seen.
    // What: `.join()` waits for the watching thread and hands over its moment.
    // Why: that moment is what the run is judged by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const died = await launcher.died
    // ```
    let died: Instant = launcher.died.join().expect("the watching thread");
    let due: Instant = (launcher.hook_entered + limit).max(launcher.hook_left);
    assert!(
        died < due + QUIESCE_BOUND,
        "the launcher ended {:?} after the run was due to stop it at its bound of {limit:?}",
        died.saturating_duration_since(due)
    );
    assert!(
        !marker.exists(),
        "the payload ran although its startup was held"
    );
    crate::contain_counterexample_tests::assert_spawned_child_is_the_program_and_reaped(
        launcher.pid,
        &events,
        "a stalled startup",
    );
    assert!(
        !transaction.writers_may_remain(),
        "nothing could have started, yet the scope reports writers that may remain"
    );
    crate::cgroup_test_support::assert_scope_record(&journal.join("groups").display().to_string());
}

/// What:
/// Reads how long the stop says it waited from a refusal that holds `waited 5.0001s for the kernel`.
/// Why:
/// The stop measures this from its own start,
/// so nothing the run did before the stop is in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStatedWait(refusal: string): number
/// ```
fn the_stated_wait(refusal: &str) -> Duration {
    // What: `.split_once("waited ")` cuts the text at the first such word and answers `Some((before, after))` or `None`;
    // `.and_then` goes on only in the first case and cuts the rest at `s for`, the end of a duration written in seconds.
    // `|(_, after)|` is a closure that names only the second half.
    // Why: a wait of at least a second is written as `<number>s`, and a shorter one fails to read here, which is right for a
    // stop that has to have waited its whole bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(/waited ([0-9.]+)s for/.exec(refusal)![1])
    // ```
    let seconds: f64 = refusal
        .split_once("waited ")
        .and_then(|(_, after)| {
            return after.split_once("s for");
        })
        .and_then(|(number, _)| {
            return number.parse::<f64>().ok();
        })
        .unwrap_or_else(|| {
            panic!("the refusal does not state how long the stop waited: {refusal}");
        });
    return Duration::from_secs_f64(seconds);
}

/// Acceptance row V6 (certification group 1):
/// an unsuccessful shutdown has a deadline and produces uncertainty.
/// A member survives the stop (which runs its real loop and sends it neither `cgroup.kill` nor a signal),
/// the writer is ready before the stop,
/// and the run returns `NotQuiescent` only once the quiescence bound has passed,
/// and not much later;
/// the scope reports that writers may remain and the journal is retained.
#[test]
fn an_unsuccessful_shutdown_returns_not_quiescent_at_the_quiescence_bound() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = scratch();
    fs::create_dir_all(root.path().join("package/s/one")).expect("dir");
    fs::write(root.path().join("package/s/one/Cargo.lock"), "lock").expect("lock");
    let transaction = crate::journal::begin(
        root.path(),
        &[crate::crates::LockSnapshot {
            crate_dir: "package/s/one".to_string(),
            source: "lock".to_string(),
        }],
        false,
    )
    .expect("begin");
    let journal: PathBuf = crate::journal_support::journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    let ready: PathBuf = root.path().join("writer-ready");
    let script: String = format!(
        "setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & n=0; while [ ! -e {ready} ] && [ $n -lt {looks} ]; do sleep 0.02; n=$((n+1)); done; exit 0",
        ready = ready.display(),
        // The writer makes the gate; where it fails to, the loop gives up instead of polling for ever (issue 6576).
        looks = crate::cgroup_test_support::gate_looks(Duration::from_millis(20))
    );
    // The member has to stay alive for the stop to meet it: the stop's `cgroup.kill` is left out, not only its answer changed.
    // A member that the kill did end empties the scope, and systemd may remove an empty scope before the stop has read it;
    // the stop then finds it gone and answers that nothing is left, so how fast the computer is would decide the outcome.
    crate::failpoints::arm(crate::failpoints::Point::ContainmentUnkillableMember);
    let started = std::time::Instant::now();

    let result = output_within(
        Command::new("sh").args(["-c", &script]),
        None,
        &bound(Duration::from_secs(60)),
    );
    let elapsed: Duration = started.elapsed();

    let groups: String = journal.join("groups").display().to_string();
    let scope: PathBuf = crate::cgroup_test_support::scope_directory_of(&groups);
    let _ = fs::write(scope.join("cgroup.kill"), "1");
    assert!(
        !crate::failpoints::fires(crate::failpoints::Point::ContainmentUnkillableMember),
        "the surviving member was never reached"
    );
    assert!(
        ready.exists(),
        "the writer was not ready before the shutdown"
    );
    assert!(
        matches!(result, Err(RunError::NotQuiescent { .. })),
        "{result:?}"
    );
    assert!(
        elapsed >= QUIESCE_BOUND,
        "the shutdown returned after {elapsed:?}, before its bound of {QUIESCE_BOUND:?}"
    );
    // "Not much later" is judged by the wait the refusal itself states, which is the stop's own: the time the run took also
    // holds the start of the scope and the saving of records, which take as long as the computer makes them take.
    let waited: Duration = the_stated_wait(&format!("{result:?}"));
    assert!(
        waited >= QUIESCE_BOUND && waited < QUIESCE_BOUND * 2,
        "the stop waited {waited:?}, not until its bound of {QUIESCE_BOUND:?}"
    );
    assert!(
        transaction.writers_may_remain(),
        "the scope was not told that writers may remain"
    );
    assert!(
        journal.exists() && !journal.to_string_lossy().ends_with(".done"),
        "the journal was not retained"
    );
    wait_until("the scope's end", &|| {
        return !scope.exists()
            || fs::read_to_string(scope.join("cgroup.events")).is_ok_and(|text| {
                return text.contains("populated 0");
            });
    });
}
//endregion

//region the finish of an active recovery (V5, certification group 3)
// What the region covers: a recovery that restores the files finishes with the same mandatory phases as a transaction.

/// The journals of a workspace in the order they are named:
/// whether each is a completed (`.done`) one.
fn journal_states(root: &Path) -> Vec<bool> {
    return crate::journal_support::journal_dirs(root)
        .iter()
        .map(|journal| {
            return journal.to_string_lossy().ends_with(".done");
        })
        .collect();
}

/// Acceptance row V5 (certification group 3):
/// an active recovery that restores the files finishes with its own mandatory phases,
/// and each failure of one is visible and leaves a state the next recovery completes:
/// the output barrier fails (the journal stays active,
/// no marker),
/// the completion rename fails (the journal stays active),
/// the sync of the marker's directory fails (the marker is published,
/// the journal is `.done` and a later recovery only removes it),
/// and the removal after the marker fails (the cleanup-only case:
/// `.done` stays and is removed later).
/// Each fault must have been consumed,
/// the restored lockfile is the snapshot in every case,
/// and the later recovery completes the journal and judges nothing again.
#[test]
fn an_active_recovery_finishes_with_its_own_mandatory_phases_and_tells_cleanup_apart() {
    use crate::failpoints::{
        Point,
        arm,
    };
    // (fault, journal is `.done` after the failed recovery)
    // (fault, journal is `.done` after the failed recovery, the failure is a mandatory phase that stops the caller)
    for (fault, done_afterwards, mandatory) in [
        (Point::RecoverDurability, false, true),
        (Point::CompletionRename, false, true),
        (Point::CompletionSync, true, true),
        (Point::FinishCleanup, true, false),
    ] {
        let root = repository();
        let _journal = crate::journal_support::plant(root.path(), &[snapshot("original")], &[]);
        arm(fault);

        let report = crate::journal::recover_report(root.path(), &refusing);
        assert_eq!(
            report.mandatory_failure, mandatory,
            "{fault:?}: the report does not tell a mandatory phase from the cleanup: {:?}",
            report.messages
        );
        let failed: Vec<String> = report.messages;

        assert!(
            !crate::failpoints::fires(fault),
            "{fault:?}: the fault was never reached"
        );
        assert_eq!(
            live_lock(root.path()),
            "original",
            "{fault:?}: the files were not restored before the finish: {failed:?}"
        );
        assert!(
            failed.iter().any(|message| {
                return message.contains("journal was kept")
                    || message.contains("could not be removed")
                    || message.contains("tried again");
            }),
            "{fault:?}: the failure of the finish is not reported: {failed:?}"
        );
        assert_eq!(
            journal_states(root.path()),
            vec![done_afterwards],
            "{fault:?}: the journal is not in the state that this failure leaves: {failed:?}"
        );

        let judged: std::cell::Cell<u32> = std::cell::Cell::new(0);
        let later: Vec<String> = crate::journal::recover(
            root.path(),
            &|before: &[crate::crates::LockSnapshot], live: &[crate::crates::LockSnapshot]| {
                judged.set(judged.get() + 1);
                return refusing(before, live);
            },
        );
        assert!(
            journal_states(root.path()).is_empty(),
            "{fault:?}: the later recovery did not complete the journal: {later:?}"
        );
        assert_eq!(live_lock(root.path()), "original");
        if done_afterwards {
            assert_eq!(
                judged.get(),
                0,
                "{fault:?}: a journal that was already marked done was judged again"
            );
        }
    }
}
//endregion

//region the weaker path (certification group 3)
// What the region covers: the capability classes that were not exercised, recovery with one of two journals acknowledged.

/// What:
/// `fn a_manager_naming_the_root_group() -> std::path::PathBuf` writes a program that answers the question about the
/// slice with the root control group `/`,
/// and answers its path.
/// Why:
/// On this host's cgroup namespace root the hierarchy has no `cgroup.kill`,
/// so it tells the discovery's `cgroup.kill` check from its other refusals;
/// inside a container whose cgroup namespace root is a non-root cgroup of the host,
/// that root has `cgroup.kill` and the answer is refused by its name instead,
/// as the discovery's own check of that group requires.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aManagerNamingTheRootGroup(): string
/// ```
fn a_manager_naming_the_root_group() -> std::path::PathBuf {
    // What: `KEPT_DIRECTORY` holds the directory this program is written into for the rest of the process.
    // Why: the program is named by a `RouteSettings` that a run reads after this call returns, so the directory the
    //  program lives in must outlive the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keptDirectory = scratch()
    // ```
    static KEPT_DIRECTORY: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    let directory: &tempfile::TempDir = KEPT_DIRECTORY.get_or_init(|| {
        return scratch();
    });
    let program: std::path::PathBuf = directory.path().join("a-manager-naming-the-root-group");
    let text: String = "#!/bin/sh\nprintf 'ControlGroup=/\\nJob=\\n'\nexit 0\n".to_string();
    std::fs::write(&program, text).expect("write the stand-in manager");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("make the stand-in manager executable");
    return program;
}

/// A stand-in for `systemd-run` that the manager refuses:
/// it says so and exits,
/// and never runs the program.
fn refusing_systemd_run(directory: &Path) -> PathBuf {
    let script: PathBuf = directory.join("refusing-systemd-run");
    // It leaves a sentinel file when it runs, so a test sees that the refusal came from this stand-in and not from an earlier failure.
    fs::write(&script, format!("#!/bin/sh\n: > '{}'\necho 'Failed to start transient scope unit: delegation refused' >&2\nexit 1\n", directory.join("refusal-ran").display())).expect("write the stand-in");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return script;
}

/// Acceptance row "Weaker path" (certification group 3),
/// the capability classes the other tests omit:
/// a manager group whose directory has no `cgroup.kill` (or,
/// where a container's cgroup namespace root has one,
/// a root group that names no slice) is refused and the run takes the weaker path with its record before the start;
/// and a scope that the manager refuses to start (an actual delegation failure,
/// after discovery succeeded) is not the weaker path and not a program that ran:
/// the program does not run,
/// the run's end is recorded (nothing could have started),
/// and a recovery then needs no acknowledgement.
#[test]
fn a_directory_without_a_kill_file_takes_the_weaker_path_and_a_refused_scope_runs_nothing() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    // No cgroup.kill: discovery names it.
    let no_kill: RouteSettings = RouteSettings {
        systemctl: a_manager_naming_the_root_group().display().to_string(),
        ..RouteSettings::default()
    };
    let refused = crate::control_group::detect_route(&no_kill)
        .expect_err("the root group has no cgroup.kill or names no slice");
    let reason: String = refused.to_string();
    assert!(
        reason.contains("cgroup.kill") || reason.contains("another unit's"),
        "the root group was refused for neither a missing cgroup.kill nor a name that is no slice: {reason}"
    );

    let root = repository();
    let transaction =
        crate::journal::begin(root.path(), &[snapshot("original")], false).expect("begin");
    let journal: PathBuf = crate::journal_support::journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    use_route_settings_for_test(Some(no_kill));
    let weaker = output_within(
        &mut Command::new("true"),
        None,
        &bound(Duration::from_secs(30)),
    );
    use_route_settings_for_test(None);
    weaker.expect("runs in a process group");
    let record: String = fs::read_to_string(journal.join("groups")).expect("the record");
    assert!(
        record.starts_with("pgroup starting\npgroup "),
        "the manager group without cgroup.kill or with a root name did not take the weaker path: {record:?}"
    );
    drop(transaction);

    // A scope that the manager refuses.
    let other = repository();
    let directory = scratch();
    let second =
        crate::journal::begin(other.path(), &[snapshot("original")], false).expect("begin");
    let second_journal: PathBuf = crate::journal_support::journal_dirs(other.path())
        .into_iter()
        .next()
        .expect("a journal");
    use_route_settings_for_test(Some(RouteSettings {
        systemd_run: refusing_systemd_run(directory.path()).display().to_string(),
        ..RouteSettings::default()
    }));
    let marker: PathBuf = directory.path().join("payload-ran");
    let _ = take_trace_for_test();
    let result = output_within(
        Command::new("sh").args(["-c", &format!(": > {}", marker.display())]),
        None,
        &bound(Duration::from_secs(30)),
    );
    use_route_settings_for_test(None);
    let trace: Vec<String> = take_trace_for_test();
    drop(second);

    assert!(
        directory.path().join("refusal-ran").exists(),
        "the refusing stand-in never ran, so the failure was not the manager's refusal"
    );
    assert!(
        !marker.exists(),
        "the program ran although the manager refused its scope"
    );
    assert!(
        result.as_ref().is_ok_and(|output| {
            return !output.status.success();
        }) || result.as_ref().is_err_and(|error| {
            return !matches!(
                error,
                RunError::NotQuiescent { .. } | RunError::TimedOut { .. }
            );
        }),
        "a refused scope was read as a successful run or as an uncertain one: {result:?}"
    );
    assert_eq!(
        trace[..2],
        ["attempt scope", "written scope"],
        "the run did not record a scope before the refusal: {trace:?}"
    );
    let groups: String = fs::read_to_string(second_journal.join("groups")).expect("the record");
    assert!(
        groups.lines().any(|line| {
            return line.starts_with("settled ");
        }),
        "the run's end was not recorded: {groups:?}"
    );
    let messages: Vec<String> = crate::journal::recover(other.path(), &refusing);
    assert!(
        crate::journal_support::journal_dirs(other.path()).is_empty(),
        "a refused scope needed an acknowledgement: {messages:?}"
    );
}

/// Acceptance row "Weaker path" (certification group 3):
/// recovery,
/// not only admission,
/// with two journals of the weaker path of which one is acknowledged:
/// the recovery restores nothing while the other blocks,
/// and settles both once the other is acknowledged too.
#[test]
fn recovery_with_one_of_two_weaker_path_journals_acknowledged_restores_nothing_until_both_are() {
    let root = repository();
    let first: PathBuf = crate::journal_support::plant(root.path(), &[snapshot("original")], &[]);
    let second: PathBuf = crate::journal_support::plant(root.path(), &[snapshot("original")], &[]);
    fs::write(first.join("groups"), "pgroup starting\n").expect("record");
    fs::write(second.join("groups"), "pgroup starting\n").expect("record");
    crate::acknowledge::acknowledge(&first).expect("acknowledges the first");

    let blocked: Vec<String> = crate::journal::recover(root.path(), &refusing);

    assert_eq!(
        live_lock(root.path()),
        "unchecked output of the killed run",
        "a recovery restored files while an unacknowledged weaker-path journal stood: {blocked:?}"
    );
    assert_eq!(
        crate::journal_support::journal_dirs(root.path()).len(),
        2,
        "a journal was removed: {blocked:?}"
    );
    assert!(
        blocked.iter().any(|message| {
            return message.contains(&second.display().to_string())
                && message.contains("cargo-shadow acknowledge");
        }),
        "the refusal does not name the unacknowledged journal: {blocked:?}"
    );
    crate::acknowledge::acknowledge(&second).expect("acknowledges the second");
    let settled: Vec<String> = crate::journal::recover(root.path(), &refusing);
    assert_eq!(
        live_lock(root.path()),
        "original",
        "the control: with both acknowledged the recovery did not restore: {settled:?}"
    );
    assert!(
        crate::journal_support::journal_dirs(root.path()).is_empty(),
        "{settled:?}"
    );
}
//endregion
