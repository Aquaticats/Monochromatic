//! What:
//! Round 9 tests:
//! the pending launcher (8a F1),
//! the bounds on discovery and the internal locks (8a F2,
//! F3),
//! the strict and durable acknowledgement (8a F4),
//! the unknown inventory (8a K1),
//! and the boot identity of the contract (assumption c).
//! Why:
//! The reviews of round 8 named schedules inside existing rows of the acceptance list;
//! each test here is one of them,
//! with a handshake at the boundary and not an elapsed sleep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('round nine', () => { it('a pending launcher is not a run that ended', ...) })
//! ```

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use crate::acknowledge::acknowledge;
use crate::bounded_run::{
    Bound,
    RouteCache,
    output_within,
};
use crate::cgroup_test_support::{
    TEST_SCOPE_RUNTIME_MAX,
    assert_scope_record,
    delegated_route,
    scope_directory_of,
    wait_until,
};
use crate::control_group::{
    ControlGroup,
    GroupUnavailable,
    Identity,
    JournalMachine,
    Route,
    RouteSettings,
    View,
    current_identity,
    detect_route,
};
use crate::crates::LockSnapshot;
use crate::failpoints::{
    Point,
    arm,
};
use crate::journal::{
    begin,
    recover,
};
use crate::journal_recover::survivor_note;
use crate::journal_support::{
    journal_dirs,
    plant,
};
use crate::test_scratch::scratch;

/// The crate root every case uses.
const CRATE_DIR: &str = "package/n/one";

/// A snapshot of the lockfile of the case.
fn snapshot(source: &str) -> LockSnapshot {
    return LockSnapshot {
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
/// so that a recovery which goes ahead restores the snapshot.
fn refusing(
    _before: &[LockSnapshot],
    _live: &[LockSnapshot],
) -> Vec<String> {
    return vec!["dep@1.0.1 refused".to_string()];
}

/// Plants a journal whose `groups` file holds `records`.
fn journal_with_records(
    root: &Path,
    records: &str,
) -> PathBuf {
    let journal: PathBuf = plant(root, &[snapshot("original")], &[]);
    fs::write(journal.join("groups"), records).expect("write the records");
    return journal;
}

/// The text of the live lockfile.
fn live_lock(root: &Path) -> String {
    return fs::read_to_string(root.join(CRATE_DIR).join("Cargo.lock")).expect("lock");
}

/// The state letter of a process in `/proc/<pid>/stat`,
/// or `None` when it is gone.
fn state_of(pid: i32) -> Option<char> {
    let stat: String = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    return stat.rsplit(')').next()?.trim_start().chars().next();
}

/// A bound for the commands of these tests.
fn bound() -> Bound {
    return Bound {
        limit: Duration::from_secs(30),
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// Acceptance rows A1,
/// V2,
/// V3 (8a F1):
/// the wrapper is killed after its launcher was spawned and before the manager made the scope.
/// The launcher is held there by a handshake (it stops itself before it can ask the manager),
/// the scope is absent and its record is on disk,
/// and a recovery must not read that as a run that ended;
/// when the launcher goes on and the scope appears with a member,
/// the recovery sees the member.
#[test]
fn a_launcher_that_has_not_made_its_scope_yet_is_not_read_as_a_run_that_ended() {
    let route = delegated_route();
    let root = repository();
    let planned: ControlGroup = ControlGroup::plan(&route).expect("a scope name");
    let journal: PathBuf = journal_with_records(root.path(), &format!("{}\n", planned.record()));
    let launch: Command = planned.launcher(
        &route,
        Command::new("sleep").arg("600"),
        false,
        TEST_SCOPE_RUNTIME_MAX,
        None,
    );
    // The launcher is held at a gate before it asks the manager for anything: a shell waits for a file and then becomes the launcher.
    // `spawn` returns at once (the shell has exec'd), and the scope is absent until the test opens the gate.
    let gate: PathBuf = root.path().join("gate");
    let mut held: Command = Command::new("sh");
    // The test opens the gate; where it fails before it does, the loop counts its looks and gives up on its own (issue 6576).
    held.arg("-c")
        .arg(format!(
            "n=0; while [ ! -e {gate} ] && [ $n -lt {looks} ]; do sleep 0.02; n=$((n+1)); done; exec \"$@\"",
            gate = gate.display(),
            looks = crate::cgroup_test_support::gate_looks(Duration::from_millis(20))
        ))
        .arg("sh")
        .arg(launch.get_program())
        .args(launch.get_args());
    held.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut launcher = held.spawn().expect("starts the held launcher");
    let pid: i32 = i32::try_from(launcher.id()).expect("a process id");
    assert_eq!(
        state_of(pid).map(|state| {
            return state != 'Z';
        }),
        Some(true),
        "the held launcher is not running"
    );
    assert!(
        !planned.directory().exists(),
        "the scope exists before the launcher asked for it"
    );

    let while_pending: Option<String> = survivor_note(&journal);
    let messages: Vec<String> = recover(root.path(), &refusing);
    let lock_while_pending: String = live_lock(root.path());
    fs::write(&gate, "open").expect("open the gate");
    wait_until("the scope to be made", &|| {
        return planned
            .members()
            .map(|found| {
                return !found.is_empty();
            })
            .unwrap_or(false);
    });
    let after: Option<String> = survivor_note(&journal);
    let stopped: bool = planned
        .stop(Duration::from_secs(10))
        .expect("stops")
        .empty();
    let _ = launcher.wait();

    let pending: String = while_pending.expect("a pending launcher blocks");
    assert!(
        pending.contains("did not record its end")
            && pending.contains("may not have finished entering"),
        "{pending}"
    );
    assert_eq!(
        lock_while_pending, "unchecked output of the killed run",
        "a recovery restored files while a program could still start: {messages:?}"
    );
    assert!(
        after.is_some_and(|text| {
            return text.contains("still running");
        }),
        "the member of the scope that appeared was not seen"
    );
    assert!(stopped);
}

/// Acceptance rows A1,
/// V3:
/// a run that ended records its end,
/// and a recovery then reads its collected,
/// absent scope as ended.
#[test]
fn a_settled_run_whose_scope_was_collected_is_read_as_ended() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository();
    let transaction = begin(root.path(), &[snapshot("original")], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");

    output_within(&mut Command::new("true"), None, &bound()).expect("runs");

    let record: String = fs::read_to_string(journal.join("groups")).expect("the record");
    assert_scope_record(&journal.join("groups").display().to_string());
    assert!(
        record.lines().last().is_some_and(|line| {
            return line.starts_with("settled ");
        }),
        "the run did not record its end: {record:?}"
    );
    // The scope must be collected, not merely empty (9b 3.4): the recovery below then takes the settled-and-absent branch.
    let scope: PathBuf = scope_directory_of(&journal.join("groups").display().to_string());
    wait_until("the manager to collect the scope", &|| {
        return !scope.exists();
    });
    assert!(!scope.exists());
    assert_eq!(survivor_note(&journal), None);
    drop(transaction);
}

/// Acceptance rows A1,
/// V3 (certification,
/// third pass):
/// the settled-only branch of verified absence.
/// A run that recorded its end and whose scope was collected is read as ended even when no launcher record remains to prove that the
/// launcher is gone:
/// the `settled` line is the proof,
/// so the real recovery removes the journal without an acknowledgement.
/// The first test of this pair keeps the launcher line and so could pass through the gone launcher;
/// this one removes it.
#[test]
fn a_settled_run_whose_scope_was_collected_is_read_as_ended_without_any_launcher_record() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository();
    let transaction = begin(root.path(), &[snapshot("original")], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    output_within(&mut Command::new("true"), None, &bound()).expect("runs");
    let groups: PathBuf = journal.join("groups");
    let scope: PathBuf = scope_directory_of(&groups.display().to_string());
    wait_until("the manager to collect the scope", &|| {
        return !scope.exists();
    });
    let record: String = fs::read_to_string(&groups).expect("the record");
    assert!(
        record.lines().any(|line| {
            return line.starts_with("launcher ");
        }),
        "the run recorded no launcher, so the removal below proves nothing: {record:?}"
    );
    let without_launcher: String = record
        .lines()
        .filter(|line| {
            return !line.starts_with("launcher ");
        })
        .map(|line| {
            return format!("{line}\n");
        })
        .collect();
    assert!(
        without_launcher.lines().any(|line| {
            return line.starts_with("settled ");
        }),
        "{without_launcher:?}"
    );
    fs::write(&groups, without_launcher).expect("remove the launcher proof");
    drop(transaction);

    assert_eq!(
        survivor_note(&journal),
        None,
        "a settled run with a collected scope was held back for want of a launcher record"
    );
    let messages = crate::journal::recover(
        root.path(),
        &|_before: &[crate::crates::LockSnapshot], _live: &[crate::crates::LockSnapshot]| {
            return vec!["refused".to_string()];
        },
    );
    assert!(
        journal_dirs(root.path()).is_empty(),
        "the journal of a settled, collected run was not recovered without an acknowledgement: {messages:?}"
    );
}

/// Acceptance row V6 (8a F2):
/// a discovery program whose descendant keeps its pipes open after it exited is still answered by the deadline,
/// not after the descendant ends.
#[test]
fn a_discovery_whose_descendant_holds_the_pipes_ends_at_its_deadline() {
    let directory = scratch();
    let shell_file: PathBuf = directory.path().join("shell");
    let ready_file: PathBuf = directory.path().join("descendant-ready");
    let descendant_file: PathBuf = directory.path().join("descendant");
    let direct_done: PathBuf = directory.path().join("direct-done");
    let release: PathBuf = directory.path().join("release");
    let finished: PathBuf = directory.path().join("finished");
    let looks: u128 = crate::cgroup_test_support::STAND_IN_HANG_LIMIT.as_millis() / 50;
    // The direct program records its own process id, starts a descendant that records its id, says it is ready and holds the inherited pipes open, waits for that readiness, writes `direct-done`, and exits: both facts of the claim are established before the deadline.
    let script: String = format!(
        "echo $$ > {shell}; sh -c 'echo $$ > {descendant}; : > {ready}; i=0; while [ ! -e {release} ] && [ $i -lt {looks} ]; do sleep 0.05; i=$((i+1)); done; : > {finished}' & n=0; while [ ! -e {ready} ] && [ $n -lt {looks} ]; do sleep 0.05; n=$((n+1)); done; : > {direct_done}; exit 0",
        shell = shell_file.display(),
        descendant = descendant_file.display(),
        ready = ready_file.display(),
        direct_done = direct_done.display(),
        release = release.display(),
        finished = finished.display(),
        looks = looks,
    );
    let bound: Duration = Duration::from_secs(5);
    let settings: RouteSettings = RouteSettings {
        systemctl: "sh".to_string(),
        question: Some(vec!["-c".to_string(), script]),
        discovery_bound: bound,
        ..RouteSettings::default()
    };
    // The control beside the discovery: a program that does not hold the pipes, on the same bound, answers in the same wait.
    let control_fifo: PathBuf = directory.path().join("control-fifo");
    let control_done: PathBuf = directory.path().join("control-done");
    assert!(
        Command::new("mkfifo")
            .arg(&control_fifo)
            .status()
            .expect("mkfifo")
            .success(),
        "mkfifo {control_fifo:?}"
    );
    let control_script: String = format!(
        "exec bash -c 'exec 3<> \"$1\"; read -r -t {hang} -u 3 line; : > \"$2\"' bash '{fifo}' '{done}'",
        hang = crate::cgroup_test_support::STAND_IN_HANG_LIMIT.as_secs(),
        fifo = control_fifo.display(),
        done = control_done.display(),
    );
    let control_settings: RouteSettings = RouteSettings {
        systemctl: "sh".to_string(),
        question: Some(vec!["-c".to_string(), control_script]),
        discovery_bound: bound,
        ..RouteSettings::default()
    };
    let control_started = Instant::now();
    let _control_refused = detect_route(&control_settings)
        .expect_err("a manager that does not answer is a missing capability");
    let control: Duration = control_started.elapsed();
    let started = Instant::now();

    let refused = detect_route(&settings)
        .expect_err("a manager whose answer never ends is a missing capability");
    let returned: Instant = Instant::now();
    let descendant_alive_at_return: bool = crate::contain_counterexample_tests::is_running(
        crate::contain_counterexample_tests::read_pid(&descendant_file),
    );
    crate::contain_counterexample_tests::stop_quietly(
        crate::contain_counterexample_tests::read_pid(&descendant_file),
    );

    assert!(
        direct_done.exists(),
        "the direct program did not exit by itself before the deadline, so the boundary of the claim was not reached"
    );
    assert!(
        descendant_alive_at_return && ready_file.exists(),
        "the descendant was not alive and ready when the direct program exited, so it did not hold the pipes"
    );
    assert!(
        !release.exists() && !finished.exists(),
        "the discovery waited for the descendant to end by itself: {finished:?} appeared"
    );
    assert!(refused.to_string().contains("did not answer"), "{refused}");
    assert!(
        returned.duration_since(started) < control + control / 2,
        "the discovery waited {:?} for a descendant that holds the pipes, beside a control discovery of {control:?}",
        returned.duration_since(started)
    );
}

/// Acceptance row V6 (8a F3):
/// the registry of unsynchronized directories never makes a caller wait,
/// and a busy registry is read as "unsynchronized".
#[test]
fn a_busy_unsynced_registry_returns_at_once_and_answers_conservatively() {
    let (ready_sender, ready) = mpsc::channel::<()>();
    let (done_sender, done) = mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        crate::journal_replace::hold_unsynced_registry_for_test(|| {
            ready_sender.send(()).expect("announce the held registry");
            done.recv_timeout(Duration::from_secs(30))
                .expect("released");
        });
    });
    ready
        .recv_timeout(Duration::from_secs(30))
        .expect("the registry is held");
    let (answer_sender, answer) = mpsc::channel::<bool>();
    let caller = std::thread::spawn(move || {
        let directory = scratch();
        answer_sender
            .send(crate::journal_replace::registry_calls_for_test(
                directory.path(),
            ))
            .expect("answer");
    });

    let answered: Result<bool, mpsc::RecvTimeoutError> =
        answer.recv_timeout(Duration::from_secs(10));
    done_sender.send(()).expect("release the holder");
    holder.join().expect("holder");
    caller.join().expect("caller");

    assert_eq!(
        answered,
        Ok(true),
        "a caller waited for a busy registry, or answered that the directory was durable"
    );
}

/// A route that was found,
/// for the cache test.
fn some_route() -> Route {
    return Route {
        systemd_run: "systemd-run".to_string(),
        systemctl: "systemctl".to_string(),
        slice: "app.slice".to_string(),
        slice_dir: PathBuf::from("/sys/fs/cgroup/app.slice"),
        namespace: 1,
        slice_view: View {
            mount: 1,
            inode: 1,
        },
        limits: std::sync::Arc::new(crate::inherited_limits::InheritedLimits::default()),
    };
}

/// Acceptance row V6 (8a F3),
/// the production cache:
/// a caller that finds another caller in the middle of the discovery does not wait for it.
#[test]
fn the_route_cache_does_not_make_a_caller_wait_for_a_discovery_in_flight() {
    static CACHE: RouteCache = RouteCache::new();
    let (started_sender, started) = mpsc::channel::<()>();
    let (release_sender, release) = mpsc::channel::<()>();
    let slow = std::thread::spawn(move || {
        return CACHE.get_or_discover(&|| {
            started_sender.send(()).expect("announce the discovery");
            release
                .recv_timeout(Duration::from_secs(30))
                .expect("released");
            return Ok(some_route());
        });
    });
    started
        .recv_timeout(Duration::from_secs(30))
        .expect("a discovery is in flight");
    let (answer_sender, answer) = mpsc::channel::<bool>();
    let other = std::thread::spawn(move || {
        answer_sender
            .send(
                CACHE
                    .get_or_discover(&|| {
                        return Ok(some_route());
                    })
                    .is_ok(),
            )
            .expect("answer");
    });

    let answered: Result<bool, mpsc::RecvTimeoutError> =
        answer.recv_timeout(Duration::from_secs(10));
    release_sender.send(()).expect("release the slow discovery");
    let slow_result = slow.join().expect("slow");
    other.join().expect("other");

    assert_eq!(
        answered,
        Ok(true),
        "a caller waited for the discovery in flight"
    );
    assert!(slow_result.is_ok());
    assert!(
        CACHE
            .get_or_discover(&|| {
                return Err(crate::control_group::GroupUnavailable {
                    reason: "must not be asked".to_string(),
                    stops_the_call: false,
                });
            })
            .is_ok(),
        "the answer was not kept"
    );
}

/// Acceptance row V6 (8a F3),
/// the production cache and a refusal that stops the call:
/// the answer a process keeps is the whole refusal,
/// not only its words,
/// so a later caller of the same process is stopped by it too.
/// Why it is a control and not a comment:
/// the cache was compiled out of the test build before 2026-11-28,
/// and no control carried a refusal with `stops_the_call` into it,
/// so an answer stored without that flag stayed green:
/// the first run of the process was refused and a later run took the weaker path
/// (E6 of Low 4,
/// a same-vendor second read of `0.1.5-alpha.19`).
#[test]
fn the_route_cache_keeps_a_refusal_that_stops_the_call() {
    static CACHE: RouteCache = RouteCache::new();
    // What:     `first` is the answer the cache stores: a refusal of the kind that stops the call.
    // Why:      The refusal's flag is the fact this control is about, and it is the part an answer stored as words alone loses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = cache.getOrDiscover(() => { throw { reason: 'the stand-in refused the route', stopsTheCall: true } })
    // ```
    let first: Result<Route, GroupUnavailable> = CACHE.get_or_discover(&|| {
        return Err(GroupUnavailable {
            reason: "the stand-in refused the route".to_string(),
            stops_the_call: true,
        });
    });
    assert!(
        first.is_err_and(|refusal| return refusal.stops_the_call),
        "the discovery's own refusal reached the cache without the flag that stops a call"
    );
    // What:     `later` is a second caller's answer, whose own discovery would succeed.
    // Why:      An answer that is a route here is the cached refusal having lost the flag, which is what a call after the first one
    //           would take the weaker path on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const later = cache.getOrDiscover(() => someRoute())
    // ```
    let later: Result<Route, GroupUnavailable> = CACHE.get_or_discover(&|| {
        return Ok(some_route());
    });
    let refusal: GroupUnavailable = later
        .expect_err("a later caller of the process was not stopped by the refusal the cache kept");
    assert!(
        refusal.stops_the_call,
        "the refusal the cache kept lost the flag that stops a call, so a later run of the process takes the weaker path: {refusal}"
    );
    assert_eq!(
        refusal.reason, "the stand-in refused the route",
        "the refusal the cache kept is not the one the first caller's discovery answered"
    );
}

/// Acceptance row V6 (certification,
/// third pass),
/// the production cache with its own mutex held:
/// a caller that finds the cache's mutex held answers at once,
/// discovering for itself,
/// and does not wait for the holder.
/// The holder keeps the mutex until the answer arrived,
/// so a caller that waited for the lock would never answer in the window.
#[test]
fn the_route_cache_answers_at_once_while_its_own_mutex_is_held() {
    static CACHE: RouteCache = RouteCache::new();
    CACHE.hold_for_test(|| {
        let answered: bool = crate::round_sixteen_tests::answers_within(
            "a caller of the route cache",
            Duration::from_secs(10),
            || {
                return CACHE
                    .get_or_discover(&|| {
                        return Ok(some_route());
                    })
                    .is_ok();
            },
        );
        assert!(
            answered,
            "the caller did not get an answer from its own discovery"
        );
    });
}

/// Acceptance row "Weaker path" (8a F4):
/// a marker that has three lines but is not the whole versioned record does not count.
#[test]
fn an_acknowledgement_with_three_lines_that_are_not_a_process_id_and_a_time_does_not_count() {
    let root = repository();
    let journal: PathBuf = journal_with_records(root.path(), "pgroup starting\n");
    for incomplete in [
        "acknowledged v1\n\n\n",
        "acknowledged v1\n123\n\n",
        "acknowledged v1\nx\ny\n",
        "acknowledged v1\n123\nsoon\n",
        "acknowledged v1\n-1\n5\n",
        "acknowledged v1\n123\n456\nextra\n",
    ] {
        fs::write(journal.join("acknowledged"), incomplete).expect("write");
        assert!(
            survivor_note(&journal).is_some(),
            "{incomplete:?} counted as an acknowledgement"
        );
    }
    fs::write(journal.join("acknowledged"), "acknowledged v1\n123\n456\n").expect("write");
    assert_eq!(
        survivor_note(&journal),
        None,
        "a whole record did not count"
    );
}

/// Acceptance row "Weaker path" (8a,
/// the acknowledgement-durability boundary;
/// 9b 3.6):
/// a recovery relies on an acknowledgement only after it made the file and then its directory entry durable itself;
/// a failure of either step means the acknowledgement does not count,
/// each step is failed on its own with its fault reached,
/// and it counts once both can be made.
#[test]
fn an_acknowledgement_the_reader_cannot_make_durable_does_not_count_until_it_can() {
    let root = repository();
    let journal: PathBuf = journal_with_records(root.path(), "pgroup starting\n");
    acknowledge(&journal).expect("acknowledges");

    for (label, step) in [
        ("the file sync", Point::AcknowledgementFileSync),
        ("the directory sync", Point::AcknowledgementDirectorySync),
    ] {
        arm(step);
        let failing: Option<String> = survivor_note(&journal);
        assert!(
            !crate::failpoints::fires(step),
            "{label}: the fault was never reached"
        );
        assert!(
            failing.is_some(),
            "{label}: an acknowledgement that could not be made durable was relied on"
        );
    }
    assert_eq!(
        survivor_note(&journal),
        None,
        "a whole, durable acknowledgement did not count"
    );
}

/// Acceptance row "Weaker path" (9b 3.6,
/// the interrupted publication):
/// a publication that stopped after the complete text was written under its temporary name and before the rename leaves the journal
/// unacknowledged,
/// a recovery does not settle it,
/// and acknowledging again publishes it whole.
/// The state is built by hand from a real acknowledgement (the rename is not injectable);
/// the sibling name is the temporary kind that the journal's own listing already tolerates.
#[test]
fn an_interrupted_publication_leaves_the_journal_unacknowledged_until_it_is_made_again() {
    let root = repository();
    let journal: PathBuf = journal_with_records(root.path(), "pgroup starting\n");
    acknowledge(&journal).expect("acknowledges");
    let whole: String =
        fs::read_to_string(journal.join("acknowledged")).expect("the acknowledgement");
    fs::remove_file(journal.join("acknowledged")).expect("take the published name away");
    fs::write(journal.join("acknowledged.interrupted.tmp"), &whole)
        .expect("the temporary the publication stopped at");

    let note: Option<String> = survivor_note(&journal);
    let messages: Vec<String> = recover(root.path(), &refusing);
    let kept: String = live_lock(root.path());

    assert!(
        note.is_some(),
        "a temporary file was read as an acknowledgement"
    );
    assert_eq!(
        kept, "unchecked output of the killed run",
        "the journal was settled without a published acknowledgement: {messages:?}"
    );
    acknowledge(&journal).expect("acknowledges again");
    let again: Vec<String> = recover(root.path(), &refusing);
    assert_eq!(
        live_lock(root.path()),
        "original",
        "the second acknowledgement did not settle the journal: {again:?}"
    );
}

/// Acceptance row "Weaker path":
/// the command that cannot make its acknowledgement durable says so and does not claim it,
/// and one whose publication fails leaves no file and the journal unacknowledged.
/// Each fault must have been reached (9b 3.6).
#[test]
fn an_acknowledgement_whose_barrier_or_publication_fails_is_not_reported_as_made() {
    let root = repository();
    let journal: PathBuf = journal_with_records(root.path(), "pgroup starting\n");

    arm(Point::AcknowledgementPublish);
    let unpublished = acknowledge(&journal);
    let exists_after_publish_failure: bool = journal.join("acknowledged").exists();
    assert!(
        !crate::failpoints::fires(Point::AcknowledgementPublish),
        "the publication fault was never reached"
    );
    arm(Point::AcknowledgementDurability);
    let undurable = acknowledge(&journal);
    assert!(
        !crate::failpoints::fires(Point::AcknowledgementDurability),
        "the directory-sync fault was never reached"
    );

    assert!(
        unpublished.is_err() && !exists_after_publish_failure,
        "a failed publication left a file or claimed success: {unpublished:?}"
    );
    assert!(
        undurable.is_err_and(|text| {
            return text.contains("durable");
        }),
        "a failed barrier was reported as an acknowledgement"
    );
}

/// Acceptance row "Weaker path" (8b 2.7):
/// the whole schedule the name promises:
/// a journal of the weaker path is acknowledged,
/// a recovery settles it like any other,
/// the lockfile is put back and the refused copy is kept.
#[test]
fn an_acknowledged_weaker_path_journal_is_settled_like_any_other() {
    let root = repository();
    let journal: PathBuf =
        journal_with_records(root.path(), "pgroup starting\npgroup 2147483646\n");
    assert!(
        survivor_note(&journal).is_some(),
        "the journal should block before the acknowledgement"
    );

    acknowledge(&journal).expect("acknowledges");
    let messages: Vec<String> = recover(root.path(), &refusing);

    assert_eq!(
        live_lock(root.path()),
        "original",
        "the acknowledged journal was not settled: {messages:?}"
    );
    assert_eq!(
        fs::read_to_string(root.path().join(CRATE_DIR).join("Cargo.lock.refused"))
            .expect("the refused copy"),
        "unchecked output of the killed run"
    );
    assert!(
        journal_dirs(root.path()).is_empty(),
        "the journal was not removed"
    );
}

/// Acceptance row K1 (8a K1):
/// a crate root that cannot be listed gives a warning that the inventory is unknown,
/// also when no count is past the threshold;
/// it never refuses.
#[test]
fn an_unreadable_crate_root_gives_an_unknown_inventory_warning_and_never_refuses() {
    let root = repository();
    let crate_root: PathBuf = root.path().join(CRATE_DIR);
    fs::set_permissions(&crate_root, fs::Permissions::from_mode(0o311))
        .expect("make the crate root unreadable");
    if fs::read_dir(&crate_root).is_ok() {
        fs::set_permissions(&crate_root, fs::Permissions::from_mode(0o755)).expect("restore");
        eprintln!(
            "SKIPPED: this user reads a directory without the read permission (a privileged user), so the schedule cannot be made"
        );
        return;
    }

    let begun = begin(root.path(), &[snapshot("original")], false);
    fs::set_permissions(&crate_root, fs::Permissions::from_mode(0o755)).expect("restore");

    let transaction = begun.expect("an unreadable inventory never refuses");
    let notice: String = transaction
        .kept_notice()
        .map(str::to_string)
        .expect("an unknown inventory is not silence");
    assert!(
        notice.contains("could not be listed")
            && notice.contains("unknown")
            && notice.contains(&crate_root.display().to_string()),
        "{notice}"
    );
}

/// The identity this test pretends to have after a reboot of the same machine.
fn after_a_reboot() -> Identity {
    let now: Identity = current_identity().expect("this machine has an identity");
    return Identity {
        boot: with_first_digit_changed(&now.boot),
        machine: now.machine,
    };
}

/// An id of the same format whose first digit differs (round 10,
/// 9a D2:
/// the identity must stay well formed to count).
fn with_first_digit_changed(id: &str) -> String {
    let mut bytes: Vec<u8> = id.as_bytes().to_vec();
    bytes[0] = if bytes[0] == b'0' { b'1' } else { b'0' };
    return String::from_utf8(bytes).expect("ascii");
}

/// Contract assumption c,
/// the boot identity:
/// a recovery that reads the same machine id and a different boot id treats the run's process liveness as discharged,
/// and settles the journal of the weaker path without an acknowledgement,
/// with every other check still running.
#[test]
fn a_reboot_of_the_same_machine_discharges_the_liveness_of_a_weaker_path_journal() {
    let machine = JournalMachine::start();
    let root = repository();
    let journal: PathBuf =
        journal_with_records(root.path(), "pgroup starting\npgroup 2147483646\n");
    assert!(
        survivor_note(&journal).is_some(),
        "without a reboot the journal blocks"
    );

    machine.read_as(Some(Ok(after_a_reboot())));
    let note: Option<String> = survivor_note(&journal);
    let messages: Vec<String> = recover(root.path(), &refusing);
    machine.read_as(None);

    assert_eq!(
        note, None,
        "a reboot of the same machine did not discharge the liveness"
    );
    assert_eq!(
        live_lock(root.path()),
        "original",
        "the journal was not settled after the reboot: {messages:?}"
    );
    assert!(journal_dirs(root.path()).is_empty());
}

/// Contract assumption c,
/// the boot identity:
/// another machine id,
/// an unreadable identity of this system,
/// a journal without a recorded identity,
/// and the same boot
/// (a suspend and resume keeps the boot id) all keep the refusal.
#[test]
fn another_machine_an_unreadable_identity_no_record_or_the_same_boot_keeps_the_refusal() {
    let machine = JournalMachine::start();
    let root = repository();
    let journal: PathBuf =
        journal_with_records(root.path(), "pgroup starting\npgroup 2147483646\n");
    let now: Identity = current_identity().expect("an identity");
    let cases: Vec<(&str, Option<Result<Identity, String>>)> = vec![
        (
            "another machine",
            Some(Ok(Identity {
                boot: with_first_digit_changed(&now.boot),
                machine: with_first_digit_changed(&now.machine),
            })),
        ),
        (
            "an unreadable identity",
            Some(Err("the boot id cannot be read".to_string())),
        ),
        ("the same boot (suspend and resume)", None),
    ];
    for (label, identity) in cases {
        machine.read_as(identity);
        let note: Option<String> = survivor_note(&journal);
        machine.read_as(None);
        assert!(note.is_some(), "{label}: the refusal was dropped");
    }

    let recorded: String = fs::read_to_string(journal.join("view")).expect("the view record");
    let without_identity: String = recorded.lines().next().expect("a view line").to_string() + "\n";
    fs::write(journal.join("view"), without_identity).expect("lose the identity");
    machine.read_as(Some(Ok(after_a_reboot())));
    let no_record: Option<String> = survivor_note(&journal);
    machine.read_as(None);
    assert!(
        no_record.is_some(),
        "a journal without a recorded identity was cleared by a reboot"
    );
}

/// Contract assumption c,
/// the boot identity (sixth pass,
/// groups 10 and 11):
/// a record that is not evidence of a reboot of this machine keeps a live process group blocking,
/// and both consumers refuse under the same identity:
/// the recovery restores nothing and keeps the journal with its snapshot,
/// and admission starts no transaction.
/// The cases are another machine,
/// a current identity that cannot be read,
/// a current identity that is malformed,
/// a recorded identity that is malformed,
/// and a record without an identity.
/// The control is a well-formed record of another boot of this machine,
/// which settles the journal,
/// so the refusals above are the identity's.
#[test]
fn a_boot_identity_that_is_not_a_reboot_keeps_recovery_and_admission_refused() {
    let machine = JournalMachine::start();
    use std::os::unix::process::CommandExt;
    let now: Identity = current_identity().expect("an identity");
    let other: Identity = after_a_reboot();
    let mut group = Command::new("sleep")
        .arg("600")
        .process_group(0)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("a live group");
    let cases: Vec<(&str, Option<Result<Identity, String>>, Option<String>)> = vec![
        (
            "another machine",
            Some(Ok(Identity {
                boot: with_first_digit_changed(&now.boot),
                machine: with_first_digit_changed(&now.machine),
            })),
            None,
        ),
        (
            "an unreadable current identity",
            Some(Err("the boot id cannot be read".to_string())),
            None,
        ),
        (
            "a malformed current identity",
            Some(Ok(Identity {
                boot: "not-a-boot-id".to_string(),
                machine: now.machine.clone(),
            })),
            None,
        ),
        (
            "a malformed recorded identity",
            None,
            Some(format!("boot not-a-boot-id\nmachine {}\n", now.machine)),
        ),
        (
            "a record without an identity",
            Some(Ok(after_a_reboot())),
            Some(String::new()),
        ),
    ];
    for (label, identity, recorded_lines) in cases {
        let root = repository();
        let journal: PathBuf =
            journal_with_records(root.path(), &format!("pgroup {}\n", group.id()));
        if let Some(lines) = recorded_lines {
            let recorded: String =
                fs::read_to_string(journal.join("view")).expect("the view record");
            let first: &str = recorded.lines().next().expect("a view line");
            fs::write(journal.join("view"), format!("{first}\n{lines}")).expect("rewrite the view");
        }
        machine.read_as(identity);
        let report = crate::journal_recover::recover_report(root.path(), &refusing);
        let admitted = begin(root.path(), &[snapshot("second")], false);
        machine.read_as(None);

        assert!(
            !report.mandatory_failure,
            "{label}: the refusal was a mandatory finish failure: {report:?}"
        );
        assert_eq!(
            live_lock(root.path()),
            "unchecked output of the killed run",
            "{label}: the recovery restored a file: {report:?}"
        );
        assert_eq!(
            crate::journal_support::journal_dirs(root.path()),
            vec![journal.clone()],
            "{label}: the journal was not kept as it is: {report:?}"
        );
        assert!(
            journal.join("0.lock").exists(),
            "{label}: the snapshot is gone"
        );
        assert!(
            admitted.as_ref().is_err_and(|error| {
                return error.to_string().contains("still running");
            }),
            "{label}: a transaction was admitted, or the refusal does not name the member: {:?}",
            admitted.as_ref().err()
        );
    }
    let _ = group.kill();
    let _ = group.wait();
    // The control: a well-formed record of another boot of this machine, with an identity in the journal's view, clears the group.
    let root = repository();
    let mut control_group = Command::new("sleep")
        .arg("600")
        .process_group(0)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("a live group");
    let journal: PathBuf =
        journal_with_records(root.path(), &format!("pgroup {}\n", control_group.id()));
    let _ = control_group.kill();
    let _ = control_group.wait();
    machine.read_as(Some(Ok(other)));
    let note: Option<String> = survivor_note(&journal);
    let settled: Vec<String> = recover(root.path(), &refusing);
    machine.read_as(None);
    assert_eq!(
        note, None,
        "the control: a well-formed record of another boot did not clear the group"
    );
    assert_eq!(
        live_lock(root.path()),
        "original",
        "the control: the journal was not settled after the reboot: {settled:?}"
    );
}

/// Contract assumption c,
/// the boot identity:
/// the discharge is of process liveness only:
/// a missing snapshot and an incomplete listing of the journals still keep the journal,
/// and a recorded scope that has a member after a reboot is a contradiction that blocks.
#[test]
fn the_boot_discharge_keeps_every_other_check_and_a_scope_with_a_member() {
    let machine = JournalMachine::start();
    let root = repository();
    let journal: PathBuf =
        journal_with_records(root.path(), "pgroup starting\npgroup 2147483646\n");
    fs::remove_file(journal.join("0.lock")).expect("lose a snapshot");
    machine.read_as(Some(Ok(after_a_reboot())));
    let messages: Vec<String> = recover(root.path(), &refusing);
    machine.read_as(None);
    assert_eq!(
        live_lock(root.path()),
        "unchecked output of the killed run",
        "a journal with a missing snapshot was settled: {messages:?}"
    );
    assert!(journal.exists());

    let other = repository();
    let first: PathBuf = plant(other.path(), &[snapshot("original")], &[]);
    let _second = plant(other.path(), &[snapshot("original")], &[]);
    fs::write(first.join("groups"), "pgroup starting\npgroup 2147483646\n").expect("record");
    machine.read_as(Some(Ok(after_a_reboot())));
    arm(Point::ListingEntryNotFound);
    let listing: Vec<String> = recover(other.path(), &refusing);
    machine.read_as(None);
    assert_eq!(
        live_lock(other.path()),
        "unchecked output of the killed run",
        "an incomplete listing was recovered over: {listing:?}"
    );

    let route = delegated_route();
    let contradiction = repository();
    let planned: ControlGroup = ControlGroup::plan(&route).expect("a scope name");
    let scoped: PathBuf =
        journal_with_records(contradiction.path(), &format!("{}\n", planned.record()));
    let mut launch: Command = planned.launcher(
        &route,
        Command::new("sleep").arg("600"),
        false,
        TEST_SCOPE_RUNTIME_MAX,
        None,
    );
    launch
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut member = launch.spawn().expect("starts");
    wait_until("the scope to hold a member", &|| {
        return planned
            .members()
            .map(|found| {
                return !found.is_empty();
            })
            .unwrap_or(false);
    });
    machine.read_as(Some(Ok(after_a_reboot())));
    let note: Option<String> = survivor_note(&scoped);
    // The real recovery and admission give the same refusal inside the same identity override (fifth certification pass): the member
    // after a reboot is a contradiction, so nothing is restored, the journal stays and no transaction is admitted.
    let refusals: Vec<String> = recover(contradiction.path(), &refusing);
    let admitted = begin(contradiction.path(), &[snapshot("second")], false);
    let kept: bool = scoped.exists();
    let lock_after: String = live_lock(contradiction.path());
    machine.read_as(None);
    let _ = member.kill();
    let _ = planned.stop(Duration::from_secs(10));
    let _ = member.wait();
    assert!(
        note.is_some_and(|text| {
            return text.contains("although the boot id changed");
        }),
        "a scope with a member after a reboot was cleared"
    );
    assert!(
        refusals.iter().any(|message| {
            return message.contains("although the boot id changed");
        }),
        "the recovery did not refuse for the member after a reboot: {refusals:?}"
    );
    assert_eq!(
        lock_after, "unchecked output of the killed run",
        "a recovery restored beside a member after a reboot: {refusals:?}"
    );
    assert!(
        kept,
        "the journal was removed beside a member after a reboot"
    );
    assert!(
        admitted.is_err(),
        "a transaction was admitted beside a member after a reboot"
    );
}

/// Acceptance rows A1 and V6 (reaping):
/// a direct child that cannot be reaped within its bound makes the run not quiescent,
/// with writers possibly remaining and the journal retained,
/// and the return is not a wait without end.
#[test]
fn a_direct_child_that_cannot_be_reaped_makes_the_run_not_quiescent() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository();
    let transaction = begin(root.path(), &[snapshot("original")], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    arm(Point::ReapStuck);
    let started = Instant::now();

    let result = output_within(&mut Command::new("true"), None, &bound());

    // The reaping fault was the one reached (fourth certification pass): an unrelated containment failure would leave it armed.
    assert!(
        !crate::failpoints::fires(Point::ReapStuck),
        "the reaping fault was never reached, so another failure produced the result"
    );
    assert_scope_record(&journal.join("groups").display().to_string());
    assert!(
        matches!(
            result,
            Err(crate::bounded_run::RunError::NotQuiescent { .. })
        ),
        "{result:?}"
    );
    assert!(
        transaction.writers_may_remain(),
        "the scope was not told that writers may remain"
    );
    assert!(journal.exists() && !journal.to_string_lossy().ends_with(".done"));
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the run waited {:?}",
        started.elapsed()
    );
    let record: String = fs::read_to_string(journal.join("groups")).expect("the record");
    assert!(
        !record.lines().any(|line| {
            return line.starts_with("settled ");
        }),
        "a run that could not show its end recorded one: {record:?}"
    );
    drop(transaction);

    // The control: the same run without the fault is quiescent and records its end, so the result above is the fault's.
    let control_root = repository();
    let control_transaction =
        begin(control_root.path(), &[snapshot("original")], false).expect("begin");
    let control_journal: PathBuf = journal_dirs(control_root.path())
        .into_iter()
        .next()
        .expect("a journal");
    let control = output_within(&mut Command::new("true"), None, &bound());
    assert!(
        control.is_ok(),
        "the control run without the reaping fault failed: {control:?}"
    );
    assert!(!control_transaction.writers_may_remain());
    assert!(
        fs::read_to_string(control_journal.join("groups"))
            .expect("the record")
            .lines()
            .any(|line| {
                return line.starts_with("settled ");
            }),
        "the control run did not record its end"
    );
    drop(control_transaction);
}

/// Acceptance rows V3 and V4 (8b 2.5):
/// a record that cannot be written,
/// or cannot be made durable,
/// starts no program,
/// in the delegated path and in the weaker path.
/// The failure of the sync is the proof that the sync comes before the start.
#[test]
fn a_record_that_cannot_be_written_or_made_durable_starts_no_program() {
    for weaker in [false, true] {
        for fault in [Point::RecordWrite, Point::RecordSync] {
            let plain = scratch();
            if weaker {
                crate::bounded_run::use_route_settings_for_test(Some(RouteSettings {
                    cgroup_root: plain.path().to_path_buf(),
                    ..RouteSettings::default()
                }));
            } else {
                crate::cgroup_test_support::this_test_needs_a_delegated_scope();
            }
            let root = repository();
            let transaction = begin(root.path(), &[snapshot("original")], false).expect("begin");
            let marker: PathBuf = root.path().join("ran");
            let _ = crate::bounded_run::take_trace_for_test();
            arm(fault);

            let result = output_within(
                Command::new("sh").args(["-c", &format!(": > {}", marker.display())]),
                None,
                &bound(),
            );
            crate::bounded_run::use_route_settings_for_test(None);
            // The weaker-path notice is traced too and is observed by its own test; this case compares the order of the record events.
            let trace: Vec<String> = crate::bounded_run::take_trace_for_test()
                .into_iter()
                .filter(|event| {
                    return !event.starts_with("notice ");
                })
                .collect();
            // The containment the runner actually attempted at the fault (certification group 2), also when the write itself fails:
            // the first record it tried to make, not the route that discovery could have given.
            let kind: &str = if weaker { "pgroup-starting" } else { "scope" };
            let mut expected_trace: Vec<String> = if matches!(fault, Point::RecordWrite) {
                vec![format!("attempt {kind}")]
            } else {
                vec![
                    format!("attempt {kind}"),
                    format!("written {kind}"),
                    format!("sync {kind} whole=true"),
                ]
            };
            // A scope that will never be made is settled afterwards (nothing launched it); the weaker path has nothing to settle.
            if !weaker {
                expected_trace.extend(
                    [
                        "attempt settled",
                        "written settled",
                        "sync settled whole=true",
                        "synced settled",
                    ]
                    .map(String::from),
                );
            }
            assert_eq!(
                trace, expected_trace,
                "weaker={weaker} {fault:?}: the runner did not attempt the containment kind the case claims, or went on past the fault"
            );

            // The fault must have been reached (9b 3.6): a refusal before the record was made would leave it armed.
            // `RecordWrite` is the write of the appended record line; `RecordSync` is the sync of the record file after that write.
            assert!(
                !crate::failpoints::fires(fault),
                "weaker={weaker} {fault:?}: the fault was never reached, so the refusal came from somewhere else"
            );
            let refusal: String = result
                .expect_err("the program ran although its record was not durable")
                .to_string();
            let expected: &str = if matches!(fault, Point::RecordWrite) {
                "injected failure to write the containment record"
            } else {
                "injected failure to make the containment record durable"
            };
            assert!(
                refusal.contains(expected),
                "weaker={weaker} {fault:?}: the refusal is not the injected fault: {refusal}"
            );
            assert!(
                !marker.exists(),
                "weaker={weaker} {fault:?}: the program started"
            );
            drop(transaction);
        }
    }
}

/// Acceptance rows V3 and V4 (preparation windows):
/// a journal cut off after its record,
/// or after its record and view,
/// holds no child,
/// and a recovery removes it without touching the lockfile.
#[test]
fn a_journal_cut_off_during_its_preparation_is_removed_without_touching_the_lockfile() {
    for files in [
        vec!["groups"],
        vec!["groups", "view"],
        vec!["groups", "view", "owner"],
    ] {
        let root = repository();
        let cut_off: PathBuf = root
            .path()
            .join(crate::journal::JOURNAL_DIR)
            .join("cut-off");
        fs::create_dir_all(&cut_off).expect("a journal directory");
        for file in &files {
            fs::write(cut_off.join(file), "").expect("a file of the preparation");
        }

        let note: Option<String> = survivor_note(&cut_off);
        let messages: Vec<String> = recover(root.path(), &refusing);

        assert_eq!(
            note, None,
            "{files:?}: an empty record shows that no child started"
        );
        assert_eq!(
            live_lock(root.path()),
            "unchecked output of the killed run",
            "{files:?}: {messages:?}"
        );
        assert!(
            !cut_off.exists(),
            "{files:?}: the cut-off journal stayed: {messages:?}"
        );
    }
}

/// Acceptance row V5:
/// a journal of two roots with their manifests,
/// one root refused and the other accepted:
/// the refused root's lockfile and manifest go back together,
/// the accepted root keeps both,
/// and the refused lockfile is saved without overwriting an existing refused copy.
#[test]
fn two_roots_with_manifests_are_restored_or_kept_together_per_root() {
    let root = scratch();
    let first: &str = "package/n/first";
    let second: &str = "package/n/second";
    for crate_dir in [first, second] {
        fs::create_dir_all(root.path().join(crate_dir)).expect("dir");
        fs::write(
            root.path().join(crate_dir).join("Cargo.lock"),
            format!("output of {crate_dir}"),
        )
        .expect("lock");
        fs::write(
            root.path().join(crate_dir).join("Cargo.toml"),
            format!("edited manifest of {crate_dir}"),
        )
        .expect("manifest");
    }
    fs::write(
        root.path().join(first).join("Cargo.lock.refused"),
        "an earlier refused copy",
    )
    .expect("an earlier refused copy");
    let snapshots: Vec<LockSnapshot> = [first, second]
        .iter()
        .map(|crate_dir| {
            return LockSnapshot {
                crate_dir: (*crate_dir).to_string(),
                source: format!("snapshot of {crate_dir}"),
            };
        })
        .collect();
    let manifests: Vec<crate::manifest_edit::ManifestEdit> = [first, second]
        .iter()
        .map(|crate_dir| {
            return crate::manifest_edit::ManifestEdit {
                crate_dir: (*crate_dir).to_string(),
                path: root.path().join(crate_dir).join("Cargo.toml"),
                before: format!("manifest of {crate_dir}"),
                produced: None,
            };
        })
        .collect();
    let _journal = plant(root.path(), &snapshots, &manifests);

    let messages: Vec<String> = recover(
        root.path(),
        &|before: &[crate::crates::LockSnapshot], _live: &[crate::crates::LockSnapshot]| {
            return if before[0].crate_dir == first {
                vec!["dep@1.0.1 refused".to_string()]
            } else {
                Vec::new()
            };
        },
    );

    let read = |crate_dir: &str, name: &str| -> String {
        return fs::read_to_string(root.path().join(crate_dir).join(name)).expect("a file");
    };
    assert_eq!(
        read(first, "Cargo.lock"),
        format!("snapshot of {first}"),
        "{messages:?}"
    );
    assert_eq!(
        read(first, "Cargo.toml"),
        format!("manifest of {first}"),
        "the refused root's manifest was not put back with its lockfile"
    );
    assert_eq!(
        read(first, "Cargo.lock.refused"),
        "an earlier refused copy",
        "an existing refused copy was overwritten"
    );
    let saved: Vec<String> = fs::read_dir(root.path().join(first))
        .expect("lists")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().to_string();
        })
        .filter(|name| {
            return name.starts_with("Cargo.lock.refused.");
        })
        .collect();
    assert_eq!(
        saved.len(),
        1,
        "the refused lockfile was not saved under its own name: {saved:?}"
    );
    // The new copy must hold the refused output itself, not an empty or other file (9b 3.3).
    assert_eq!(
        read(first, &saved[0]),
        format!("output of {first}"),
        "the new refused copy does not hold the refused output"
    );
    assert_eq!(
        read(second, "Cargo.lock"),
        format!("output of {second}"),
        "the accepted root's lockfile was restored"
    );
    assert_eq!(
        read(second, "Cargo.toml"),
        format!("edited manifest of {second}"),
        "the accepted root's manifest was restored"
    );
    assert!(journal_dirs(root.path()).is_empty());
}

/// Acceptance row V5 (certification,
/// third pass):
/// a root whose lockfile restore fails keeps its manifest as it is,
/// never splitting the pair,
/// while another root of the same journal is still restored with its manifest,
/// and the journal is kept for a later run.
/// The failure is a crate directory that cannot take the temporary file of the replacement (made read-only by the hook that runs
/// right before the replacement),
/// so the restore of that root returns an error.
#[test]
fn a_root_whose_lockfile_restore_fails_keeps_its_manifest_while_the_other_root_is_restored_with_its_own()
 {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch();
    let failing: &str = "package/n/failing";
    let fine: &str = "package/n/fine";
    for crate_dir in [failing, fine] {
        fs::create_dir_all(root.path().join(crate_dir)).expect("dir");
        fs::write(
            root.path().join(crate_dir).join("Cargo.lock"),
            format!("output of {crate_dir}"),
        )
        .expect("lock");
        fs::write(
            root.path().join(crate_dir).join("Cargo.toml"),
            format!("edited manifest of {crate_dir}"),
        )
        .expect("manifest");
    }
    let snapshots: Vec<LockSnapshot> = [failing, fine]
        .iter()
        .map(|crate_dir| {
            return LockSnapshot {
                crate_dir: (*crate_dir).to_string(),
                source: format!("snapshot of {crate_dir}"),
            };
        })
        .collect();
    let manifests: Vec<crate::manifest_edit::ManifestEdit> = [failing, fine]
        .iter()
        .map(|crate_dir| {
            return crate::manifest_edit::ManifestEdit {
                crate_dir: (*crate_dir).to_string(),
                path: root.path().join(crate_dir).join("Cargo.toml"),
                before: format!("manifest of {crate_dir}"),
                produced: None,
            };
        })
        .collect();
    let journal: PathBuf = plant(root.path(), &snapshots, &manifests);
    let failing_directory: PathBuf = root.path().join(failing);
    // The first replacement in the failing directory (its lockfile) finds the directory read-only and fails; any later one (its manifest,
    // if the recovery wrongly tried it) finds the directory writable, so only the coupling rule, not the permission, keeps the manifest.
    let attempts: std::cell::Cell<u32> = std::cell::Cell::new(0);
    let hook = |target: &Path| {
        if target.starts_with(&failing_directory) {
            attempts.set(attempts.get() + 1);
            let mode: u32 = if attempts.get() == 1 { 0o555 } else { 0o755 };
            fs::set_permissions(&failing_directory, fs::Permissions::from_mode(mode))
                .expect("set the crate directory mode");
        }
    };
    let refuse_all = |_before: &[LockSnapshot], _live: &[LockSnapshot]| -> Vec<String> {
        return vec!["dep@1.0.1 refused".to_string()];
    };
    // The prerequisite is decided while the directory really is read-only and before the recovery: a user that can write there
    // (root) cannot build the failure this way, and the test says so and stops; for anyone else the failure must be reached.
    fs::set_permissions(&failing_directory, fs::Permissions::from_mode(0o555))
        .expect("make the crate directory read-only");
    let bypassed: bool = fs::write(failing_directory.join(".probe"), "x").is_ok();
    fs::set_permissions(&failing_directory, fs::Permissions::from_mode(0o755))
        .expect("make it writable again");
    let _ = fs::remove_file(failing_directory.join(".probe"));
    if bypassed {
        crate::test_scratch::skip_or_fail(
            "permissions do not stop this user, so a failed restore cannot be built this way",
        );
    }

    let messages: Vec<String> = crate::journal::recover_with(root.path(), &refuse_all, &hook);
    fs::set_permissions(&failing_directory, fs::Permissions::from_mode(0o755))
        .expect("make it writable again");

    let read = |crate_dir: &str, name: &str| -> String {
        return fs::read_to_string(root.path().join(crate_dir).join(name)).expect("a file");
    };
    assert!(
        messages.iter().any(|message| {
            return message.contains(failing)
                && message.contains("could not recover the journal of an earlier run");
        }),
        "the failed root was not reported: {messages:?}"
    );
    assert_eq!(
        read(failing, "Cargo.lock"),
        format!("output of {failing}"),
        "the failed root's lockfile changed"
    );
    assert_eq!(
        read(failing, "Cargo.toml"),
        format!("edited manifest of {failing}"),
        "the manifest of a root whose lockfile could not be restored was put back, splitting the pair"
    );
    assert_eq!(
        read(fine, "Cargo.lock"),
        format!("snapshot of {fine}"),
        "the other root was not restored: {messages:?}"
    );
    assert_eq!(
        read(fine, "Cargo.toml"),
        format!("manifest of {fine}"),
        "the other root's manifest was not restored with its lockfile"
    );
    assert_eq!(
        journal_dirs(root.path()),
        vec![journal],
        "the journal of an unsettled recovery was not kept"
    );
}

/// Acceptance rows V3 and V4 (certification,
/// fourth pass,
/// and sixth pass group 13):
/// a record write that fails,
/// a record write that returns having written only part of the line,
/// and a record whose durability barrier fails all start no program,
/// in the delegated path and in the weaker path (forced through the route settings).
/// The sequence is append,
/// then its barrier,
/// then the spawn:
/// the trace shows the record step and no launch,
/// and the control shows the three in order.
/// The cut-short write is the real result of the write call (half the line reaches the file),
/// so the length check after it is what refuses.
#[test]
fn a_record_that_is_written_only_in_part_or_cannot_be_written_or_synced_starts_no_program() {
    for weaker in [false, true] {
        for fault in [
            Point::RecordWrite,
            Point::RecordShortWrite,
            Point::RecordSync,
        ] {
            let plain = scratch();
            if weaker {
                crate::bounded_run::use_route_settings_for_test(Some(RouteSettings {
                    cgroup_root: plain.path().to_path_buf(),
                    ..RouteSettings::default()
                }));
            } else {
                crate::cgroup_test_support::this_test_needs_a_delegated_scope();
            }
            let root = repository();
            let transaction = begin(root.path(), &[snapshot("original")], false).expect("begin");
            let marker: PathBuf = root.path().join("ran");
            let _ = crate::bounded_run::take_trace_for_test();
            arm(fault);

            let result = output_within(
                Command::new("sh").args(["-c", &format!(": > {}", marker.display())]),
                None,
                &bound(),
            );
            crate::bounded_run::use_route_settings_for_test(None);
            let events: Vec<String> = crate::bounded_run::take_trace_for_test();

            assert!(
                !crate::failpoints::fires(fault),
                "weaker={weaker} {fault:?}: the fault was never reached"
            );
            let refusal: String = result
                .expect_err("the program ran although its record was not durable")
                .to_string();
            assert!(
                !marker.exists(),
                "weaker={weaker} {fault:?}: the program started after an incomplete or unsynced record: {events:?}"
            );
            assert!(
                events.iter().any(|event| {
                    return event.starts_with("attempt ");
                }),
                "weaker={weaker} {fault:?}: the record write was never attempted: {events:?}"
            );
            // A cut-short write is refused at the length check, before the "written" event; a failed sync comes after it.
            if matches!(fault, Point::RecordSync) {
                assert!(
                    events.iter().any(|event| {
                        return event.starts_with("written ");
                    }),
                    "weaker={weaker} {fault:?}: the record was never written: {events:?}"
                );
            }
            assert!(
                refusal.contains("cut short") || refusal.contains("injected failure"),
                "weaker={weaker} {fault:?}: the refusal is not the record's: {refusal}"
            );
            assert!(
                !events.iter().any(|event| {
                    return event.starts_with("launch ") || event.starts_with("spawned ");
                }),
                "weaker={weaker} {fault:?}: the program was launched after the record's failure: {events:?}"
            );
            drop(transaction);
        }
    }
    // The control: with no fault the same weaker-path schedule writes, syncs and then launches, in that order.
    let plain = scratch();
    crate::bounded_run::use_route_settings_for_test(Some(RouteSettings {
        cgroup_root: plain.path().to_path_buf(),
        ..RouteSettings::default()
    }));
    let root = repository();
    let transaction = begin(root.path(), &[snapshot("original")], false).expect("begin");
    let _ = crate::bounded_run::take_trace_for_test();
    output_within(&mut Command::new("true"), None, &bound()).expect("the control runs");
    crate::bounded_run::use_route_settings_for_test(None);
    let events: Vec<String> = crate::bounded_run::take_trace_for_test();
    let order: Vec<&str> = events
        .iter()
        .filter(|event| {
            return event.starts_with("attempt ")
                || event.starts_with("written ")
                || event.starts_with("sync ")
                || event.starts_with("synced ")
                || event.starts_with("launch ")
                || event.starts_with("spawned ");
        })
        .map(String::as_str)
        .collect();
    let attempt: usize = order
        .iter()
        .position(|event| {
            return event.starts_with("attempt pgroup-starting");
        })
        .expect("the announcement was attempted");
    let written: usize = order
        .iter()
        .position(|event| {
            return event.starts_with("written pgroup-starting");
        })
        .expect("the announcement was written");
    let synced: usize = order
        .iter()
        .position(|event| {
            return event.starts_with("synced pgroup-starting");
        })
        .expect("the announcement was synced");
    let launched: usize = order
        .iter()
        .position(|event| {
            return event.starts_with("launch pgroup");
        })
        .expect("the launch was traced");
    assert!(
        attempt < written && written < synced && synced < launched,
        "the weaker path did not append, then make durable, then spawn: {order:?}"
    );
    drop(transaction);
}

/// The environment variable that gives the acknowledgement-barrier helper its journal.
const FIXTURE_ACKNOWLEDGEMENT: &str = "CARGO_SHADOW_ROUND_NINE_ACKNOWLEDGEMENT";

/// The environment variable that tells the acknowledgement-barrier helper whether it writes or reads.
const FIXTURE_ACKNOWLEDGEMENT_MODE: &str = "CARGO_SHADOW_ROUND_NINE_ACKNOWLEDGEMENT_MODE";

/// The helper process of the acknowledgement syscall test:
/// it acknowledges the journal it is given,
/// or asks the reader whether the journal is acknowledged,
/// and exits.
/// Run on its own it does nothing.
#[test]
#[ignore = "the helper process of the_acknowledgement_barriers_are_the_real_syscalls_in_writer_and_reader_order"]
fn acknowledgement_barrier_fixture() {
    let Ok(journal) = std::env::var(FIXTURE_ACKNOWLEDGEMENT) else {
        return;
    };
    let mode: String = std::env::var(FIXTURE_ACKNOWLEDGEMENT_MODE).expect("a mode");
    let path: PathBuf = PathBuf::from(&journal);
    if mode == "writer" {
        acknowledge(&path).expect("acknowledges the journal");
    } else {
        assert!(
            crate::journal_unready::is_acknowledged(&path),
            "the reader did not accept the acknowledgement"
        );
    }
}

/// Acceptance row "Weaker path" (sixth pass,
/// group 13,
/// the acknowledgement writer's ordering):
/// the writer's `acknowledged` name is published and then the directory that lists it is synchronized by the kernel,
/// and the reader synchronizes the acknowledgement file before that directory.
/// A regression that keeps the failpoints and the trace but drops either `sync_directory` call removes the fsync this test
/// requires.
#[test]
fn the_acknowledgement_barriers_are_the_real_syscalls_in_writer_and_reader_order() {
    let found = Command::new("strace").arg("--version").output();
    if found.is_err() {
        crate::test_scratch::skip_or_fail(
            "strace is not installed, so the acknowledgement barriers cannot be observed here",
        );
    }
    for mode in ["writer", "reader"] {
        let root = repository();
        let journal: PathBuf = journal_with_records(root.path(), "pgroup starting\n");
        if mode == "reader" {
            acknowledge(&journal).expect("the marker the reader is asked about");
        }
        let log: PathBuf = root.path().join(format!("strace-acknowledged-{mode}.log"));
        let status = Command::new("strace")
            .args([
                "-f",
                "-y",
                "-e",
                "trace=rename,renameat,renameat2,fsync,fdatasync",
                "-o",
            ])
            .arg(&log)
            .arg(std::env::current_exe().expect("this test executable"))
            .args([
                "--ignored",
                "--exact",
                "round_nine_tests::acknowledgement_barrier_fixture",
                "--nocapture",
            ])
            .env(FIXTURE_ACKNOWLEDGEMENT, &journal)
            .env(FIXTURE_ACKNOWLEDGEMENT_MODE, mode)
            .status()
            .expect("strace runs the helper");
        assert!(
            status.success(),
            "{mode}: the helper or strace failed: {status:?}"
        );
        let text: String = fs::read_to_string(&log).expect("the strace log");
        let calls: Vec<&str> = text
            .lines()
            .filter(|line| {
                return line.contains("rename(")
                    || line.contains("renameat")
                    || line.contains("fsync(")
                    || line.contains("fdatasync(");
            })
            .collect();
        let parent: String = format!("<{}>", journal.display());
        let marker: String = format!("<{}>", journal.join("acknowledged").display());
        if mode == "writer" {
            let published_at: usize = calls
                .iter()
                .position(|line| {
                    return line.contains(&format!("{}/acknowledged", journal.display()))
                        && line.contains("= 0");
                })
                .unwrap_or_else(|| {
                    panic!("the acknowledgement was never published by a rename: {calls:?}");
                });
            let synced_at: Option<usize> = calls
                .iter()
                .enumerate()
                .skip(published_at + 1)
                .find(|(_, line)| {
                    return (line.contains("fsync(") || line.contains("fdatasync("))
                        && line.contains(&parent)
                        && line.contains("= 0");
                })
                .map(|(index, _)| {
                    return index;
                });
            assert!(
                synced_at.is_some(),
                "the directory that lists the acknowledgement was not synchronized after the publication: {calls:?}"
            );
        } else {
            let file_at: Option<usize> = calls.iter().position(|line| {
                return (line.contains("fsync(") || line.contains("fdatasync("))
                    && line.contains(&marker)
                    && line.contains("= 0");
            });
            let directory_at: Option<usize> = calls.iter().position(|line| {
                return (line.contains("fsync(") || line.contains("fdatasync("))
                    && line.contains(&parent)
                    && line.contains("= 0");
            });
            let (Some(first), Some(second)) = (file_at, directory_at) else {
                panic!(
                    "the reader did not synchronize the acknowledgement file and its directory: {calls:?}"
                );
            };
            assert!(
                first < second,
                "the reader synchronized the directory before the acknowledgement file: {calls:?}"
            );
        }
    }
}

/// Acceptance row "Weaker path" (sixth pass,
/// group 13,
/// the reader's failures through both consumers):
/// a marker whose file or directory the reader cannot make durable is not an acknowledgement:
/// recovery keeps the journal and its snapshot,
/// admission refuses,
/// the fault is reached at the reader's operation,
/// and with no fault the same recovery settles it.
#[test]
fn a_reader_that_cannot_make_an_acknowledgement_durable_blocks_recovery_and_admission() {
    for fault in [
        Point::AcknowledgementFileSync,
        Point::AcknowledgementDirectorySync,
    ] {
        let root = repository();
        let journal: PathBuf = journal_with_records(root.path(), "pgroup starting\n");
        acknowledge(&journal).expect("the marker");
        // Each consumer is given the fault on its own: the switch fails one use.
        arm(fault);
        let report = crate::journal_recover::recover_report(root.path(), &refusing);
        assert!(
            !crate::failpoints::fires(fault),
            "{fault:?}: the reader's barrier was never reached by the recovery"
        );
        arm(fault);
        let admitted = begin(root.path(), &[snapshot("second")], false);
        assert!(
            !crate::failpoints::fires(fault),
            "{fault:?}: the reader's barrier was never reached by the admission"
        );
        arm(fault);
        let note: Option<String> = survivor_note(&journal);
        assert!(
            !crate::failpoints::fires(fault),
            "{fault:?}: the reader's barrier was never reached by the check"
        );

        assert!(
            note.is_some(),
            "{fault:?}: an acknowledgement the reader cannot make durable counted"
        );
        assert_eq!(
            live_lock(root.path()),
            "unchecked output of the killed run",
            "{fault:?}: the recovery acted on a marker it cannot make durable: {report:?}"
        );
        assert_eq!(
            crate::journal_support::journal_dirs(root.path()),
            vec![journal.clone()],
            "{fault:?}: the journal was not kept: {report:?}"
        );
        assert!(
            journal.join("0.lock").exists(),
            "{fault:?}: the snapshot is gone"
        );
        assert!(
            admitted.is_err(),
            "{fault:?}: a transaction was admitted on a marker the reader cannot make durable"
        );

        // The control: the same marker with no fault settles the journal.
        let settled: Vec<String> = recover(root.path(), &refusing);
        assert_eq!(
            live_lock(root.path()),
            "original",
            "{fault:?}: the control did not settle the acknowledged journal: {settled:?}"
        );
    }
}

/// Acceptance row "Weaker path" (sixth pass,
/// group 13,
/// the uncertainty classes an acknowledgement resolves):
/// a malformed containment record,
/// an unreadable one and a journal seen through another view each block,
/// and the acknowledgement of each lets the same recovery settle it,
/// so the acknowledgement is what resolves those classes and not only a valid process-group record.
#[test]
fn an_acknowledgement_resolves_a_malformed_an_unreadable_and_another_views_journal() {
    for (label, damage) in [
        ("a malformed record", "malformed"),
        ("an unreadable record", "unreadable"),
        ("another view", "view"),
    ] {
        let root = repository();
        let journal: PathBuf =
            journal_with_records(root.path(), "pgroup starting\npgroup 2147483646\n");
        match damage {
            "malformed" => fs::write(journal.join("groups"), "pgroup 4242\nnot a number\n")
                .expect("damage the record"),
            "unreadable" => {
                fs::remove_file(journal.join("groups")).expect("the record");
                fs::create_dir(journal.join("groups")).expect("a directory where the record was");
            }
            _ => {
                let recorded: String =
                    fs::read_to_string(journal.join("view")).expect("the view record");
                let mut lines = recorded.lines();
                let first: &str = lines.next().expect("a view line");
                let view: &str = first.strip_prefix("view ").expect("a view");
                let (mount, inode): (&str, &str) = view.split_once(':').expect("mount and inode");
                fs::write(
                    journal.join("view"),
                    format!(
                        "view {}:{}\n{}\n",
                        mount.parse::<u64>().expect("a mount") + 1,
                        inode,
                        lines.collect::<Vec<&str>>().join("\n")
                    ),
                )
                .expect("another view");
            }
        }
        assert!(
            survivor_note(&journal).is_some(),
            "{label}: the journal did not block before the acknowledgement"
        );
        acknowledge(&journal).expect("acknowledge the uncertainty");

        let messages: Vec<String> = recover(root.path(), &refusing);

        assert_eq!(
            live_lock(root.path()),
            "original",
            "{label}: the acknowledged journal was not settled: {messages:?}"
        );
        assert!(
            crate::journal_support::journal_dirs(root.path()).is_empty(),
            "{label}: the acknowledged journal was not removed: {messages:?}"
        );
    }
}

/// Acceptance row V5 (sixth pass,
/// group 8,
/// a failure after the exchange):
/// the snapshot lockfile becomes live (the exchange succeeded),
/// then the preservation of the file it displaced fails.
/// The root is treated as failed:
/// its edited manifest is untouched,
/// the journal is kept with its snapshot,
/// and the displaced inode keeps the stranded exchange temporary.
/// A control without the fault restores both and completes the journal.
#[test]
fn a_restore_that_fails_after_the_exchange_keeps_the_edited_manifest_and_the_journal() {
    use std::os::unix::fs::MetadataExt;
    let root = repository();
    let manifest: PathBuf = root.path().join(CRATE_DIR).join("Cargo.toml");
    fs::write(&manifest, "edited manifest of the killed run").expect("manifest");
    let manifests: Vec<crate::manifest_edit::ManifestEdit> =
        vec![crate::manifest_edit::ManifestEdit {
            crate_dir: CRATE_DIR.to_string(),
            path: manifest.clone(),
            before: "manifest before".to_string(),
            produced: None,
        }];
    let journal: PathBuf = plant(root.path(), &[snapshot("original")], &manifests);
    let lock_path: PathBuf = root.path().join(CRATE_DIR).join("Cargo.lock");
    let displaced: u64 = fs::metadata(&lock_path).expect("examines").ino();
    crate::failpoints::arm_keep_link_of(&lock_path);

    let messages: Vec<String> = recover(root.path(), &refusing);
    crate::failpoints::disarm_keep_link();

    assert_eq!(
        live_lock(root.path()),
        "original",
        "the exchange did not put the snapshot live before the failure, so the schedule is not the one named: {messages:?}"
    );
    assert_eq!(
        fs::read_to_string(&manifest).expect("manifest"),
        "edited manifest of the killed run",
        "the manifest of a root whose preservation failed after the exchange was put back: {messages:?}"
    );
    assert!(
        messages.iter().any(|message| {
            return message.contains(CRATE_DIR)
                && message.contains("could not recover the journal of an earlier run");
        }),
        "the failed root was not reported: {messages:?}"
    );
    assert_eq!(
        crate::journal_support::journal_dirs(root.path()),
        vec![journal.clone()],
        "the journal of an unsettled recovery was not kept"
    );
    assert!(
        journal.join("0.lock").exists(),
        "the journal's snapshot is gone"
    );
    let names: Vec<PathBuf> = crate::journal_protocol_tests::names_of_inode(root.path(), displaced);
    assert!(
        names.iter().any(|name| {
            return name.file_name().is_some_and(|file| {
                return file.to_string_lossy().contains(".shadow-");
            });
        }),
        "the displaced inode lost the stranded exchange temporary: {names:?}"
    );

    // The control: the same journal without the fault restores the lockfile and the manifest and completes.
    let control = repository();
    let control_manifest: PathBuf = control.path().join(CRATE_DIR).join("Cargo.toml");
    fs::write(&control_manifest, "edited manifest of the killed run").expect("manifest");
    let control_manifests: Vec<crate::manifest_edit::ManifestEdit> =
        vec![crate::manifest_edit::ManifestEdit {
            crate_dir: CRATE_DIR.to_string(),
            path: control_manifest.clone(),
            before: "manifest before".to_string(),
            produced: None,
        }];
    let control_journal: PathBuf =
        plant(control.path(), &[snapshot("original")], &control_manifests);
    let settled: Vec<String> = recover(control.path(), &refusing);
    assert_eq!(
        live_lock(control.path()),
        "original",
        "the control did not restore the snapshot: {settled:?}"
    );
    assert_eq!(
        fs::read_to_string(&control_manifest).expect("manifest"),
        "manifest before",
        "the control did not restore the manifest: {settled:?}"
    );
    assert!(
        !control_journal.exists(),
        "the control journal was not completed: {settled:?}"
    );
}
