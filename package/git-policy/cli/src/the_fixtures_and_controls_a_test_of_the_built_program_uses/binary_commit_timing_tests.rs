//! What:
//!  The timing record a wrapped commit appends to the repository and the lines the commit service writes to its log,
//! run as the real programs against a real repository,
//!  and the request a command makes to that service without waiting for an answer (the `warm` request).
//! Why:
//!  After a slow commit,
//! its time has to be split by phase from logs that exist without anyone having switched anything on.
//! A held index lock is made slow on purpose,
//! and a service of another release is put in the way,
//! to show that the record and the lines attribute the time to the phase that spent it.
//! The services are started by the test at sockets under the test's own runtime directory,
//! with their standard error in a file the test reads,
//! so nothing touches the user's service manager or journal;
//! the real `.git/monochromatic-git-policy-cli` of this repository is never used.

use super::commit::{
    COMMIT_BOUND_SECONDS,
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::service_commit::runtime_for;
use super::service_landing_lock::foreign_commit_until_released;
use super::service_landing_selection::base_repository;
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use super::support::{
    bounded_for,
    wrapper_first_path,
};
/// The full pipe a control holds unread until its release,
/// and the bounded wait for a command given one.
use super::support_a_full_standard_error::{
    started_on_a_full_pipe,
    wait_bounded,
};
/// A pipe read to its end on a thread of its own,
/// and the one reading of a command's own line that gives the bound its wait keeps.
use super::support_observation_bound::{
    draining,
    line_bound_of,
};
use super::wait_notice::{
    Watched,
    watch_notices,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service_start::LogInMemory;
use crate::support_fixture_service::{
    Fixture,
    kill_with_everything_it_started,
};
/// Reads the greeting that says the service's acceptor runs.
use crate::support_fixture_service_readiness::service_is_serving;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_process_group_members::assert_nothing_in_group;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::{
    group_of,
    spawn_owned,
};
use git_policy_cli::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::TIMING_FILE;
use git_policy_cli::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::marker_of_the_next_batch::MARKERS_MADE_AHEAD;
/// A command run to its end under a ceiling of its own.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::RUNTIME_BUILD_PAUSE_VARIABLE;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::START_WAIT;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    SIGNAL_END_WRITE_CEILING,
    WARM_REQUEST_CONNECT_CEILING,
    WARM_SCAN_CEILING,
    WARNING_WRITE_CEILING,
};
use git_policy_cli::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::{
    WARM_REQUEST_CONNECT_WAIT,
    WARM_REQUEST_LOOK_WAIT,
};
use std::ffi::OsStr;
use std::io::BufRead as _;
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
use std::os::unix::process::ExitStatusExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

const PATIENCE: Duration = Duration::from_secs(60);

/// The seconds a service waits idle in a control that does not test the idle exit,
/// so one left behind by a failed control ends.
const SAFETY_IDLE_SECONDS: &str = "120";

/// The seconds the idle exit is given in its control.
const IDLE_SECONDS: u64 = 1;

/// The seconds the foreign commit keeps the index lock after the wrapped commit has been seen waiting for it.
const HOLD_SECONDS: u32 = 4;

/// A message no log line may carry:
/// the commit's text is the person's.
const MESSAGE: &str = "timing control message that no log may repeat";

/// The release of a service that is not the one this build starts.
const OTHER_RELEASE: &str = "0.0.0-timing-control";

/// A service process that is stopped when the control ends,
/// whether it passed or panicked.
struct Held(Child);

impl Drop for Held {
    fn drop(&mut self) {
        let _killed = self.0.kill();
        // What: a bounded look for the service's end, under the `PATIENCE` the controls of this file wait with.
        // Why:  `Child::wait` waits with no end, and a service the kernel holds in a stop would hold the whole suite at
        //       the end of whichever control held it. This looks with `try_wait` until the child has ended and stops
        //       looking when the bound passes, so the end of this control always arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const until = Date.now() + PATIENCE; while (Date.now() < until) { if (child.poll() !== undefined) return; sleep(10); }
        // ```
        let began: Instant = Instant::now();
        while began.elapsed() < PATIENCE {
            if self
                .0
                .try_wait()
                .expect("the held process can be looked at")
                .is_some()
            {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Where a service listens and where its standard error goes.
struct Places {
    socket: PathBuf,
    log: PathBuf,
}

/// Starts a service at `places.socket` with its standard error in `places.log`,
/// once it greets a client.
fn spawn_service(
    root: &Path,
    places: &Places,
    idle_seconds: &str,
    extra: &[&str],
) -> Held {
    return spawn_service_with_environment(root, places, idle_seconds, extra, &[]);
}

/// `spawn_service` with more variables in the service's otherwise empty environment.
fn spawn_service_with_environment(
    root: &Path,
    places: &Places,
    idle_seconds: &str,
    extra: &[&str],
    environment: &[(&str, String)],
) -> Held {
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&places.log)
        .expect("service log");
    return spawn_service_with_stderr(
        root,
        places,
        idle_seconds,
        extra,
        environment,
        Stdio::from(log),
    );
}

/// `spawn_service_with_environment` with the service's standard error given,
/// so a control can make it a pipe.
/// What:
///  The service is started from the thread that lives as long as this test process,
///  so its parent-death signal is the process's death and never a worker thread's end.
/// Why:
///  One control stands a successor service in from a thread that ends as soon as it has started it,
///  and a service whose parent thread ends is killed by its own parent-death signal before any client answers
///  (`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md`).
fn spawn_service_with_stderr(
    root: &Path,
    places: &Places,
    idle_seconds: &str,
    extra: &[&str],
    environment: &[(&str, String)],
    stderr: Stdio,
) -> Held {
    std::fs::create_dir_all(places.socket.parent().expect("parent")).expect("socket directory");
    let mut command: Command = crate::support_fixture_service_start::service_command();
    command
        .args(["--journal"])
        .arg(root.join("journal"))
        .arg("--path")
        .arg(&places.socket)
        .args(["--idle-seconds", idle_seconds])
        .args(extra)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .envs(environment.iter().map(|(name, value)| {
            return (*name, value.as_str());
        }))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr);
    let child: Child =
        crate::support_fixture_service_start::spawn_for_the_process_lifetime(command)
            .expect("the service starts");
    let held: Held = Held(child);
    let address: Bind = Bind::Path(places.socket.clone());
    let began: Instant = Instant::now();
    while !service_is_serving(&address) {
        assert!(began.elapsed() < PATIENCE, "the service never greeted");
        std::thread::sleep(Duration::from_millis(10));
    }
    return held;
}

/// The places of the service of the worktree `repo`,
/// under a runtime directory named for the control.
fn places_for(
    fixture: &Fixture,
    name: &str,
    repo: &Path,
) -> Places {
    let runtime: PathBuf = runtime_for(name);
    return Places {
        socket: socket_for(runtime.as_path(), repo.join(".git").as_path()),
        log: fixture.root.join(format!("{name}.log")),
    };
}

/// The instance argument that makes a service serve the worktree `repo` only,
/// as the unit does.
fn instance_argument(repo: &Path) -> String {
    return instance_of(repo.join(".git").as_path());
}

/// Waits for the service to exit by itself,
/// at most `limit`.
fn exit_of(
    service: &mut Held,
    limit: Duration,
) -> std::process::ExitStatus {
    let began: Instant = Instant::now();
    loop {
        if let Ok(Some(status)) = service.0.try_wait() {
            return status;
        }
        assert!(
            began.elapsed() < limit,
            "the service did not exit within {limit:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The lines of a service log that begin with the word after the service's prefix.
fn lines_of(
    log: &Path,
    word: &str,
) -> Vec<String> {
    let text: String = std::fs::read_to_string(log).expect("service log");
    let prefix: String = format!(
        "{}{word}",
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::LOG_PREFIX
    );
    return text
        .lines()
        .filter(|line| {
            return line.starts_with(prefix.as_str());
        })
        .map(str::to_string)
        .collect();
}

/// What:
///  Waits until the service's log holds `wanted` lines that begin with the word,
///  and answers all of them.
/// Why:
///  The log is a file that a thread of the fixture copies the service's output into,
///  so the line of a commit can arrive a moment after the commit's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (linesOf(log, word).length < wanted) await pause();
/// ```
fn lines_of_once_written(
    log: &Path,
    word: &str,
    wanted: usize,
) -> Vec<String> {
    let began: Instant = Instant::now();
    loop {
        let found: Vec<String> = lines_of(log, word);
        if found.len() >= wanted {
            return found;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "the service wrote {} of {wanted} lines beginning {word}: {found:?}",
            found.len()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///  Waits until the service's log holds a line that begins with `prefix`,
///  and answers the log as it then stood.
/// Why:
///  A fixture's socket answers a connection once the service binds it,
///  and the service writes `ready` after that,
///  so a control that read the log the moment the socket answered asserted on a file the service had not finished writing:
///  on a loaded host it saw `started` alone and failed with the line it expected missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await waitForLine(log, '<6>monochromatic-git-policy-cli-service: ready');
/// ```
fn log_until(
    log: &Path,
    prefix: &str,
) -> String {
    let began: Instant = Instant::now();
    loop {
        let text: String = std::fs::read_to_string(log).unwrap_or_default();
        if text.lines().any(|line| {
            return line.starts_with(prefix);
        }) {
            return text;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "the service never wrote a line beginning {prefix}: {text}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The whole milliseconds a `key=<digits>` word of a line states.
fn ms_of(
    line: &str,
    key: &str,
) -> u64 {
    let marker: String = format!(" {key}=");
    let from: usize = line
        .find(marker.as_str())
        .unwrap_or_else(|| panic!("no {key} in {line}"))
        + marker.len();
    let digits: String = line[from..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    return digits
        .parse::<u64>()
        .unwrap_or_else(|_| panic!("no number for {key} in {line}"));
}

/// The last timing record of `repo`,
/// or nothing when the command wrote none.
/// What:
///  The value a failure message carries so a slow commit can be split into its own steps.
/// Why:
///  A failure that says only how long the whole commit took leaves which step took the time unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const latestRecord = (repo: string) => readLastJsonLine(join(repo, '.git', TIMING_FILE));
/// ```
fn latest_record(repo: &Path) -> Option<serde_json::Value> {
    let Ok(text) = std::fs::read_to_string(repo.join(".git").join(TIMING_FILE)) else {
        return None;
    };
    let last: &str = text.lines().last()?;
    return Some(serde_json::from_str(last).expect("a JSON line"));
}

/// The records of the repository's timing file,
/// parsed.
fn records(repo: &Path) -> Vec<serde_json::Value> {
    let text: String =
        std::fs::read_to_string(repo.join(".git").join(TIMING_FILE)).expect("the timing file");
    return text
        .lines()
        .map(|line| {
            return serde_json::from_str(line).expect("a JSON line");
        })
        .collect();
}

/// A number field of a record.
fn number(
    record: &serde_json::Value,
    name: &str,
) -> u64 {
    return record[name]
        .as_u64()
        .unwrap_or_else(|| panic!("no number {name} in {record}"));
}

/// The wrapped commit of `a.txt` through the service at `runtime`,
/// not yet run.
fn commit_a_command(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
) -> Command {
    // A different text each time, so a second commit in one control has something to commit.
    static ROUND: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let round: usize = ROUND.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    std::fs::write(
        repo.join("a.txt"),
        format!("edit {round} by {}\n", std::process::id()),
    )
    .expect("a.txt");
    let mut command: Command =
        wrapped_commit(fixture, repo, &["commit", "-m", MESSAGE, "--", "a.txt"]);
    command.env("XDG_RUNTIME_DIR", runtime);
    return command;
}

/// One wrapped commit of `a.txt` through the service at `runtime`,
/// observed.
fn commit_a(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
) -> crate::support_observation::Observed {
    return observe(&mut commit_a_command(fixture, repo, runtime), b"");
}

/// The phases the record counts as disjoint stretches of the command.
const DISJOINT: &[&str] = &[
    "routeMs",
    "prepareMs",
    "buildMs",
    "provisionMs",
    "submitMs",
    "afterLandingMs",
    "gateMs",
    "handoffMs",
    "closingMs",
    "otherMs",
];

/// What:
///  How much of a wrapped commit's time may go unnamed,
/// in milliseconds.
/// Why:
///  The record exists to split a slow commit,
/// and time no phase covers cannot be split;
///  the figure is the work of the command after its last phase,
/// which the closing phase states,
/// so the remainder is the rounding of the figures and the clock read between two edges.
///  On this machine a wait no phase covered reached eight and fourteen seconds
///  (`doc/planning/cli-git-commit-latency-alpha-11-against-alpha-10.md`),
/// which is what this tolerance refuses.
const UNNAMED_TOLERANCE_MS: u64 = 250;

/// An ordinary commit appends one record to the repository and gets one line from the service,
/// and neither the terminal nor the logs carry the commit's text or the committer's address.
/// The record's phases add up to its total,
/// and its instance is the one the service says it serves,
/// so the record names the unit to read the journal of.
#[test]
fn a_wrapped_commit_leaves_one_record_and_the_service_one_line_for_it() {
    let fixture: Fixture = fixture("timing-record");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-record-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let identity: String = git_text(&fixture, &repo, &["var", "GIT_COMMITTER_IDENT"]);
    let address: &str = identity
        .split_once('<')
        .and_then(|(_, rest)| {
            return rest.split_once('>');
        })
        .map(|(inside, _)| {
            return inside;
        })
        .expect("an address");
    let branch: String = git_text(&fixture, &repo, &["symbolic-ref", "--short", "HEAD"])
        .trim()
        .to_string();
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    for (stream, bytes) in [("stdout", &served.stdout), ("stderr", &served.stderr)] {
        let text: String = String::from_utf8_lossy(bytes).into_owned();
        assert!(
            !text.contains(TIMING_FILE) && !text.contains("totalMs") && !text.contains("_ms="),
            "timing reached the terminal on {stream}: {text}"
        );
    }
    let found: Vec<serde_json::Value> = records(&repo);
    assert_eq!(found.len(), 1, "one record for one commit: {found:?}");
    let record: &serde_json::Value = &found[0];
    println!("TIMING RECORD: {record}");
    assert_eq!(record["outcome"], "landed");
    assert_eq!(record["exitCode"], 0);
    assert_eq!(record["branch"], format!("refs/heads/{branch}"));
    assert_eq!(record["release"], RELEASE);
    assert_eq!(record["instance"], instance.as_str());
    assert_eq!(record["answeredByRelease"], RELEASE);
    assert_eq!(record["attempts"], 1);
    assert_eq!(record["sends"], 1);
    // The commit is of one named path, so its private index is built once, from a copy of the real index: the record says
    // which way that build went, so a slow build is never again left without an answer (an entry per build, in order built).
    let one_kept_build: serde_json::Value =
        serde_json::from_str(r#"[{"kind":"first","statDataKept":true}]"#).expect("the one build");
    assert_eq!(
        record["indexBuilds"], one_kept_build,
        "one entry for the one build, and it kept the real index's stat data: {record}"
    );
    assert!(number(record, "connectTries") >= 1, "{record}");
    let phases: u64 = DISJOINT
        .iter()
        .map(|field| {
            return number(record, field);
        })
        .sum();
    // Each term is cut to whole milliseconds on its own, so the sum falls short of the total by less than one per term.
    let slack: u64 = u64::try_from(DISJOINT.len()).expect("a small count");
    assert!(
        phases <= number(record, "totalMs") && number(record, "totalMs") - phases < slack,
        "the phases and the remainder add up to the total: {record}"
    );
    assert!(
        number(record, "reachMs") + number(record, "answerWaitMs") <= number(record, "submitMs"),
        "{record}"
    );
    // The longest quiet gap of every Git step and tool of the command is in the record, by step name; a commit that started
    // none still states the empty object and the zero, so a reader never has to tell a missing field from a quiet command.
    assert!(record["quietMs"].is_object(), "{record}");
    assert!(record["longestQuietMs"].is_number(), "{record}");
    let started: Vec<String> = lines_of(&places.log, "started");
    println!("SERVICE START: {}", started.join("\n"));
    assert_eq!(started.len(), 1, "{started:?}");
    assert!(
        started[0].contains(format!("release={RELEASE:?}").as_str())
            && started[0].contains(format!("instance={instance}").as_str()),
        "{}",
        started[0]
    );
    assert!(
        started[0].contains(format!("pid={}", _service.0.id()).as_str()),
        "{}",
        started[0]
    );
    assert!(
        std::fs::read_to_string(&places.log)
            .expect("log")
            .contains("ready"),
        "the ready line stays"
    );
    let answered: Vec<String> = lines_of_once_written(&places.log, "answered", 1);
    println!("SERVICE ANSWER: {}", answered.join("\n"));
    assert_eq!(answered.len(), 1, "one line for one request: {answered:?}");
    let line: &str = answered[0].as_str();
    assert!(
        line.contains("outcome=landed")
            && line.contains(format!("branch=\"refs/heads/{branch}\"").as_str()),
        "{line}"
    );
    assert!(line.contains(" size=1 position=1 "), "{line}");
    // One commit waits for nothing: nothing queued behind its landing.
    assert_eq!(
        ms_of(line, "queued_behind"),
        0,
        "a lone commit has nothing behind it: {line}"
    );
    let request_phases: u64 = [
        "read_ms",
        "queued_ms",
        "settle_ms",
        "landing_ms",
        "answer_ms",
    ]
    .iter()
    .map(|key| {
        return ms_of(line, key);
    })
    .sum();
    assert!(
        request_phases <= ms_of(line, "total_ms"),
        "the phases lie inside the request's total: {line}"
    );
    // The stat refresh made before the lock was asked for is a phase of the landing of its own.
    let landing_keys: [&str; 7] = [
        "lock_wait_ms",
        "reads_ms",
        "objects_ms",
        "journal_ms",
        "ref_ms",
        "index_update_ms",
        "index_before_lock_ms",
    ];
    let landing_phases: u64 = landing_keys
        .iter()
        .map(|key| {
            return ms_of(line, key);
        })
        .sum();
    let landing_total: u64 = ms_of(line, "landing_ms");
    assert!(
        landing_phases <= landing_total
            && landing_total - landing_phases
                < u64::try_from(landing_keys.len()).expect("a small count"),
        "{line}"
    );
    // The residual reads are named one by one, so a slow landing says which read spent the time; each is a part of `reads_ms`.
    let read_names: [&str; 9] = [
        "reads_config_ms",
        "reads_branch_ms",
        "reads_parents_ms",
        "reads_changed_ms",
        "reads_content_ms",
        "reads_witness_ms",
        "reads_conclusion_ms",
        "reads_owed_ms",
        "reads_follow_ms",
    ];
    let named_reads: u64 = read_names
        .iter()
        .map(|key| {
            return ms_of(line, key);
        })
        .sum();
    assert!(
        named_reads <= ms_of(line, "reads_ms"),
        "the named reads are parts of the residual ({} of {}): {line}",
        named_reads,
        ms_of(line, "reads_ms")
    );
    // Every sync of the landing is stated with what it was for: one handed to the background says `queued`, and the landing
    //  says how many it waited for and how long that took.
    assert!(
        ms_of(line, "syncs_queued") >= 1,
        "the records of the landing are flushed after the answer: {line}"
    );
    assert!(
        line.contains("lock-marker=queued"),
        "the flush of the lock marker is named: {line}"
    );
    assert_eq!(
        ms_of(line, "syncs_waited"),
        0,
        "an unset `core.fsync` waits for no sync: {line}"
    );
    assert_eq!(
        ms_of(line, "sync_held_ms"),
        0,
        "nothing was waited for, so nothing was held: {line}"
    );
    assert!(
        !line.contains("lock_holder"),
        "nobody held the index: {line}"
    );
    let everything: String = std::fs::read_to_string(&places.log).expect("log")
        + &std::fs::read_to_string(repo.join(".git").join(TIMING_FILE)).expect("record");
    assert!(
        !everything.contains(MESSAGE),
        "the commit's text is in a log"
    );
    assert!(
        !everything.contains(address),
        "the committer's address is in a log"
    );
    remove_settled(&fixture);
}

/// What:
///  An ordinary wrapped commit's record names the whole of its time:
///  the phases it states account for the total,
/// and what they leave is inside a stated tolerance.
/// Why:
///  A record whose remainder is large cannot say which phase spent a slow commit's time,
///  which is what it is written for;
///  the phases used to leave the push's own records and the command's unwinding unnamed,
/// and on this machine those reached
///  seconds with no control failing (`doc/planning/cli-git-commit-latency-alpha-11-against-alpha-10.md`).
#[test]
fn the_phases_account_for_the_whole_of_a_wrapped_commit() {
    let fixture: Fixture = fixture("timing-accounting");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-accounting-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let found: Vec<serde_json::Value> = records(&repo);
    assert_eq!(found.len(), 1, "one record for one commit: {found:?}");
    let record: &serde_json::Value = &found[0];
    println!("TIMING RECORD: {record}");
    assert_eq!(record["outcome"], "landed");
    // The two edges of the closing phase are the last phase of the command and the record's own write, so it states a time.
    assert!(
        number(record, "closingMs") < number(record, "totalMs"),
        "the closing stretch lies inside the total: {record}"
    );
    let phases: u64 = DISJOINT
        .iter()
        .map(|field| {
            return number(record, field);
        })
        .sum();
    let slack: u64 = u64::try_from(DISJOINT.len()).expect("a small count");
    assert!(
        phases <= number(record, "totalMs") && number(record, "totalMs") - phases < slack,
        "the phases and the remainder add up to the total: {record}"
    );
    let unnamed: u64 = number(record, "otherMs");
    assert!(
        unnamed <= UNNAMED_TOLERANCE_MS,
        "no wait of this commit is outside a named phase: unnamed {unnamed} ms, tolerance {UNNAMED_TOLERANCE_MS} ms, {record}"
    );
    remove_settled(&fixture);
}

/// How long the stand-in Git sleeps before it runs the commit step,
/// in seconds.
const SLOW_STEP_SECONDS: u64 = 3;

/// How long the ceiling of the scratch commit is set to in the controls that sleep in that step to watch its notices and records,
/// in seconds:
/// far above their sleeps,
/// so the measured production ceiling (16,332 ms) does not decide them.
const CONTROL_CEILING_SECONDS: &str = "600";

/// A directory with a stand-in `git` that sleeps `seconds` before any run whose words include `commit`,
/// then runs the real Git;
/// every other step runs at once.
fn slow_commit_git(
    fixture: &Fixture,
    seconds: u64,
) -> PathBuf {
    let directory: PathBuf = fixture.root.join("slow-commit-bin");
    std::fs::create_dir_all(&directory).expect("directory of the stand-in");
    let program: PathBuf = directory.join("git");
    let source: String = format!(
        "#!/bin/sh\nslow=no\nfor word in \"$@\"; do\n  if [ \"$word\" = cat-file ]; then slow=no; break; fi\n  if [ \"$word\" = commit ]; then slow=yes; fi\ndone\nif [ $slow = yes ]; then /usr/bin/sleep {seconds}; fi\nexec /usr/bin/git \"$@\"\n"
    );
    std::fs::write(&program, source).expect("the stand-in");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    return directory;
}

/// How long the stand-in Git sleeps in the control of the ceiling,
/// in seconds:
/// far beyond the ceiling,
/// so only the stop ends the step.
const BEYOND_THE_CEILING_SECONDS: u64 = 60;

/// How long the stand-in Git sleeps in the control of a step that outlasts the ceiling it really runs under,
/// in seconds:
/// twice that ceiling,
/// so only the stop can end the step.
///  The 60 a sleep equal to the ceiling was cannot tell the stop from the step's own end:
/// the ceiling reached 60 s in `wait_ceilings.rs`
/// (`SCRATCH_COMMIT_STEP_CEILING_FLOOR`),
/// and the notice counts it from the first look that found the step,
/// which is up to `LOOK_INTERVAL` (250 ms) after the step started
/// (`native_commit_waiting_notice.rs`),
/// so the sleep ended first and the commit landed.
const BEYOND_THE_PRODUCTION_CEILING_SECONDS: u64 =
    git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SCRATCH_COMMIT_STEP_CEILING.as_secs() * 2;

/// A commit whose message came with the command and whose scratch `git commit` outlasts the ceiling
/// the step really runs under (`wait_ceilings.rs`,
/// `SCRATCH_COMMIT_STEP_CEILING`) is stopped,
/// says that nothing was committed and that the same command can be run again,
/// and changes neither the branch nor the person's files.
#[test]
fn a_scratch_commit_that_outlasts_the_ceiling_is_stopped_and_nothing_is_committed() {
    let fixture: Fixture = fixture("timing-ceiling-stop");
    let repo: PathBuf = base_repository(&fixture);
    git_text(&fixture, &repo, &["config", "commit.verbose", "false"]);
    let name: String = format!("timing-ceiling-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command =
        commit_a_command(&fixture, &repo, runtime_for(name.as_str()).as_path());
    let edited: Vec<u8> = std::fs::read(repo.join("a.txt")).expect("a.txt");
    let mut path: std::ffi::OsString =
        slow_commit_git(&fixture, BEYOND_THE_PRODUCTION_CEILING_SECONDS).into_os_string();
    path.push(":");
    path.push(fixture.root.join("bin"));
    command.env("PATH", path).env(
        git_policy_cli::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_ceiling::SCRATCH_CEILING_VARIABLE,
        STOP_CEILING_SECONDS,
    );
    let began: std::time::Instant = std::time::Instant::now();
    let served = observe(&mut command, b"");
    let lasted: Duration = began.elapsed();
    assert!(
        lasted < Duration::from_secs(10),
        "the stop ended the step at the control's ceiling, not the shipping minute: {lasted:?}"
    );
    let stderr: String = String::from_utf8_lossy(&served.stderr).into_owned();
    assert_eq!(served.code, Some(1), "{stderr}");
    assert!(
        lasted < Duration::from_secs(BEYOND_THE_PRODUCTION_CEILING_SECONDS),
        "the stop did not end the step: {lasted:?}"
    );
    assert!(
        stderr.contains("was stopped after") && stderr.contains("nothing was committed"),
        "{stderr}"
    );
    assert!(
        stderr.contains("Run the same `git commit` command again"),
        "{stderr}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing was committed"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a.txt"),
        edited,
        "the person's file is as it was"
    );
    remove_settled(&fixture);
}

/// The record names every Git step of the command with when it began and how long it took,
/// so a slow build is attributed to the step that spent the time.
/// Why:
///  On 2026-11-07 a commit spent 241 s in its build phase and the record could not say in which step:
/// the commit Git builds in the scratch repository ran with no notice and no entry of its own.
/// The stand-in Git sleeps in that step,
/// and the step's duration has to be in the record,
/// with a name that carries no path,
/// message or environment.
#[test]
fn a_slow_build_step_is_named_in_the_record_with_its_duration() {
    let fixture: Fixture = fixture("timing-steps");
    let repo: PathBuf = base_repository(&fixture);
    // A configuration key the service does not embed (`commit.verbose`) makes Git build the commit, in the scratch repository.
    git_text(&fixture, &repo, &["config", "commit.verbose", "false"]);
    let name: String = format!("timing-steps-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let mut command: Command =
        commit_a_command(&fixture, &repo, runtime_for(name.as_str()).as_path());
    // Real Git is searched in the usual places first, so the stand-in is found only where the PATH has no `/usr/bin`.
    let mut path: std::ffi::OsString =
        slow_commit_git(&fixture, SLOW_STEP_SECONDS).into_os_string();
    path.push(":");
    path.push(fixture.root.join("bin"));
    command.env("PATH", path).env(
        git_policy_cli::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_ceiling::SCRATCH_CEILING_VARIABLE,
        CONTROL_CEILING_SECONDS,
    );
    let served = observe(&mut command, b"");
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let found: Vec<serde_json::Value> = records(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    let record: &serde_json::Value = &found[0];
    let steps: &Vec<serde_json::Value> = record["steps"]
        .as_array()
        .unwrap_or_else(|| panic!("the record has no steps list: {record}"));
    let slow: u64 = SLOW_STEP_SECONDS * 1000;
    let built: &serde_json::Value = steps
        .iter()
        .find(|step| {
            return step["name"] == "git commit";
        })
        .unwrap_or_else(|| panic!("no git commit step: {record}"));
    assert!(
        number(built, "durationMs") >= slow,
        "the sleeping step's duration is in the record: {record}"
    );
    assert!(
        number(built, "durationMs") <= number(record, "buildMs"),
        "the step lies inside the build phase: {record}"
    );
    assert!(
        number(built, "offsetMs") + number(built, "durationMs") <= number(record, "totalMs"),
        "{record}"
    );
    for step in steps {
        let step_name: &str = step["name"].as_str().expect("a step name");
        assert!(
            step_name.starts_with("git ")
                && !step_name.contains('/')
                && !step_name.contains(MESSAGE)
                && !step_name.contains('='),
            "a step name is the program and the subcommand: {step_name}"
        );
        assert!(
            step["offsetMs"].is_u64() && step["durationMs"].is_u64(),
            "{step}"
        );
    }
    assert_eq!(record["stepsDropped"], 0, "{record}");
    // Steps are listed in the order they began.
    let offsets: Vec<u64> = steps
        .iter()
        .map(|step| {
            return number(step, "offsetMs");
        })
        .collect();
    assert!(
        offsets.windows(2).all(|pair| {
            return pair[0] <= pair[1];
        }),
        "{offsets:?}"
    );
    // What the step's own figure cannot say is in the record beside it: whether a ceiling was armed, how long the notice's own
    // join took (a line that waits for its reader is that figure and not the step's), and which programs ran below the step.
    // The stand-in sleeps before it execs Git, so the sleep is one of them, and its time is the time Git was not running.
    let scratch: &Vec<serde_json::Value> = record["scratchSteps"]
        .as_array()
        .unwrap_or_else(|| panic!("the record has no scratch step list: {record}"));
    assert_eq!(scratch.len(), 1, "one entry for the one build: {record}");
    let build: &serde_json::Value = &scratch[0];
    assert_eq!(
        build["armed"], true,
        "a message on the command line arms the ceiling: {record}"
    );
    assert_eq!(
        number(build, "ceilingMs"),
        CONTROL_CEILING_SECONDS
            .parse::<u64>()
            .expect("the control's ceiling")
            * 1000,
        "{record}"
    );
    assert!(
        build["stoppedAfterMs"].is_null(),
        "the step ended by itself: {record}"
    );
    assert!(
        number(build, "looks") >= 1 && number(build, "looksFound") >= 1,
        "the notice looked and found the step: {record}"
    );
    let below: &Vec<serde_json::Value> = build["below"]
        .as_array()
        .unwrap_or_else(|| panic!("no programs below the step: {record}"));
    let sleeping: &serde_json::Value = below
        .iter()
        .find(|program| {
            return program["name"] == "sleep";
        })
        .unwrap_or_else(|| panic!("the stand-in's sleep is not named below the step: {record}"));
    let slept: u64 = number(sleeping, "seenMs");
    assert!(
        slept >= (SLOW_STEP_SECONDS - 1) * 1000,
        "the sleep ran {SLOW_STEP_SECONDS} s: {record}"
    );
    assert!(
        slept <= SLOW_STEP_SECONDS * 1000,
        "the sleep cannot be seen longer than it ran: {record}"
    );
    remove_settled(&fixture);
}

/// The record names each stretch of the build phase that no Git child covered,
/// so a build that spent its time before the first step says where.
/// Why:
///  The records of 2026-11-09 held builds of 63 444 ms and 141 560 ms whose longest step was tens of milliseconds.
///  The shadow repository's creation is in-process filesystem work,
/// so no step named it and no field explained the build.
///  `doc/planning/cli-git-commit-latency-under-many-agents.md` holds the reading
///  in its section on what the build phase waits on.
///  The creation's stretches are the ones a slow build must name,
///  and they are only reached when Git builds the commit.
///  A configuration key the service does not embed asks for that.
/// What it catches that `main`'s control does not:
///  an overlap of the stretches (`main`'s control was green in 3 of 3 runs);
///  an overstatement of the scratch step from 10 ms up,
///  where `main`'s fixed 12 ms let an overstatement of 6 to 14 ms pass and went red only at 20
///  (6 ms was red in one of two records);
///  and an understatement of `buildMs` big enough to empty the window,
///  which the selection assertion catches (8 ms did,
///  on a build of about 11 ms),
///  and the accounting catches once a longer build is planted
///  (8 and 12 ms red against a 40 ms stretch,
///  3 and 6 ms green).
/// What it does not catch,
/// on this file as on `main`'s control:
///  a Git child split by a build seam while the child is shorter than the build's uncovered time plus
///  `WINDOW_ORIGIN_ROUNDING_MS`,
///  because the stretches after a seam count the child's whole time as their own while the child states it again
///  (a seam at 3 ms passed in the natural child of about 3 ms,
///  and failed once the child was about 11 ms);
///  and a stretch noted twice at natural size,
///  where what it adds stays under that slack (at most 1 ms over in three runs).
/// The build's uncovered time is `buildMs` less what the record states of it,
/// 3 to 5 ms in the 17 clean landing records of the second integration pass,
/// whose merge was `a33a1a6d16` at 2026-11-22T21:15:49-05:00.
#[test]
fn the_record_names_every_stretch_of_the_build_phase() {
    let fixture: Fixture = fixture("timing-build-parts");
    let repo: PathBuf = base_repository(&fixture);
    git_text(&fixture, &repo, &["config", "commit.verbose", "false"]);
    let name: String = format!("timing-build-parts-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let found: Vec<serde_json::Value> = records(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    let record: &serde_json::Value = &found[0];
    println!("TIMING RECORD (build parts): {record}");
    let parts: &serde_json::Map<String, serde_json::Value> = record["buildParts"]
        .as_object()
        .unwrap_or_else(|| panic!("the record has no build parts: {record}"));
    // Every stretch of the build the command ran is stated by the name the wrapper compiled into it, and the creation's own
    //  stages are among them: no name here is a path, a message or an option value.
    for required in [
        "branch",
        "request",
        "shadow skeleton",
        "shadow config",
        "shadow links",
        "shadow conclusion",
        "shadow refs",
        "client build",
        "commit read back",
    ] {
        assert!(
            parts.contains_key(required),
            "the build states {required}: {record}"
        );
    }
    for (part, figure) in parts {
        assert!(
            !part.contains('/') && !part.contains(MESSAGE) && !part.contains('='),
            "a part name is what the wrapper does: {part}"
        );
        assert!(
            figure["ms"].is_u64() && figure["calls"].is_u64(),
            "{part}: {figure}"
        );
        assert!(
            number(figure, "ms") <= number(record, "buildMs"),
            "{part} lies inside the build phase: {record}"
        );
    }
    // The Git children are recorded apart, so the stretches and the steps together are no more than the build itself.
    assert_eq!(
        number(record, "attempts"),
        1,
        "one build states one window: {record}"
    );
    let steps: Vec<&serde_json::Value> = steps_inside_the_build(record);
    // A frame that moved would empty the window, and an empty selection passes the accounting assertion by adding nothing.
    assert!(
        steps.iter().any(|step| {
            return step["name"].as_str() == Some("git commit");
        }),
        "the window holds the scratch commit the build ran: {record}"
    );
    let steps_in_build: u64 = steps_ms(steps.as_slice());
    let stated: u64 = parts
        .values()
        .map(|figure| {
            return number(figure, "ms");
        })
        .sum();
    assert!(
        stated + steps_in_build <= number(record, "buildMs") + WINDOW_ORIGIN_ROUNDING_MS,
        "the stretches and steps lie inside the build ({} + {steps_in_build} of {}): {record}",
        stated,
        number(record, "buildMs")
    );
    assert_eq!(record["buildPartsDropped"], 0, "{record}");
    remove_settled(&fixture);
}

/// The seconds the ceiling of the scratch commit is set to in the control of a stopped build:
/// far below the stand-in's sleep,
/// so the stop ends the step and the record still has the build's time to state.
const STOP_CEILING_SECONDS: &str = "2";

/// A commit whose build is stopped inside its scratch `git commit` still states the build's time,
/// and names the stretch the stop happened in.
/// Why:
///  The record used to add a build's time only on the way out of the build,
/// and a stop inside it left through the error path:
/// a stopped record of the live log held `buildMs` 0 and 70 434 ms of time no phase covered,
/// while its shadow's steps began 70 s after its preparation had ended.
///  The stop's words and the exit code are the ones the ceiling's control states;
/// what this one adds is what the record says about the time.
/// What it catches that `main`'s control does not:
///  an overlap of the stretches (`main`'s control was green in 3 of 3 runs);
///  an understatement of `buildMs` from 8 to 30 ms
///  (`main`'s control was green at 8 and 12 ms),
///  where 100 ms fails `the stopped build states its time` first;
///  and an overstatement of the scratch step from 10 ms up,
///  where `main`'s fixed 12 ms let an overstatement of 10 or 14 ms pass and went red only at 20.
/// What it catches as `main`'s control does:
///  a Git child split by a build seam,
///  seams tried at 3 or 10 or 500 ms into its 2 s scratch commit all failing this accounting.
/// What it does not catch,
/// on this file as on `main`'s control:
///  a stretch noted twice at natural size,
///  where what it adds stays under the build's uncovered time plus `WINDOW_ORIGIN_ROUNDING_MS`
///  (caught in one of three runs,
///  at 2 ms over;
///  1 and -1 ms over passed),
///  and an understatement under the same slack (3 ms passed).
/// The build's uncovered time is `buildMs` less what the record states of it,
/// 3 to 5 ms in 16 of the 17 clean stopped records of the second integration pass,
/// whose merge was `a33a1a6d16` at 2026-11-22T21:15:49-05:00,
/// and 12 ms in the other.
/// Its selection is asserted exactly,
/// as `["git commit"]`,
/// which is stricter than the bound:
/// a right record in which a preparation step that ran under two milliseconds began inside the origin band
/// would fail that assertion while the accounting passes it,
/// and in the 17 clean stopped records of the second integration pass,
/// whose merge was `a33a1a6d16` at 2026-11-22T21:15:49-05:00,
/// the last preparation step began 5 to 11 ms before the window's start.
#[test]
fn a_build_stopped_in_its_scratch_commit_still_states_its_time() {
    let fixture: Fixture = fixture("timing-build-stopped");
    let repo: PathBuf = base_repository(&fixture);
    git_text(&fixture, &repo, &["config", "commit.verbose", "false"]);
    let name: String = format!("timing-build-stopped-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command =
        commit_a_command(&fixture, &repo, runtime_for(name.as_str()).as_path());
    let mut path: std::ffi::OsString =
        slow_commit_git(&fixture, BEYOND_THE_CEILING_SECONDS).into_os_string();
    path.push(":");
    path.push(fixture.root.join("bin"));
    command.env("PATH", path).env(
        git_policy_cli::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_ceiling::SCRATCH_CEILING_VARIABLE,
        STOP_CEILING_SECONDS,
    );
    let served = observe(&mut command, b"");
    let stderr: String = String::from_utf8_lossy(&served.stderr).into_owned();
    assert_eq!(served.code, Some(1), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing was committed"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the stopped commit wrote no record"));
    println!("TIMING RECORD (build stopped): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    // The step was ended at its ceiling, so the build held at least that long; before the change this was 0 and the whole
    //  stretch was `otherMs`.
    let ceiling: u64 = STOP_CEILING_SECONDS
        .parse::<u64>()
        .expect("the control's ceiling")
        * 1000;
    assert!(
        number(record, "buildMs") >= ceiling - ROUNDING_MS,
        "the stopped build states its time: {record}"
    );
    assert!(
        number(record, "otherMs") < number(record, "buildMs"),
        "the build's time is not left to no phase: {record}"
    );
    let parts: &serde_json::Map<String, serde_json::Value> = record["buildParts"]
        .as_object()
        .unwrap_or_else(|| panic!("the record has no build parts: {record}"));
    assert!(
        parts.contains_key("client build"),
        "the stop happened in the client's build: {record}"
    );
    // The step the ceiling ended is recorded apart, so the stretch around it is the time the build spent outside that step.
    assert_eq!(
        number(record, "attempts"),
        1,
        "one build states one window: {record}"
    );
    let steps: Vec<&serde_json::Value> = steps_inside_the_build(record);
    // A frame that moved would empty the window, and an empty selection passes the accounting assertion by adding nothing.
    let names: Vec<&str> = steps
        .iter()
        .map(|step| {
            return step["name"].as_str().unwrap_or_default();
        })
        .collect();
    assert_eq!(
        names,
        ["git commit"],
        "the window holds the scratch commit the build ran and no step before it: {record}"
    );
    let steps_in_build: u64 = steps_ms(steps.as_slice());
    let stated: u64 = parts
        .values()
        .map(|figure| {
            return number(figure, "ms");
        })
        .sum();
    assert!(
        stated + steps_in_build <= number(record, "buildMs") + WINDOW_ORIGIN_ROUNDING_MS,
        "the stretches and steps lie inside the stopped build ({} + {steps_in_build} of {}): {record}",
        stated,
        number(record, "buildMs")
    );
    remove_settled(&fixture);
}

/// A commit that a Git step refused states which step failed and the status it exited with,
/// so a machine failure can be told from a refusal of the content the command named.
/// Why:
///  The stopped records of the live log stood at exit 2 inside the preparation,
///  and nothing in them said whether a policy had refused content or the host had failed:
///  one shape ended in the two `git add` starts the explicit-path staging makes and named no reason.
///  The refusal is Git's own,
/// so the status the record states is the one the same command line exits with here,
/// measured rather than assumed.
/// The input is a tracked file this user may not read:
///  an explicit-path commit stages a named file with `git add --`,
///  and that start is the one Git refuses.
/// A pathspec matching nothing is no longer a Git step's refusal:
///  `commit_pathspec_matching_nothing.rs` makes it the caller's input error,
///  refused before any step starts,
///  with a finding of its own (`binary_commit_tests.rs`).
#[test]
fn a_commit_stopped_by_a_failing_git_step_states_the_step_and_its_status() {
    let fixture: Fixture = fixture("timing-stop-step");
    let repo: PathBuf = base_repository(&fixture);
    // A tracked file the worktree holds, which this process may not read: `git add -- a.txt` cannot index what it cannot
    //  open, and nothing about the request is the caller's input error.
    std::fs::write(repo.join("a.txt"), b"edit by the timing stop control\n").expect("a.txt");
    let mut closed: std::fs::Permissions = std::fs::metadata(repo.join("a.txt"))
        .expect("a.txt")
        .permissions();
    closed.set_mode(0o000);
    std::fs::set_permissions(repo.join("a.txt"), closed)
        .expect("a.txt with no permission of its own");
    let name: String = format!("timing-stop-step-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let refused = crate::support_running_a_command_and_reading_the_answer::run_direct(
        &fixture,
        &repo,
        &["add", "--", "a.txt"],
    );
    let status: i64 = i64::from(refused.code.expect("Git's own status"));
    assert_ne!(status, 0, "Git refuses a file it may not read");
    let mut command: Command =
        wrapped_commit(&fixture, &repo, &["commit", "-m", MESSAGE, "--", "a.txt"]);
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    let served = observe(&mut command, b"");
    let stderr: String = String::from_utf8_lossy(&served.stderr).into_owned();
    assert_eq!(served.code, Some(2), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing was committed"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the stopped commit wrote no record"));
    println!("TIMING RECORD (stopped by a step): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    assert_eq!(record["exitCode"], 2, "{record}");
    assert_eq!(record["stop"]["kind"], "git-step", "{record}");
    assert_eq!(record["stop"]["step"], "git add", "{record}");
    assert_eq!(
        record["stop"]["status"], status,
        "the record states Git's own status: {record}"
    );
    // The step the reason names is the last one the command started, so the reason and the steps agree.
    let steps: &Vec<serde_json::Value> = record["steps"]
        .as_array()
        .unwrap_or_else(|| panic!("the record has no steps: {record}"));
    assert_eq!(
        steps.last().map(|step| {
            return step["name"].clone();
        }),
        Some(serde_json::Value::from("git add")),
        "{record}"
    );
    remove_settled(&fixture);
}

/// A commit that a policy refused states the policy that refused it,
/// so a content verdict is never read as a machine failure.
/// Why:
///  The stopped and ended records of the live log named their exit code only,
/// and a policy that correctly refused content read exactly like the host failing.
#[test]
fn a_commit_refused_by_a_policy_states_the_policy() {
    let fixture: Fixture = fixture("timing-stop-policy");
    let repo: PathBuf = base_repository(&fixture);
    // A candidate holding a string the scanner's rules name is what `security/forbidden-strings` refuses at error severity,
    //  and that policy runs only where the repository's own configuration names it.
    let needle: String = ["PLANTED", "TIMING", "NEEDLE"].join("_");
    std::fs::write(repo.join("a.txt"), format!("first\n{needle}\n")).expect("a.txt");
    std::fs::create_dir(repo.join("rules")).expect("rules directory");
    std::fs::write(repo.join("rules/private.txt"), format!("{needle}\n")).expect("rules");
    std::fs::write(
        repo.join(git_policy_cli::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME),
        "{ \"policies\": { \"security/forbidden-strings\": [\"error\", { \"builtinRules\": false, \"rulesFile\": \"rules/private.txt\" }] } }\n",
    )
    .expect("configuration");
    let name: String = format!("timing-stop-policy-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command =
        wrapped_commit(&fixture, &repo, &["commit", "-m", MESSAGE, "--", "a.txt"]);
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    let served = observe(&mut command, b"");
    let stderr: String = String::from_utf8_lossy(&served.stderr).into_owned();
    assert_eq!(served.code, Some(1), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing was committed"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the refused commit wrote no record"));
    println!("TIMING RECORD (stopped by a policy): {record}");
    assert_eq!(record["outcome"], "ended", "{record}");
    assert_eq!(record["stop"]["kind"], "policy", "{record}");
    assert_eq!(
        record["stop"]["policy"], "security/forbidden-strings",
        "{record}"
    );
    remove_settled(&fixture);
}

/// The whole milliseconds two records' figures may differ from a hold both measured,
/// because each figure is cut to whole milliseconds on its own.
/// The two accounting controls derive their own bound from the one place a cut can raise their sum
/// (`WINDOW_ORIGIN_ROUNDING_MS`),
/// so this number decides the wait for a foreign holder,
/// the phase beside it,
/// and the stopped control's lower bound on `buildMs`,
///  which an understatement passes unless it leaves `buildMs` under that bound
///  (25 and 30 ms passed it as on `main`,
///  and 100 ms failed it).
/// The runs are those of the second integration pass,
/// whose merge was `a33a1a6d16` at 2026-11-22T21:15:49-05:00.
const ROUNDING_MS: u64 = 12;

/// What:
///  The whole milliseconds the build's window begins and ends at,
///  counted from the command's start.
/// Why:
///  `offsetMs` counts from the command's start,
///  and the route and the preparation are the two phases that precede the build (`CommitTiming::other`).
///  A window read from `prepareMs` alone therefore began a route's length early,
///  and counted the preparation's last steps inside the build while `prepareParts` already states their time in
///  `childrenMs`:
///  that is the excess of the whole gate of 2026-11-22,
///  whose record was kept (issue 6346);
///  the gate of 2026-11-21 on the same assertion kept no line,
///  so its cause is inferred and not shown.
///  A record of more than one build (`attempts` above 1) is several windows separated by further preparations,
///  which no single pair states,
///  so every control that reads this states one attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildWindow = (record) => [record.routeMs + record.prepareMs, record.routeMs + record.prepareMs + record.buildMs];
/// ```
fn build_window(record: &serde_json::Value) -> (u64, u64) {
    let began: u64 = number(record, "routeMs") + number(record, "prepareMs");
    return (began, began + number(record, "buildMs"));
}

/// The Git steps that began inside a window of the command's own milliseconds,
/// `from` until `to`.
fn steps_within(
    record: &serde_json::Value,
    from: u64,
    to: u64,
) -> Vec<&serde_json::Value> {
    return record["steps"]
        .as_array()
        .unwrap_or_else(|| panic!("the record has no steps: {record}"))
        .iter()
        .filter(|step| {
            let offset: u64 = number(step, "offsetMs");
            return offset >= from && offset < to;
        })
        .collect();
}

/// The Git steps that began inside the build's window.
fn steps_inside_the_build(record: &serde_json::Value) -> Vec<&serde_json::Value> {
    let (from, to): (u64, u64) = build_window(record);
    return steps_within(record, from, to);
}

/// The whole milliseconds a list of steps states.
fn steps_ms(steps: &[&serde_json::Value]) -> u64 {
    return steps
        .iter()
        .map(|step| {
            return number(step, "durationMs");
        })
        .sum();
}

/// What:
///  The whole milliseconds by which a build's accounting may pass the build's own figure.
/// Why:
///  Every figure the accounting sums is a duration cut to whole milliseconds on its own
///  (`commit_build_part_durations.rs`,
///  `transaction_step_durations.rs`,
///  `CommitTiming::line`),
///  and a cut never raises a sum:
///  a stretch's `ms` and `childrenMs` are two cuts of one duration whose sum can only fall below it,
///  so a right record states the build's parts and the steps that began in them at `buildMs` or under it.
///  The one figure whose cut can add is the window's origin:
///  `routeMs + prepareMs` is two cuts,
///  so it begins the window less than two milliseconds before the build did,
///  and a step wrongly selected there is one the preparation had awaited,
///  so it ended before the preparation did,
///  ran in less than those two milliseconds,
///  and states at most one whole one.
const WINDOW_ORIGIN_ROUNDING_MS: u64 = 1;

/// The record of the whole gate of 2026-11-22T17:35:47-05:00,
/// kept to the fields a build's accounting reads.
/// Why:
///  Its assertion printed `the stretches and steps lie inside the stopped build (34 + 2071 of 2086)`,
///  and the sums are `a_preparations_last_steps_are_not_counted_inside_the_build`'s subject.
/// The whole journal line is in cause K of `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`;
/// `gh issue view 6346` quotes excerpts of it,
/// not every byte.
const STOPPED_RECORD_OF_THE_2026_11_22_GATE: &str = r#"{"routeMs":101,"prepareMs":111,"buildMs":2086,"attempts":1,
"prepareParts":{"index":{"ms":11,"calls":1,"childrenMs":12},"policies":{"ms":29,"calls":1,"childrenMs":36}},
"buildParts":{"branch":{"ms":0,"calls":1,"childrenMs":0},"message":{"ms":0,"calls":1,"childrenMs":0},
"amend tree":{"ms":0,"calls":1,"childrenMs":0},"fitting request":{"ms":0,"calls":1,"childrenMs":0},
"request":{"ms":0,"calls":1,"childrenMs":0},"shadow":{"ms":0,"calls":1,"childrenMs":0},
"shadow hand-out":{"ms":8,"calls":1,"childrenMs":0},"shadow pool":{"ms":2,"calls":1,"childrenMs":0},
"shadow skeleton":{"ms":6,"calls":1,"childrenMs":0},"shadow config":{"ms":3,"calls":1,"childrenMs":0},
"shadow links":{"ms":6,"calls":1,"childrenMs":0},"shadow conclusion":{"ms":3,"calls":1,"childrenMs":0},
"shadow refs":{"ms":5,"calls":1,"childrenMs":0},"client build":{"ms":1,"calls":1,"childrenMs":2023}},
"steps":[{"name":"git version","offsetMs":4,"durationMs":86},{"name":"git add","offsetMs":120,"durationMs":12},
{"name":"git rev-parse","offsetMs":153,"durationMs":36},{"name":"git commit","offsetMs":250,"durationMs":2023}]}"#;

/// A record whose route phase is long enough to hide the preparation's last steps keeps them out of the build's accounting,
/// and the bound is the window origin's own,
/// not a count of figures.
/// Why:
///  The gate of 2026-11-22T17:35:47-05:00 failed
///  `a_build_stopped_in_its_scratch_commit_still_states_its_time` by 7 ms with this record:
///  its preparation spans 101 to 212 ms,
///  so `git add` (12 ms,
///  begun 19 ms into it) and `git rev-parse` (36 ms,
///  begun 52 ms into it) began before the build did,
///  and a window read from `prepareMs` counted their time a second time;
///  `prepareParts` already states those milliseconds under `index` and `policies`.
///  Read from the route and the preparation both,
///  the build's steps are `git commit` alone,
///  and the failure's excess is larger than the origin's own cut can explain,
///  so rounding is not its cause.
#[test]
fn a_preparations_last_steps_are_not_counted_inside_the_build() {
    let record: serde_json::Value =
        serde_json::from_str(STOPPED_RECORD_OF_THE_2026_11_22_GATE).expect("the gate's record");
    let parts: &serde_json::Map<String, serde_json::Value> = record["buildParts"]
        .as_object()
        .expect("the record's build parts");
    let stated: u64 = parts
        .values()
        .map(|figure| {
            return number(figure, "ms");
        })
        .sum();
    let steps: Vec<&serde_json::Value> = steps_inside_the_build(&record);
    let steps_in_build: u64 = steps_ms(steps.as_slice());
    assert_eq!(
        steps
            .iter()
            .map(|step| {
                return step["name"].as_str().unwrap_or_default();
            })
            .collect::<Vec<&str>>(),
        ["git commit"],
        "the build's steps are the ones it began: {record}"
    );
    assert!(
        stated + steps_in_build <= number(&record, "buildMs") + WINDOW_ORIGIN_ROUNDING_MS,
        "the stretches and steps lie inside the build ({} + {steps_in_build} of {}): {record}",
        stated,
        number(&record, "buildMs")
    );
    // Each preparation step began before the window, and the part that ran it states that step's own time.
    let began: u64 = build_window(&record).0;
    for (part, name) in [("index", "git add"), ("policies", "git rev-parse")] {
        let found: &serde_json::Value = record["steps"]
            .as_array()
            .expect("the record's steps")
            .iter()
            .find(|step| {
                return step["name"].as_str() == Some(name);
            })
            .unwrap_or_else(|| panic!("the record has no {name}: {record}"));
        assert!(
            number(found, "offsetMs") < began,
            "{name} began before the build did: {record}"
        );
        assert_eq!(
            number(&record["prepareParts"][part], "childrenMs"),
            number(found, "durationMs"),
            "{part} states the time {name} ran: {record}"
        );
    }
    // The reading this control replaces: the window began at `prepareMs`, so it counted the preparation's steps again,
    //  and what it states passes even the origin's own bound.
    let prepare_ms: u64 = number(&record, "prepareMs");
    let from_the_preparation: Vec<&serde_json::Value> =
        steps_within(&record, prepare_ms, prepare_ms + number(&record, "buildMs"));
    assert!(
        from_the_preparation.len() > steps.len(),
        "the old window counts the preparation's steps: {record}"
    );
    assert!(
        stated + steps_ms(from_the_preparation.as_slice())
            > number(&record, "buildMs") + WINDOW_ORIGIN_ROUNDING_MS,
        "the failure's excess passes even the origin's own bound, so it is no rounding: {record}"
    );
}

/// Whether the wait for a foreign holder accounts for the rest of the hold.
/// The hold had lasted `age_ms` when the service first looked at the lock (it measures that itself,
/// from the lock's own age) and ended when the wait ended,
/// so on any host the wait is at least what was left of the hold.
fn wait_covers_the_hold(
    wait_ms: u64,
    age_ms: u64,
    hold_ms: u64,
) -> bool {
    return wait_ms + age_ms + ROUNDING_MS >= hold_ms;
}

/// Whether a phase lies beside the wait and not inside it:
/// the phase and the wait fit in the whole they are both part of.
fn phase_lies_beside_the_wait(
    phase_ms: u64,
    wait_ms: u64,
    whole_ms: u64,
) -> bool {
    return phase_ms + wait_ms <= whole_ms + ROUNDING_MS;
}

/// A host that is slow for one phase (an object write of 2.7 s) and that delays the wait's start (a long preparation) breaks
///  neither bound:
/// the wait still covers what is left of the hold,
/// and the slow phase still lies beside it.
#[test]
fn a_slow_phase_and_a_late_wait_do_not_break_the_attribution() {
    let hold: u64 = 4_000;
    let wait: u64 = 2_100;
    let age: u64 = 1_900;
    assert!(
        wait_covers_the_hold(wait, age, hold),
        "the wait began {age} ms into a hold of {hold} ms"
    );
    assert!(
        phase_lies_beside_the_wait(2_681, wait, 2_681 + wait + 50),
        "a slow phase is not the wait"
    );
}

/// A wait that is shorter than what was left of the hold means the time went to another phase;
/// a phase that overlaps the wait is counted twice.
#[test]
fn a_wait_that_lost_time_or_a_phase_that_overlaps_it_is_caught() {
    assert!(
        !wait_covers_the_hold(500, 300, 4_000),
        "3.2 s of the hold went to no wait"
    );
    assert!(
        !phase_lies_beside_the_wait(3_000, 2_000, 4_000),
        "3 s and 2 s do not fit in 4 s"
    );
}

/// How many holds the wrapped commit is stalled for after the foreign commit took the lock in the control of a late commit:
/// a loaded host delays the commit for longer than a stand-in that keeps the lock for a fixed time lasts
///  (a failing run at a load average of 38 to 44 spent 6760 ms in one phase against a hold of 4000 ms).
const STALL_HOLDS: u64 = 2;

/// A foreign commit holds the index lock while the wrapped commit lands:
/// the service's line puts the time in the wait for the lock and names the holder,
/// the wait lies inside the time the wrapper's record gives the answer,
/// and no other phase of either comes near it.
/// The foreign commit lets go only after the wrapped commit has said it is waiting for it,
/// so the outcome does not depend on how fast the host runs the wrapped commit.
#[test]
fn a_commit_that_waits_for_a_foreign_index_holder_is_attributed_to_that_wait() {
    attributes_the_wait_for_a_foreign_index_holder("timing-lock", Duration::ZERO);
}

/// The same claim when the host stalls the wrapped commit after the foreign commit took the lock:
/// however late the wrapped commit reaches the lock,
/// the holder is still there and the wait is attributed to it.
#[test]
fn a_commit_that_reaches_a_foreign_index_holder_late_is_attributed_to_that_wait() {
    attributes_the_wait_for_a_foreign_index_holder(
        "timing-lock-late",
        Duration::from_secs(STALL_HOLDS * u64::from(HOLD_SECONDS)),
    );
}

/// Runs the claim of the two controls:
/// a wrapped commit starts `stall` after the foreign commit took the lock,
/// and the foreign commit lets go `HOLD_SECONDS` after the wrapped commit's first notice that it waits for it.
fn attributes_the_wait_for_a_foreign_index_holder(
    control: &str,
    stall: Duration,
) {
    let fixture: Fixture = fixture(control);
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("{control}-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let (mut holder, release): (Child, PathBuf) =
        foreign_commit_until_released(&fixture, &repo, HOLD_SECONDS);
    std::thread::sleep(stall);
    // The service's first notice that the commit waits for a holder it proved alive names the holder's process; the foreign
    //  commit lets go only after that line, so it is there for the wait however late the wrapped commit reaches the lock.
    let waiting_for_holder: String = format!("waiting for PID {}", holder.id());
    let served: Watched = watch_notices(
        &mut commit_a_command(&fixture, &repo, runtime_for(name.as_str()).as_path()),
        waiting_for_holder.as_str(),
        1,
        || {
            std::fs::write(&release, b"").expect("the foreign commit is told to let go");
        },
    );
    // What: the foreign commit's standard error is read to its end on a thread of its own.
    // Why:  a commit that writes more than a pipe holds would be blocked by this thread's own wait, and the pipe must be
    //       read while the holder runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = drain(holder.stderr);
    // ```
    let (said, _ended) = draining(holder.stderr.take().expect("piped standard error"));
    // What: `wait_within` waits for the foreign commit under `PATIENCE` and ends it at that bound, answering its status.
    // Why:  `wait_with_output` waits for the child with no end, and this control reads the status and the text alone;
    //       `PATIENCE` is the deadline the controls of this file give the holder they start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(holder, PATIENCE);
    // ```
    let status: std::process::ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(holder, PATIENCE)
            .expect("the foreign commit ends within the patience of this file");
    assert!(
        status.success(),
        "{}",
        String::from_utf8_lossy(
            said.lock()
                .expect("the bytes of the holder's standard error")
                .as_slice()
        )
    );
    assert_eq!(served.code, Some(0), "{}", served.stderr);
    let answered: Vec<String> = lines_of_once_written(&places.log, "answered", 1);
    assert_eq!(answered.len(), 1, "{answered:?}");
    let line: &str = answered[0].as_str();
    println!("SERVICE ANSWER (held index): {line}");
    let lock_wait: u64 = ms_of(line, "lock_wait_ms");
    let hold_ms: u64 = u64::from(HOLD_SECONDS) * 1_000;
    assert!(
        line.contains("lock_holder=\"Process "),
        "the holder is named: {line}"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found.last().expect("the wrapped commit's record");
    println!("TIMING RECORD (held index): {record}");
    // The hold after the notice lasts `HOLD_SECONDS` and the wait began at or before the notice, so the wait covers the hold;
    //  the lock was already `age_ms` old at the first look, which only loosens the bound.
    let age_at_first_look: u64 = ms_of(line, "age_ms");
    assert!(
        wait_covers_the_hold(lock_wait, age_at_first_look, hold_ms),
        "the wait for the lock is what was left of the hold ({hold_ms} ms) after {age_at_first_look} ms: {line}"
    );
    // A phase that is slow on a slow host still lies beside the wait: the two fit in the whole they are parts of.
    let landing_total: u64 = ms_of(line, "landing_ms");
    for other in [
        "reads_ms",
        "objects_ms",
        "journal_ms",
        "ref_ms",
        "index_update_ms",
    ] {
        assert!(
            phase_lies_beside_the_wait(ms_of(line, other), lock_wait, landing_total),
            "{other} is not what the time went to: {line}"
        );
    }
    for other in ["read_ms", "queued_ms", "settle_ms", "answer_ms"] {
        assert!(
            phase_lies_beside_the_wait(ms_of(line, other), lock_wait, ms_of(line, "total_ms")),
            "{other} is not what the time went to: {line}"
        );
    }
    assert!(
        number(record, "answerWaitMs") >= lock_wait,
        "the wrapper waited at least as long as the service did for the lock: {record}"
    );
    for other in [
        "prepareMs",
        "buildMs",
        "provisionMs",
        "afterLandingMs",
        "gateMs",
        "handoffMs",
        "reachMs",
    ] {
        assert!(
            phase_lies_beside_the_wait(
                number(record, other),
                number(record, "answerWaitMs"),
                number(record, "totalMs")
            ),
            "{other} is not what the time went to: {record}"
        );
    }
    assert!(
        number(record, "waitingNotices") >= 1,
        "the service told the wrapper it was waiting: {record}"
    );
    // The record states the landing's own figures, which the service cannot put anywhere else: the reads it names, the time it
    //  held the index, and each of its syncs with the time of each.
    let landing: &serde_json::Value = &record["landing"];
    assert!(
        landing.is_object(),
        "the answer carries the landing's figures into the record: {record}"
    );
    assert!(
        landing["readsMs"].is_u64() || landing["readsMs"].is_i64() || landing["readsMs"].is_f64(),
        "{record}"
    );
    assert!(landing["reads"].is_object(), "{record}");
    assert!(landing["lockHoldMs"].is_number(), "{record}");
    assert!(landing["syncs"].is_array(), "{record}");
    assert_eq!(
        record["lockHolderKind"], "proven-alive",
        "the record says what kind of holder the wait was for: {record}"
    );
    // The wait is written down when it ends, with what it found: the foreign commit has the lock open.
    let waited: Vec<String> = lines_of(&places.log, "waited for the index lock");
    assert_eq!(waited.len(), 1, "{waited:?}");
    println!("SERVICE WAIT (held index): {}", waited[0]);
    assert!(
        waited[0].contains(" result=taken ") && ms_of(waited[0].as_str(), "lock_looks") >= 1,
        "{}",
        waited[0]
    );
    // Native `git commit` keeps its lock without a descriptor through its hooks, so the holder is proven by its PID file and
    //  the lock is described as one with no service marker.
    assert!(
        waited[0].contains("lock_found=\"foreign no-marker"),
        "the holder is described: {}",
        waited[0]
    );
    assert!(
        wait_covers_the_hold(
            ms_of(waited[0].as_str(), "lock_place_ms"),
            ms_of(waited[0].as_str(), "age_ms"),
            hold_ms
        ),
        "the wait for the holder is timed apart from the flush: {}",
        waited[0]
    );
    assert!(
        line.contains("lock_found=") && line.contains(" lock_stage_ms="),
        "the answer carries it too: {line}"
    );
    remove_settled(&fixture);
}

/// Every line the service writes states its own time at its end,
/// so a journal that receives it late does not move the event.
/// The time is the wall clock of the event:
/// the answer to the commit falls between the moments before and after the commit,
/// and every line falls between the start and the moment the log was read,
/// because work the service finishes after it answered
/// (the rules warm on the blocking pool) can end after the commit returned.
#[test]
fn every_service_line_states_the_time_of_its_event() {
    let fixture: Fixture = fixture("timing-stamps");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-stamps-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let before: u128 = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis();
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let after: u128 = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis();
    let text: String = std::fs::read_to_string(&places.log).expect("service log");
    let read_at: u128 = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| {
            return line.starts_with(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::LOG_PREFIX);
        })
        .collect();
    assert!(lines.len() >= 3, "started, ready, answered: {text}");
    let mut answers: usize = 0;
    for line in lines {
        let stamp: u128 = line
            .rsplit_once(" at_ms=")
            .unwrap_or_else(|| panic!("no time at the end of {line}"))
            .1
            .parse::<u128>()
            .unwrap_or_else(|_| panic!("no number in {line}"));
        assert!(
            stamp >= before && stamp <= read_at,
            "{stamp} is not between {before} and the read at {read_at}: {line}"
        );
        let event: &str = line
            .strip_prefix(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::LOG_PREFIX)
            .unwrap_or(line);
        if event.starts_with("answered ") {
            answers += 1;
            assert!(
                stamp <= after,
                "the answer {stamp} is stamped after the commit returned at {after}: {line}"
            );
        }
    }
    assert_eq!(answers, 1, "one answer for one commit: {text}");
    remove_settled(&fixture);
}

/// A service of another release answers first:
/// the wrapper asks it to retire,
/// the service says so and exits,
/// the current release is reached,
/// and the record states the retire rounds and both releases in the order they greeted.
#[test]
fn a_commit_that_meets_another_release_records_the_update_and_both_services_log_it() {
    let fixture: Fixture = fixture("timing-update");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-update-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let current_log: PathBuf = fixture.root.join("current.log");
    let instance: String = instance_argument(&repo);
    let retiring: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str(), "--release", OTHER_RELEASE],
    );
    // What the service manager does on the next connection once the old service has exited: start the current one.
    let successor = {
        let socket: PathBuf = places.socket.clone();
        let root: PathBuf = fixture.root.clone();
        let argument: String = instance.clone();
        let log: PathBuf = current_log.clone();
        std::thread::spawn(move || {
            let mut old: Held = retiring;
            let status = exit_of(&mut old, PATIENCE);
            let next: Held = spawn_service(
                root.as_path(),
                &Places {
                    socket,
                    log,
                },
                SAFETY_IDLE_SECONDS,
                &["--instance", argument.as_str()],
            );
            return (status, next);
        })
    };
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let (old_status, _current): (std::process::ExitStatus, Held) =
        successor.join().expect("the successor thread");
    assert!(
        old_status.success(),
        "the old service exited by itself: {old_status:?}"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = &found[0];
    println!("TIMING RECORD (other release): {record}");
    assert!(number(record, "updateRounds") >= 1, "{record}");
    assert_eq!(
        record["releasesSeen"],
        serde_json::Value::from(vec![OTHER_RELEASE, RELEASE])
    );
    assert_eq!(record["answeredByRelease"], RELEASE);
    assert!(
        number(record, "connectTries") > number(record, "updateRounds"),
        "{record}"
    );
    assert!(
        number(record, "startWaitMs") <= number(record, "reachMs"),
        "{record}"
    );
    let retired: Vec<String> = lines_of(&places.log, "retire requested");
    println!(
        "OLD SERVICE: {}",
        std::fs::read_to_string(&places.log).expect("log")
    );
    // The client sends a retire in every round until the old service exits, and the service logs each one it reads; one it
    //  exited before reading is not logged, so the lines are at least one and at most the rounds the record states.
    let rounds: usize = usize::try_from(number(record, "updateRounds")).expect("a small count");
    assert!(
        !retired.is_empty() && retired.len() <= rounds,
        "{retired:?} against {rounds} rounds"
    );
    assert!(
        retired.iter().all(|line| {
            return line.contains(format!("{OTHER_RELEASE:?}").as_str());
        }),
        "{retired:?}"
    );
    let exits: Vec<String> = lines_of(&places.log, "exiting");
    assert_eq!(exits.len(), 1, "{exits:?}");
    assert!(exits[0].contains("reason=retire"), "{}", exits[0]);
    assert_eq!(
        lines_of(&current_log, "answered").len(),
        1,
        "the current release landed it"
    );
    assert_eq!(
        lines_of(&places.log, "answered").len(),
        0,
        "the old release landed nothing"
    );
    remove_settled(&fixture);
}

/// The command `inner` run under `strace`,
/// which writes the calls that create,
/// link,
/// rename or remove a file to `trace`,
/// in the environment and directory of `inner`.
fn traced_for_files(
    inner: &Command,
    trace: &Path,
) -> Command {
    let mut outer: Command = Command::new(strace_program().expect("strace is installed"));
    outer
        .arg("--follow-forks")
        .arg("--quiet")
        .arg("--quiet")
        .arg("--string-limit=4096")
        .arg("--no-abbrev")
        .arg(format!("--output={}", trace.display()))
        .arg("--trace=openat,open,creat,link,linkat,rename,renameat,renameat2,unlink,unlinkat")
        .arg(inner.get_program())
        .args(inner.get_args());
    outer.env_clear();
    for (name, setting) in inner.get_envs() {
        if let Some(text) = setting {
            outer.env(name, text);
        }
    }
    if let Some(directory) = inner.get_current_dir() {
        outer.current_dir(directory);
    }
    return outer;
}

/// The upgrade path a real install takes:
/// a service of release N is retired by a client of release N+1,
/// and the new service lands the commit.
/// The client,
/// with every program it starts,
/// never creates,
/// links,
/// renames or removes the worktree's real `index.lock`,
/// so it holds no lock of its own across the upgrade;
/// the one step that does write that lock is the refresh of a stale index's stat data,
/// and it runs before the request is made and only when the index no longer describes the worktree
/// (`commit_index_stat_staleness.rs`),
/// where this repository's index is one Git has just written;
/// and the service that lands the commit finds the lock free at its first placement (no look at a held lock),
/// so the wait for the lock in an upgrade round is another program's,
/// or the disk's.
/// This is the control for the 5.6 s `lock_wait_ms` of the 0.5.13 upgrade commit.
#[test]
fn a_client_that_updates_the_service_never_takes_the_real_index_lock_and_the_new_service_finds_it_free()
 {
    if !strace_available_or_acknowledged(
        "a_client_that_updates_the_service_never_takes_the_real_index_lock_and_the_new_service_finds_it_free",
    ) {
        return;
    }
    let fixture: Fixture = fixture("timing-upgrade-lock");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-upgrade-lock-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let current_log: PathBuf = fixture.root.join("current.log");
    let instance: String = instance_argument(&repo);
    let retiring: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str(), "--release", OTHER_RELEASE],
    );
    let successor = {
        let socket: PathBuf = places.socket.clone();
        let root: PathBuf = fixture.root.clone();
        let argument: String = instance.clone();
        let log: PathBuf = current_log.clone();
        std::thread::spawn(move || {
            let mut old: Held = retiring;
            let status = exit_of(&mut old, PATIENCE);
            let next: Held = spawn_service(
                root.as_path(),
                &Places {
                    socket,
                    log,
                },
                SAFETY_IDLE_SECONDS,
                &["--instance", argument.as_str()],
            );
            return (status, next);
        })
    };
    std::fs::write(
        repo.join("a.txt"),
        format!("edit by {}\n", std::process::id()),
    )
    .expect("a.txt");
    let mut inner: Command =
        wrapped_commit(&fixture, &repo, &["commit", "-m", MESSAGE, "--", "a.txt"]);
    inner.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()));
    let trace: PathBuf = fixture.root.join("client.trace");
    let served = observe(&mut traced_for_files(&inner, trace.as_path()), b"");
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let (_old_status, _current): (std::process::ExitStatus, Held) =
        successor.join().expect("the successor thread");
    let text: String = std::fs::read_to_string(&trace).expect("the trace");
    let real_lock: String = format!("{}/.git/index.lock\"", repo.display());
    let touching: Vec<&str> = text
        .lines()
        .filter(|line| {
            return line.contains(real_lock.as_str());
        })
        .collect();
    // The positive control: the same trace and the same filter see a program that does take the lock.
    let control_trace: PathBuf = fixture.root.join("control.trace");
    let mut taker: Command = Command::new("/bin/sh");
    taker
        .arg("-c")
        .arg("echo held > \"$0/.git/index.lock\" && rm \"$0/.git/index.lock\"")
        .arg(&repo);
    // What: the traced shell as this control built it, kept in a name so its own line can be read for the wait's bound.
    // Why:  neither the shell nor the `strace` in front of it states a `timeout`, so the bound this wait keeps is the
    //       shared backstop (`SHARED.backstop`, 600 s), and reading the line is how that figure is derived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const traced = tracedForFiles(taker, controlTrace);
    // ```
    let mut traced: Command = traced_for_files(&taker, control_trace.as_path());
    let bound: Duration = line_bound_of(&traced).kept;
    // What: `output_of_within_bound` runs the traced shell on this thread and ends it at `bound`.
    // Why:  `Command::output` waits for the child with no end, so a shell the kernel holds would hold this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = outputOfWithinBound(traced, bound);
    // ```
    let control = output_of_within_bound(&mut traced, bound).expect("the control runs");
    assert!(
        control.status.success(),
        "{}",
        String::from_utf8_lossy(&control.stderr)
    );
    let control_text: String =
        std::fs::read_to_string(&control_trace).expect("the control's trace");
    assert!(
        control_text.lines().any(|line| {
            return line.contains(real_lock.as_str());
        }),
        "the filter sees a program that takes the lock: {control_text}"
    );
    assert!(
        touching.is_empty(),
        "the client touched the real index lock: {touching:?}"
    );
    let answered: Vec<String> = lines_of(&current_log, "answered");
    assert_eq!(answered.len(), 1, "the current release landed it");
    println!("SERVICE ANSWER (upgrade): {}", answered[0]);
    assert!(
        !answered[0].contains(" lock_looks="),
        "the new service found the lock held: {}",
        answered[0]
    );
    assert!(lines_of(&current_log, "waited for the index lock").len() <= 1);
    remove_settled(&fixture);
}

/// The marker files of the lock that sit in the repository's Git directory.
fn marker_files(repo: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(repo.join(".git"))
        .expect("the git directory")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .filter(|name| {
            return name.starts_with("index.lock.cli-git-marker");
        })
        .collect();
    names.sort();
    return names;
}

/// The first commit of a service stages its marker itself and the landing that takes the lock starts the markers of the
/// batches after it,
/// as many as the service keeps made ahead:
/// their flush is the background task's,
/// so it runs while the service is idle,
/// the second and third commits' locks are placed from those files (`lock_stage_kind=pre`),
/// and no more files wait in the Git directory between commits than `MARKERS_MADE_AHEAD`,
/// and none is left when the service retires.
#[test]
fn the_second_commit_of_a_service_finds_its_marker_made_ahead_and_nothing_is_left_when_it_retires()
{
    let fixture: Fixture = fixture("timing-prestage");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-prestage-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let mut service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let runtime: PathBuf = runtime_for(name.as_str());
    for round in 0..3 {
        let served = commit_a(&fixture, &repo, runtime.as_path());
        assert_eq!(
            served.code,
            Some(0),
            "round {round}: {}",
            String::from_utf8_lossy(&served.stderr)
        );
        // The markers of the batches after this one are made while its landing holds the lock and flushed while the service
        //  is idle.
        let began: Instant = Instant::now();
        while marker_files(&repo).len() < MARKERS_MADE_AHEAD {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "round {round}: {:?}",
                marker_files(&repo)
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        // A file on the disk is not yet a marker the next commit places: the making ends when its flush is handed to the
        //  background task, so one more interval with the same files is what says the making has returned.
        let settled: Vec<String> = marker_files(&repo);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(
            marker_files(&repo),
            settled,
            "round {round}: the markers changed while the commit was about to come"
        );
        assert!(
            settled.len() <= MARKERS_MADE_AHEAD,
            "round {round}: no more files wait than the design makes ahead: {settled:?}"
        );
    }
    let answered: Vec<String> = lines_of_once_written(&places.log, "answered", 3);
    assert_eq!(answered.len(), 3, "{answered:?}");
    println!("SERVICE ANSWERS (prestage): {answered:#?}");
    assert!(
        answered[0].contains(" lock_stage_kind=cold "),
        "the first commit has nothing made ahead: {}",
        answered[0]
    );
    assert!(
        answered[1].contains(" lock_stage_kind=pre ")
            && answered[2].contains(" lock_stage_kind=pre "),
        "{answered:?}"
    );
    ask_to_retire(&Bind::Path(places.socket.clone()));
    let status = exit_of(&mut service, PATIENCE);
    assert!(status.success(), "{status:?}");
    assert!(
        marker_files(&repo).is_empty(),
        "the markers made ahead are removed when the service ends: {:?}",
        marker_files(&repo)
    );
    remove_settled(&fixture);
}

/// What:
///  A service the manager stops with `SIGTERM` removes every lock marker it made ahead,
/// as a service that retires does,
/// and the service's own shutdown is what removes them.
/// Why:
///  `SPEC.md` "Removing the lock and what is made durable" says they "are removed when the service ends,
///  whichever way its loop ends",
/// and the signal path ended the process from the runtime's shutdown,
///  where no destructor runs,
/// so every stop left files behind in the Git directory.
#[test]
fn a_service_stopped_by_a_signal_removes_the_marker_it_made_ahead() {
    let fixture: Fixture = fixture("timing-signal-marker");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-signal-marker-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let mut service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let runtime: PathBuf = runtime_for(name.as_str());
    let served: crate::support_observation::Observed = commit_a(&fixture, &repo, runtime.as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    // The markers of the batches after this one are made while its landing holds the lock and flushed while the service
    //  is idle.
    let began: Instant = Instant::now();
    while marker_files(&repo).len() < MARKERS_MADE_AHEAD {
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "{:?}",
            marker_files(&repo)
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let pid: libc::pid_t = libc::pid_t::try_from(service.0.id()).expect("a process number");
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let status = exit_of(&mut service, PATIENCE);
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status:?}");
    assert!(
        lines_of(&places.log, "exiting")[0]
            .contains(format!("reason=signal-{}", libc::SIGTERM).as_str())
    );
    assert!(
        marker_files(&repo).is_empty(),
        "the markers made ahead are removed when the service ends by the signal: {:?}",
        marker_files(&repo)
    );
    remove_settled(&fixture);
}

/// The words of the line a stop writes when it gives up the removal of the markers it made ahead,
/// so every control of that give-up reads one text.
const REMOVAL_GIVEN_UP: &str =
    "stopped: the removal of the markers made ahead was still unfinished after";

/// Wait for a file the service's own step leaves,
/// at most `limit`.
fn wait_for_file(
    path: &Path,
    what: &str,
    limit: Duration,
) {
    let began: Instant = Instant::now();
    while !path.exists() {
        assert!(
            began.elapsed() < limit,
            "the service never {what} ({}): {began:?}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
///  A stop whose last removal does not answer inside its ceiling ends the service by `SIGTERM`,
///  before the last-resort alarm,
///  and says which removal it gave up and who removes what it left.
/// Why:
///  The removal of the markers made ahead is the only step between the line that says the service ends now
///  and the raise of the stop signal that can wait on another thread or in the kernel:
///  it takes the step a making of a marker holds across a file's creation and its write
///  (`waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/marker_of_the_next_batch.rs`).
///  A removal that does not answer there left the end of the service to the alarm,
///  which the release gate met on 2026-11-15
///  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
///  "Cause P":
///  two controls of `binary_service_stop_ends_its_gits` read signal 14 where they expect 15).
///  The making is held by the service's own control point and never released,
///  so nothing but the shutdown's ceiling can end the wait for the removal,
///  and no memory cap is needed for the hold to be there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the making parks in the step; the stop's sweep waits for that step
/// expect(status.signal).toBe(SIGTERM); expect(took).toBeLessThan(LAST_RESORT); expect(log).toMatch(REMOVAL_GIVEN_UP)
/// ```
#[test]
fn a_removal_that_does_not_answer_does_not_hold_the_end_of_a_stopped_service() {
    let fixture: Fixture = fixture("timing-removal-given-up");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-removal-given-up-{}", std::process::id());
    let log_in_memory: LogInMemory = LogInMemory::new();
    let places: Places = Places {
        log: log_in_memory.path(),
        ..places_for(&fixture, name.as_str(), &repo)
    };
    let instance: String = instance_argument(&repo);
    let park: PathBuf = fixture.root.join("making-park");
    let mut service: Held = spawn_service_with_environment(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
        &[(
            git_policy_cli::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_prestage_making_control_window::PARK_VARIABLE,
            park.to_string_lossy().into_owned(),
        )],
    );
    let runtime: PathBuf = runtime_for(name.as_str());
    let served: crate::support_observation::Observed = commit_a(&fixture, &repo, runtime.as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    // The making of the next batches' markers runs beside the landing that started it, and it parks inside the step the
    //  service's last removal takes: the control waits for the service's own file rather than for a clock.
    let mut held: PathBuf = park.clone();
    held.set_file_name(format!(
        "{}.held",
        park.file_name().unwrap_or_default().to_string_lossy()
    ));
    wait_for_file(held.as_path(), "held a making in the step", PATIENCE);
    let pid: libc::pid_t = libc::pid_t::try_from(service.0.id()).expect("a process number");
    let stopped_at: Instant = Instant::now();
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let status: std::process::ExitStatus = exit_of(&mut service, PATIENCE);
    let took: Duration = stopped_at.elapsed();
    let last_resort: Duration =
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::LAST_RESORT;
    let log: String = std::fs::read_to_string(&places.log).expect("service log");
    println!("SERVICE LOG (removal given up): {log}");
    assert_eq!(
        status.signal(),
        Some(libc::SIGTERM),
        "the service's own shutdown ended it, not the last-resort alarm of signal {}: {status:?} after {took:?}",
        libc::SIGALRM
    );
    assert!(
        took < last_resort,
        "the shutdown ended it before the last-resort alarm could: ended after {took:?}"
    );
    let said: Vec<String> = lines_of(&places.log, "stopped: the removal");
    assert_eq!(
        said.len(),
        1,
        "the service says which removal it gave up: {said:?}"
    );
    assert!(said[0].contains(REMOVAL_GIVEN_UP), "{}", said[0]);
    assert!(
        said[0].contains("so the service ends now and leaves them"),
        "and says the service ends now: {}",
        said[0]
    );
    assert!(
        said[0].contains("the next command that takes this index removes them"),
        "and what a person does about it: {}",
        said[0]
    );
    remove_settled(&fixture);
}

/// A service with nothing to do exits after the idle period and says so,
/// with an uptime at least as long as the period.
#[test]
fn a_service_says_it_exits_idle_with_its_uptime() {
    let fixture: Fixture = fixture("timing-idle");
    let name: String = format!("timing-idle-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(name.as_str()).join("monochromatic-git-policy-cli/idle.sock"),
        log: fixture.root.join("idle.log"),
    };
    let mut service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        IDLE_SECONDS.to_string().as_str(),
        &[],
    );
    let status = exit_of(&mut service, PATIENCE);
    assert!(status.success(), "{status:?}");
    let exits: Vec<String> = lines_of(&places.log, "exiting");
    println!("SERVICE EXIT (idle): {}", exits.join("\n"));
    assert_eq!(exits.len(), 1, "{exits:?}");
    assert!(exits[0].contains("reason=idle"), "{}", exits[0]);
    assert!(
        ms_of(exits[0].as_str(), "uptime_ms") >= IDLE_SECONDS * 1_000,
        "{}",
        exits[0]
    );
    remove_settled(&fixture);
}

/// A service asked to retire logs the request and its exit.
#[test]
fn a_service_says_it_retires_when_asked() {
    let fixture: Fixture = fixture("timing-retire");
    let name: String = format!("timing-retire-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(name.as_str()).join("monochromatic-git-policy-cli/retire.sock"),
        log: fixture.root.join("retire.log"),
    };
    let mut service: Held =
        spawn_service(fixture.root.as_path(), &places, SAFETY_IDLE_SECONDS, &[]);
    ask_to_retire(&Bind::Path(places.socket.clone()));
    let status = exit_of(&mut service, PATIENCE);
    assert!(status.success(), "{status:?}");
    println!(
        "SERVICE RETIRE: {}",
        std::fs::read_to_string(&places.log).expect("log")
    );
    assert_eq!(lines_of(&places.log, "retire requested").len(), 1);
    let exits: Vec<String> = lines_of(&places.log, "exiting");
    assert_eq!(exits.len(), 1, "{exits:?}");
    assert!(exits[0].contains("reason=retire"), "{}", exits[0]);
    remove_settled(&fixture);
}

/// The service manager stops a unit with `SIGTERM`:
/// the service writes its last line and still ends from the signal,
/// as it would have with no handler.
#[test]
fn a_service_stopped_by_a_signal_says_so_and_still_dies_of_it() {
    let fixture: Fixture = fixture("timing-signal");
    let name: String = format!("timing-signal-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(name.as_str()).join("monochromatic-git-policy-cli/signal.sock"),
        log: fixture.root.join("signal.log"),
    };
    let mut service: Held =
        spawn_service(fixture.root.as_path(), &places, SAFETY_IDLE_SECONDS, &[]);
    let pid: libc::pid_t = libc::pid_t::try_from(service.0.id()).expect("a process number");
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    let sent: libc::c_int = unsafe { libc::kill(pid, libc::SIGTERM) };
    assert_eq!(sent, 0);
    let status = exit_of(&mut service, PATIENCE);
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status:?}");
    let exits: Vec<String> = lines_of(&places.log, "exiting");
    println!("SERVICE EXIT (signal): {}", exits.join("\n"));
    assert_eq!(exits.len(), 1, "{exits:?}");
    assert!(
        exits[0].contains(format!("reason=signal-{}", libc::SIGTERM).as_str()),
        "{}",
        exits[0]
    );
    remove_settled(&fixture);
}

/// The most one entry's datagram may hold:
/// a Unix datagram is at most sixty-four kilobytes,
/// and the service cuts a message long before that.
const ENTRY_BYTES: usize = 65_536;

/// How long the stand-in's reading thread waits for one entry before it looks at whether it should end.
/// A service writes its entries within milliseconds of the event,
/// and a control then reads them at its own pace,
/// so the wait only decides how soon the thread notices that the stand-in is gone.
const READING_PAUSE: Duration = Duration::from_millis(200);

/// What:
///  A stand-in for the journal's socket,
/// its reading thread,
/// and every entry it has taken.
/// Why:
///   The service sends one datagram per entry and never waits for it,
/// and an entry that finds no room goes to standard error with a `<priority>` prefix
/// (`journald_native::Sink::deliver`),
/// so a stand-in that nothing reads is a queue that fills.
/// On a machine slow enough the entries of one commit filled it,
/// and the service's next entry,
/// the one its upkeep wrote,
///  stood on the error stream where these controls assert nothing would
/// (the gate of 2026-11-15T06:00-05:00,
///  and the same control on the image of the gate before it).
///  The thread reads for as long as the stand-in exists,
/// so the queue always has room and a control reads what the thread took at its own pace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeJournal { taken = []; thread = readForEver(socket, this.taken); received(until) { while (!until(this.taken) && waiting) sleep(5); return this.taken } }
/// ```
struct NativeJournal {
    /// Every entry the stand-in has taken,
    /// oldest first,
    /// as the `NAME=value` maps the protocol writes.
    taken: std::sync::Arc<std::sync::Mutex<Vec<std::collections::BTreeMap<String, String>>>>,
    /// Whether the reading thread should end,
    /// which its control asks for by dropping the stand-in.
    ending: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The thread that reads the socket,
    /// joined when the stand-in is dropped.
    reader: Option<std::thread::JoinHandle<()>>,
}

impl NativeJournal {
    /// What:
    ///  The entries the stand-in has taken so far,
    ///  waiting up to the control's patience for them to satisfy `until`.
    /// Why:
    ///   The reading thread takes an entry when the service sends it,
    /// so a control waits for the entries it means to read rather than for the socket to answer,
    ///  and a wait that ends without them answers what was taken so the failure names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const entries = journal.received((found) => found.some((entry) => entry.MESSAGE.startsWith('answered ')));
    /// ```
    fn received(
        &self,
        until: impl Fn(&[std::collections::BTreeMap<String, String>]) -> bool,
    ) -> Vec<std::collections::BTreeMap<String, String>> {
        let began: Instant = Instant::now();
        loop {
            let found: Vec<std::collections::BTreeMap<String, String>> = self
                .taken
                .lock()
                .expect("the entries the stand-in took")
                .clone();
            if until(found.as_slice()) || began.elapsed() >= PATIENCE {
                return found;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// The thread ends only when its control says so,
/// and the socket goes with it,
/// which is what frees the abstract name for the control that asks a service to find nobody.
impl Drop for NativeJournal {
    fn drop(&mut self) {
        self.ending.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(reader) = self.reader.take() {
            let _ended = reader.join();
        }
    }
}

/// A receiving socket on a fresh abstract name standing for the journal,
/// read by a thread of its own,
/// and the settings that make a service started with
/// its standard error in `places.log` believe the log is the journal's stream:
/// `$JOURNAL_STREAM` names the log's device and inode,
/// and the test-only variable names the receiver.
fn native_journal(
    places: &Places,
    name: &str,
) -> (NativeJournal, Vec<(&'static str, String)>) {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::fs::MetadataExt;
    let abstract_name: String =
        format!("cli-git-test-journal-binary-{}-{name}", std::process::id());
    let address = std::os::unix::net::SocketAddr::from_abstract_name(abstract_name.as_bytes())
        .expect("an abstract address");
    let receiver =
        std::os::unix::net::UnixDatagram::bind_addr(&address).expect("bind the journal stand-in");
    receiver
        .set_read_timeout(Some(READING_PAUSE))
        .expect("a read timeout");
    // The service opens the log in append mode when it starts; the file exists once created here.
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&places.log)
        .expect("the log");
    let log = std::fs::metadata(&places.log).expect("log metadata");
    let environment: Vec<(&'static str, String)> = vec![
        (
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE,
            format!("{}:{}", log.dev(), log.ino()),
        ),
        (
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            format!("@{abstract_name}"),
        ),
    ];
    let taken: std::sync::Arc<std::sync::Mutex<Vec<std::collections::BTreeMap<String, String>>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let ending: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let reader: std::thread::JoinHandle<()> = read_the_entries(
        receiver,
        std::sync::Arc::clone(&taken),
        std::sync::Arc::clone(&ending),
    );
    return (
        NativeJournal {
            taken,
            ending,
            reader: Some(reader),
        },
        environment,
    );
}

/// What:
///  The thread that reads one datagram at a time into `taken` for as long as `ending` is unset.
/// Why:
///   A queue nothing reads is a queue that fills,
/// and the entry that then finds no room goes to the error stream;
/// reading here is what keeps room for every entry the service sends,
///  however slow the machine is.
/// An entry the socket has no room for in this control's own buffer would be cut,
/// which `ENTRY_BYTES` is above for every message the service sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!ending) { const bytes = socket.recv(); if (bytes) taken.push(parseEntry(bytes)); }
/// ```
fn read_the_entries(
    receiver: std::os::unix::net::UnixDatagram,
    taken: std::sync::Arc<std::sync::Mutex<Vec<std::collections::BTreeMap<String, String>>>>,
    ending: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> std::thread::JoinHandle<()> {
    return std::thread::spawn(move || {
        let mut buffer: Vec<u8> = vec![0; ENTRY_BYTES];
        while !ending.load(std::sync::atomic::Ordering::SeqCst) {
            let Ok(length) = receiver.recv(buffer.as_mut_slice()) else {
                continue;
            };
            let text: String = String::from_utf8_lossy(&buffer[..length]).into_owned();
            let entry: std::collections::BTreeMap<String, String> = text
                .lines()
                .filter_map(|line| {
                    return line.split_once('=').map(|(name, value)| {
                        return (name.to_string(), value.to_string());
                    });
                })
                .collect();
            taken
                .lock()
                .expect("the entries the stand-in took")
                .push(entry);
        }
    });
}

/// A service whose standard error is the journal sends its entries on the native socket with a priority and fields,
/// writes nothing of them to standard error,
/// and the request identity in the `answered` entry is the one in the client's record,
/// so the two join on a key and not on a time.
#[test]
fn a_service_on_the_journal_stream_sends_native_entries_that_join_the_clients_record() {
    let fixture: Fixture = fixture("timing-native");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-native-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let (journal, environment) = native_journal(&places, "send");
    let before: u128 = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis();
    let _service: Held = spawn_service_with_environment(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
        environment.as_slice(),
    );
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let after: u128 = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis();
    let entries = journal.received(|found| {
        return found.iter().any(|entry| {
            return entry.get("MESSAGE").is_some_and(|message| {
                return message.starts_with("answered ");
            });
        });
    });
    let record: serde_json::Value = records(&repo).remove(0);
    let answered = entries
        .iter()
        .find(|entry| {
            return entry.get("MESSAGE").is_some_and(|message| {
                return message.starts_with("answered ");
            });
        })
        .expect("an answered entry");
    assert_eq!(
        Some(answered["CLI_GIT_REQUEST_ID"].as_str()),
        record["requestId"].as_str(),
        "the key that joins the client's record to the service's entry"
    );
    assert!(
        record["requestId"].as_str().is_some_and(|id| {
            return !id.is_empty();
        }),
        "{record}"
    );
    assert_eq!(answered["PRIORITY"], "6");
    assert_eq!(
        answered["SYSLOG_IDENTIFIER"],
        "monochromatic-git-policy-cli-service"
    );
    assert_eq!(answered["CLI_GIT_OUTCOME"], "landed");
    assert_eq!(answered["CLI_GIT_RELEASE"], RELEASE);
    assert_eq!(answered["CLI_GIT_INSTANCE"], instance.as_str());
    assert!(
        answered["MESSAGE"]
            .contains(format!("request=\"{}\"", answered["CLI_GIT_REQUEST_ID"]).as_str()),
        "{answered:?}"
    );
    let stamp: u128 = answered["CLI_GIT_AT_MS"].parse().expect("a number");
    assert!(
        stamp >= before && stamp <= after,
        "{stamp} is not between {before} and {after}"
    );
    let words: Vec<&str> = entries
        .iter()
        .filter_map(|entry| {
            return entry.get("MESSAGE").and_then(|message| {
                return message.split(' ').next();
            });
        })
        .collect();
    assert!(
        words.contains(&"started") && words.contains(&"ready"),
        "the life of the service is in the journal: {words:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&places.log).expect("log"),
        "",
        "nothing is also written to standard error"
    );
    remove_settled(&fixture);
}

/// The signal handler dates the exit of a service that is stopped by sending it on the native socket,
/// and the line is not also written to standard error.
#[test]
fn a_service_stopped_by_a_signal_sends_its_exit_on_the_native_socket() {
    let fixture: Fixture = fixture("timing-native-signal");
    let name: String = format!("timing-native-signal-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(name.as_str()).join("monochromatic-git-policy-cli/native-signal.sock"),
        log: fixture.root.join("native-signal.log"),
    };
    let (journal, environment) = native_journal(&places, "signal");
    let mut service: Held = spawn_service_with_environment(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &[],
        environment.as_slice(),
    );
    let pid: libc::pid_t = libc::pid_t::try_from(service.0.id()).expect("a process number");
    let before: u128 = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis();
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let status = exit_of(&mut service, PATIENCE);
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status:?}");
    let entries = journal.received(|found| {
        return found.iter().any(|entry| {
            return entry.get("MESSAGE").is_some_and(|message| {
                return message.starts_with("exiting ");
            });
        });
    });
    let exit = entries
        .iter()
        .find(|entry| {
            return entry.get("MESSAGE").is_some_and(|message| {
                return message.starts_with("exiting ");
            });
        })
        .expect("an exiting entry");
    assert!(
        exit["MESSAGE"].starts_with(format!("exiting reason=signal-{} ", libc::SIGTERM).as_str()),
        "{exit:?}"
    );
    assert_eq!(exit["PRIORITY"], "6");
    let stamp: u128 = exit["CLI_GIT_AT_MS"].parse().expect("a number");
    assert!(
        stamp >= before
            && stamp <= git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis(),
        "{stamp} against {before}"
    );
    assert!(
        !std::fs::read_to_string(&places.log)
            .expect("log")
            .contains("exiting"),
        "the exit is in the journal once"
    );
    remove_settled(&fixture);
}

/// What:
///  A service whose standard error is a plain file keeps the line it prints as it exits in that file,
///  beside the entry the journal's socket took.
/// Why:
///  A run of the unmerged branch of this rebuild (issue 6386) met the loss this control mends:
///  a service whose standard error was a file left a log holding `started` and `ready` and no exit line,
///  because the signal handler sent the exit to the journal alone,
///  and the sink wrote the plain line of every other entry.
///  A person reading that file after a failed commit read a log that stopped before the reason.
///  The same control passed in a container that holds no journal socket,
///  so the file kept the plain line there by another route and the loss reached the branch unseen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = start({ stderr: file, journalSocket: standIn });
/// stop(service, 'SIGTERM');
/// expect(journal.received('exiting ')).toHaveLength(1);
/// expect(fileLines().filter((line) => line.includes('exiting reason=signal-15'))).toHaveLength(1);
/// ```
#[test]
fn a_service_whose_error_is_a_file_keeps_its_exit_beside_the_journal_entry() {
    let fixture: Fixture = fixture("timing-file-beside-journal");
    let name: String = format!("timing-file-beside-journal-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(name.as_str()).join("monochromatic-git-policy-cli/file-beside.sock"),
        log: fixture.root.join("file-beside.log"),
    };
    let (journal, environment) = native_journal(&places, "file-beside");
    // A service the wrapper starts has no journal stream: a manager sets `$JOURNAL_STREAM` and nothing else does, so the
    //  control leaves the variable out and the service's standard error is the plain file alone.
    let without_the_stream: Vec<(&'static str, String)> = environment
        .into_iter()
        .filter(|(variable, _value)| {
            return *variable != git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE;
        })
        .collect();
    let mut service: Held = spawn_service_with_environment(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &[],
        without_the_stream.as_slice(),
    );
    // The socket answers once the service binds it, and `ready` follows, so the file holds the service's own start before
    //  the stop, and what the control reads after it is the exit line beside the lines already there.
    let prefix: &str = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::LOG_PREFIX;
    let ready: String = format!("{prefix}ready");
    let before: String = log_until(&places.log, ready.as_str());
    assert!(
        before.contains(format!("{prefix}started").as_str()),
        "the file holds the service's start: {before}"
    );
    let pid: libc::pid_t = libc::pid_t::try_from(service.0.id()).expect("a process number");
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let status = exit_of(&mut service, PATIENCE);
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status:?}");
    let reason: String = format!("exiting reason=signal-{} ", libc::SIGTERM);
    let entries = journal.received(|found| {
        return found.iter().any(|entry| {
            return entry.get("MESSAGE").is_some_and(|message| {
                return message.starts_with("exiting ");
            });
        });
    });
    let exit = entries
        .iter()
        .find(|entry| {
            return entry.get("MESSAGE").is_some_and(|message| {
                return message.starts_with("exiting ");
            });
        })
        .expect("the journal took the exit");
    assert!(exit["MESSAGE"].starts_with(reason.as_str()), "{exit:?}");
    let file: String = std::fs::read_to_string(&places.log).expect("log");
    let stops: Vec<&str> = file
        .lines()
        .filter(|line| {
            return line.contains("exiting reason=signal-");
        })
        .collect();
    assert_eq!(
        stops.len(),
        1,
        "the file keeps the exit once, as it keeps every other line: {file}"
    );
    assert!(stops[0].contains(reason.as_str()), "{}", stops[0]);
    assert!(
        file.lines().all(|line| {
            return !line.starts_with('<');
        }),
        "a plain file carries no journal's priority prefix: {file}"
    );
    remove_settled(&fixture);
}

/// A journal that is not listening costs no line:
/// the service writes it to standard error,
/// with the priority prefix the journal's stream reads,
/// and it still starts and answers.
#[test]
fn a_journal_that_is_gone_leaves_the_lines_on_standard_error_with_their_priority() {
    let fixture: Fixture = fixture("timing-native-gone");
    let name: String = format!("timing-native-gone-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(name.as_str()).join("monochromatic-git-policy-cli/gone.sock"),
        log: fixture.root.join("gone.log"),
    };
    let (journal, mut environment) = native_journal(&places, "gone");
    // The abstract name is free again once the stand-in and its reading thread are gone, so the service finds nobody to send to.
    drop(journal);
    environment.retain(|(variable, _)| {
        return *variable
            != git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
    });
    environment.push((
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
        format!("@cli-git-test-journal-nobody-{}", std::process::id()),
    ));
    let _service: Held = spawn_service_with_environment(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &[],
        environment.as_slice(),
    );
    // The socket answers once the service binds, and `ready` follows it, so the control waits for the line it asserts on.
    let ready: &str = "<6>monochromatic-git-policy-cli-service: ready";
    let text: String = log_until(&places.log, ready);
    assert!(
        text.lines().any(|line| {
            return line.starts_with(ready);
        }),
        "{text}"
    );
    assert!(
        text.lines().all(|line| {
            return line.starts_with("<6>") && line.contains(" at_ms=");
        }),
        "{text}"
    );
    remove_settled(&fixture);
}

/// A pipe whose write end the control keeps,
/// so it can fill the pipe after the service has started.
struct FullablePipe {
    /// The end the service gets as standard error.
    service_end: std::os::fd::OwnedFd,
    /// The end the control keeps and fills;
    /// it shares the open file description with the service's end,
    /// so the flags the control leaves alone stay blocking for the service.
    control_end: std::os::fd::OwnedFd,
    /// The end nobody reads,
    /// kept open so that the pipe stays full instead of broken.
    _reader: std::os::fd::OwnedFd,
}

/// A new pipe,
/// made as two descriptors for each end.
fn fullable_pipe() -> FullablePipe {
    use std::os::fd::{
        FromRawFd,
        OwnedFd,
    };
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `ends` is valid for the two descriptors `pipe2` writes.
    assert_eq!(
        unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) },
        0
    );
    // SAFETY: `pipe2` returned two new descriptors that nothing else owns.
    let (reader, writer) =
        unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) };
    let control_end: OwnedFd = writer
        .try_clone()
        .expect("a second descriptor of the write end");
    return FullablePipe {
        service_end: writer,
        control_end,
        _reader: reader,
    };
}

impl FullablePipe {
    /// Fills the pipe with page-sized writes while a poll shows room,
    /// never changing the flags it shares with the service,
    /// so the next write of the service finds a full pipe that blocks.
    fn fill(&self) {
        use std::os::fd::AsRawFd;
        let page: [u8; 4096] = [b'x'; 4096];
        loop {
            let mut request: libc::pollfd = libc::pollfd {
                fd: self.control_end.as_raw_fd(),
                events: libc::POLLOUT,
                revents: 0,
            };
            // SAFETY: `request` is valid for the call, which reads and writes one `pollfd`.
            let ready: libc::c_int = unsafe { libc::poll(&raw mut request, 1, 0) };
            if ready <= 0 || request.revents & libc::POLLOUT == 0 {
                return;
            }
            // SAFETY: `page` is valid for its length for the call.
            assert!(
                unsafe {
                    libc::write(
                        self.control_end.as_raw_fd(),
                        page.as_ptr().cast(),
                        page.len(),
                    )
                } > 0
            );
        }
    }
}

/// A service stopped by `SIGTERM` while its standard error is a full blocking pipe still exits by the signal,
/// within a bound:
/// the handler may lose its line,
/// never wait for room.
fn stopped_with_a_full_pipe(
    name: &str,
    on_stream: bool,
    extra_environment: &[(&'static str, String)],
) {
    use std::os::fd::AsRawFd;
    let fixture: Fixture = fixture(name);
    let unique: String = format!("{name}-{}", std::process::id());
    let places: Places = Places {
        socket: runtime_for(unique.as_str()).join("monochromatic-git-policy-cli/full-pipe.sock"),
        log: fixture.root.join("unused.log"),
    };
    let pipe: FullablePipe = fullable_pipe();
    let mut environment: Vec<(&'static str, String)> = extra_environment.to_vec();
    if on_stream {
        // SAFETY: `stat` is plain data for which all zero bytes is a valid value.
        let mut status: libc::stat = unsafe { std::mem::zeroed() };
        // SAFETY: the descriptor is open and `status` is valid for one `stat`.
        assert_eq!(
            unsafe { libc::fstat(pipe.control_end.as_raw_fd(), &raw mut status) },
            0
        );
        environment.push((
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE,
            format!("{}:{}", status.st_dev, status.st_ino),
        ));
        // Nobody listens there, so the handler's datagram fails and the line falls back to the pipe.
        environment.push((
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            format!("@cli-git-test-journal-nobody-{unique}"),
        ));
    }
    let service_end: std::os::fd::OwnedFd = pipe
        .service_end
        .try_clone()
        .expect("a descriptor for the service");
    let mut service: Held = spawn_service_with_stderr(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &[],
        environment.as_slice(),
        Stdio::from(service_end),
    );
    pipe.fill();
    let pid: libc::pid_t = libc::pid_t::try_from(service.0.id()).expect("a process number");
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let status = exit_of(&mut service, FULL_PIPE_BOUND);
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status:?}");
    remove_settled(&fixture);
}

/// How long a service gets to end after `SIGTERM` when its standard error has no room:
/// far more than it needs,
/// far less than forever.
const FULL_PIPE_BOUND: Duration = Duration::from_secs(10);

/// The handler's fallback to a plain standard error never waits for room in a pipe.
#[test]
fn a_service_stopped_while_standard_error_is_a_full_pipe_still_exits() {
    stopped_with_a_full_pipe("signal-full-pipe", false, &[]);
}

/// The same holds when standard error is named as the journal's stream and the datagram cannot be sent.
#[test]
fn a_service_on_a_journal_stream_that_is_a_full_pipe_still_exits() {
    stopped_with_a_full_pipe("signal-full-stream", true, &[]);
}

/// A service whose runtime build outlasted the stop's bound still exits when it is stopped while its standard
/// error is a full journal stream:
/// the stop is meant for a service that serves,
/// and not for its start.
#[test]
fn a_service_whose_start_was_slow_that_is_stopped_on_a_full_pipe_still_exits() {
    let pause: String = (FULL_PIPE_BOUND + Duration::from_secs(1))
        .as_millis()
        .to_string();
    stopped_with_a_full_pipe(
        "signal-full-stream-slow-start",
        true,
        &[(RUNTIME_BUILD_PAUSE_VARIABLE, pause)],
    );
}

/// How long the slow stand-in of the full-pipe landing controls sleeps,
/// in whole seconds:
/// longer than the quiet window and the notice grace of the short controls,
/// so each reaches its line,
/// and short enough that a landing that does not wait finishes well inside `PATIENCE`.
const SLOW_STAND_IN_SECONDS: u64 = 4;

/// How long a full-pipe landing control gives its commit.
/// Why:
///  Above the slow stand-in's sleep and the landing's own start,
///  and below the watch's end bound,
///  which a watcher held by its notice's writer reaches,
///  so a landing held by its log's reader is red.
const FULL_PIPE_LANDING_BOUND: Duration = Duration::from_secs(10);

/// What:
///  A stand-in Git program that runs `body` before every call and then hands the call to real Git.
/// Why:
///   A landing's step is made slow,
///  silent or refused without changing the repository or the wrapper the control runs.
fn git_stand_in(
    fixture: &Fixture,
    name: &str,
    body: &str,
) -> PathBuf {
    let program: PathBuf = fixture.root.join(name);
    let source: String = format!(
        "#!/bin/sh\n{body}\nexec {} \"$@\"\n",
        crate::support_program_names_and_time_bound::REAL_GIT
    );
    std::fs::write(program.as_path(), source.as_bytes()).expect("the stand-in Git");
    std::fs::set_permissions(
        program.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the stand-in Git is executable");
    return program;
}

/// What:
///  Starts a service on the socket of `places`,
///  waits until it greets,
///  and makes its standard error a full pipe nobody drains.
/// Why:
///   The service binds its socket before it writes its start lines,
///  so a pipe filled at the bind would hold the service before it serves;
///  a greeting proves it is serving,
///  and a line the service writes after that has no room,
///  so a landing whose line waits for a reader stands still instead of answering its commit.
fn service_on_a_full_pipe(
    fixture: &Fixture,
    places: &Places,
    extra: &[&str],
    environment: &[(&str, String)],
) -> (Held, FullablePipe) {
    let pipe: FullablePipe = fullable_pipe();
    let service_end: OwnedFd = pipe
        .service_end
        .try_clone()
        .expect("a descriptor for the service's standard error");
    let service: Held = spawn_service_with_stderr(
        fixture.root.as_path(),
        places,
        SAFETY_IDLE_SECONDS,
        extra,
        environment,
        Stdio::from(service_end),
    );
    let stream: UnixStream =
        UnixStream::connect(&places.socket).expect("a connection to the started service");
    let mut greeting: String = String::new();
    let _read = std::io::BufReader::new(&stream).read_line(&mut greeting);
    assert!(
        greeting.contains("welcome"),
        "the service greeted before the pipe filled: {greeting:?}"
    );
    drop(stream);
    pipe.fill();
    return (service, pipe);
}

/// What:
///  The environment every service of these full-pipe landing controls starts with:
///  the identity a commit and a reconcile merge need.
/// Why:
///   A fixture's service has a cleared environment,
///  and its Git writes the author and committer of a merge it builds.
fn identity_environment() -> Vec<(&'static str, String)> {
    return vec![
        ("GIT_AUTHOR_NAME", String::from("Fixture")),
        ("GIT_AUTHOR_EMAIL", String::from("fixture@example.invalid")),
        ("GIT_COMMITTER_NAME", String::from("Fixture")),
        (
            "GIT_COMMITTER_EMAIL",
            String::from("fixture@example.invalid"),
        ),
    ];
}

/// What:
///  A repository whose branch has an upstream origin another clone has moved ahead of,
///  and that bare origin.
/// Why:
///   The next landed commit's automatic push is rejected as stale and reconciles with the remote,
///  which publishes a merge and then fast-forwards the local branch.
fn repository_behind_its_origin(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = base_repository(fixture);
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            origin.to_str().expect("a text origin path"),
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            origin.to_str().expect("a text origin path"),
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let other: PathBuf = fixture.root.join("other");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "clone",
            "--quiet",
            origin.to_str().expect("a text origin path"),
            other.to_str().expect("a text other path"),
        ],
    );
    std::fs::write(other.join("from-the-other-clone.txt"), b"remote side\n")
        .expect("the other clone's file");
    git(
        fixture,
        other.as_path(),
        &["add", "--", "from-the-other-clone.txt"],
    );
    git(
        fixture,
        other.as_path(),
        &["commit", "--quiet", "--message=remote side"],
    );
    git(
        fixture,
        other.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    return (repo, origin);
}

/// What:
///  A landing whose Git step is ended for showing no sign of work and run again,
///  with its service's standard error a full pipe nobody drains,
///  lands within `FULL_PIPE_LANDING_BOUND`.
/// Why:
///   The notice that the step is run again is one line of the landing's own,
///  and a line that waits for the journal's reader holds the landing and every commit behind it.
#[test]
fn a_landing_whose_git_step_is_run_again_does_not_wait_for_its_log_reader() {
    let fixture: Fixture = fixture("full-pipe-step-run-again");
    let repo: PathBuf = base_repository(&fixture);
    let runs: PathBuf = fixture.root.join("stand-in-runs");
    let body: String = format!(
        "runs='{}'\ncount=$(cat \"$runs\" 2>/dev/null || echo 0)\necho $((count + 1)) > \"$runs\"\nif [ \"$count\" -lt 1 ]; then /usr/bin/sleep {SLOW_STAND_IN_SECONDS}; fi",
        runs.display()
    );
    let git_program: PathBuf = git_stand_in(&fixture, "stand-in-git", body.as_str());
    let name: String = format!("full-pipe-run-again-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), repo.as_path());
    let instance: String = instance_argument(repo.as_path());
    let mut environment: Vec<(&str, String)> = identity_environment();
    environment.extend([
        ("CLI_GIT_CHILD_WAIT_SECONDS", String::from("1")),
        ("CLI_GIT_WAIT_NOTICE_SECONDS", String::from("1")),
        ("CLI_GIT_IN_PROCESS_READS", String::from("off")),
    ]);
    let (_service, _pipe): (Held, FullablePipe) = service_on_a_full_pipe(
        &fixture,
        &places,
        &[
            "--instance",
            instance.as_str(),
            "--git",
            git_program.to_str().expect("a text stand-in path"),
        ],
        environment.as_slice(),
    );
    let mut command: Command = commit_a_command(
        &fixture,
        repo.as_path(),
        runtime_for(name.as_str()).as_path(),
    );
    let output = output_of_within_bound(&mut command, FULL_PIPE_LANDING_BOUND)
        .expect("the run-again line goes off the landing's thread: the commit ends within the landing bound");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the commit landed while the service's standard error was a full pipe: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        MESSAGE,
        "the commit is the branch's tip"
    );
    remove_settled(&fixture);
}

/// What:
///  A landing whose Git step runs past the first notice of its wait,
///  with its service's standard error a full pipe nobody drains,
///  lands within `FULL_PIPE_LANDING_BOUND`.
/// Why:
///   The watch's notice is a line of the landing's own,
///  and a line that waits for the journal's reader holds the landing and every commit behind it.
#[test]
fn a_landing_whose_slow_git_step_announces_its_wait_does_not_wait_for_its_log_reader() {
    let fixture: Fixture = fixture("full-pipe-slow-step-notice");
    let repo: PathBuf = base_repository(&fixture);
    let runs: PathBuf = fixture.root.join("stand-in-runs");
    let body: String = format!(
        "runs='{}'\ncount=$(cat \"$runs\" 2>/dev/null || echo 0)\necho $((count + 1)) > \"$runs\"\nif [ \"$count\" -lt 1 ]; then /usr/bin/sleep {SLOW_STAND_IN_SECONDS}; fi",
        runs.display()
    );
    let git_program: PathBuf = git_stand_in(&fixture, "stand-in-git", body.as_str());
    let name: String = format!("full-pipe-slow-step-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), repo.as_path());
    let instance: String = instance_argument(repo.as_path());
    let mut environment: Vec<(&str, String)> = identity_environment();
    environment.extend([
        ("CLI_GIT_CHILD_WAIT_SECONDS", String::from("30")),
        ("CLI_GIT_WAIT_NOTICE_SECONDS", String::from("1")),
        ("CLI_GIT_IN_PROCESS_READS", String::from("off")),
    ]);
    let (_service, _pipe): (Held, FullablePipe) = service_on_a_full_pipe(
        &fixture,
        &places,
        &[
            "--instance",
            instance.as_str(),
            "--git",
            git_program.to_str().expect("a text stand-in path"),
        ],
        environment.as_slice(),
    );
    let mut command: Command = commit_a_command(
        &fixture,
        repo.as_path(),
        runtime_for(name.as_str()).as_path(),
    );
    let output = output_of_within_bound(&mut command, FULL_PIPE_LANDING_BOUND).expect(
        "the wait notice goes off the landing's thread: the commit ends within the landing bound",
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the commit landed while the service's standard error was a full pipe: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        MESSAGE,
        "the commit is the branch's tip"
    );
    remove_settled(&fixture);
}

/// What:
///  A fast-forward that settles its record after the branch move failed,
///  with its service's standard error a full pipe nobody drains,
///  settles its after-commit work within the bound the other controls use.
/// Why:
///   The settle's line is one of the push's own,
///  and a line that waits for the journal's reader holds the push and every commit behind it.
#[test]
fn a_fast_forward_settle_that_writes_its_notice_does_not_wait_for_the_log_reader() {
    let fixture: Fixture = fixture("full-pipe-fast-forward-settle");
    let (repo, origin): (PathBuf, PathBuf) = repository_behind_its_origin(&fixture);
    let body: String = String::from(
        "for arg in \"$@\"; do\n  case \"$arg\" in\n    \"merge: fast-forward \"*|\"merge: Merge made by\"*) echo 'fatal: could not update reference' >&2; exit 128 ;;\n  esac\ndone",
    );
    let git_program: PathBuf = git_stand_in(&fixture, "stand-in-git", body.as_str());
    let name: String = format!("full-pipe-ff-settle-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), repo.as_path());
    let instance: String = instance_argument(repo.as_path());
    let environment: Vec<(&str, String)> = identity_environment();
    let (_service, _pipe): (Held, FullablePipe) = service_on_a_full_pipe(
        &fixture,
        &places,
        &[
            "--instance",
            instance.as_str(),
            "--git",
            git_program.to_str().expect("a text stand-in path"),
        ],
        environment.as_slice(),
    );
    let served = commit_a(
        &fixture,
        repo.as_path(),
        runtime_for(name.as_str()).as_path(),
    );
    assert_eq!(
        served.code,
        Some(0),
        "the commit landed while the service's standard error was a full pipe: {}",
        String::from_utf8_lossy(served.stderr.as_slice())
    );
    let local: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let remote: String = git_text(&fixture, origin.as_path(), &["rev-parse", "main"]);
    assert_ne!(
        local.trim(),
        remote.trim(),
        "the refused fast-forward left the local branch at its commit while the merge was published"
    );
    git(
        &fixture,
        repo.as_path(),
        &["merge-base", "--is-ancestor", local.trim(), remote.trim()],
    );
    remove_settled(&fixture);
}

/// What:
///  A fast-forward waiting for a live install mark,
///  with its service's standard error a full pipe nobody drains,
///  ends its wait at its ceiling and settles its after-commit work within the bound the other controls use.
/// Why:
///   The wait's notice is one of the fast-forward's own,
///  and a line that waits for the journal's reader holds the push and every commit behind it.
#[test]
fn a_fast_forward_waiting_for_the_install_mark_does_not_wait_for_the_log_reader() {
    use super::merge_at_once_index::{
        INSTALL_CEILING_MILLIS,
        INSTALL_CEILING_VARIABLE,
    };
    let fixture: Fixture = fixture("full-pipe-install-mark-wait");
    let (repo, origin): (PathBuf, PathBuf) = repository_behind_its_origin(&fixture);
    let mark: PathBuf = repo
        .join(".git/monochromatic-git-policy-cli-merges")
        .join(".installing");
    std::fs::create_dir_all(mark.parent().expect("the mark folder")).expect("the mark folder");
    let owner = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner(
        "33333333-0000-4000-8000-000000000003",
        "2026-12-26T00:00:00.000Z",
    )
    .expect("a live owner");
    std::fs::write(
        mark.as_path(),
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::encode_transaction_owner(&owner)
            .as_bytes(),
    )
    .expect("the live install mark");
    let name: String = format!("full-pipe-install-mark-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), repo.as_path());
    let instance: String = instance_argument(repo.as_path());
    let mut environment: Vec<(&str, String)> = identity_environment();
    environment.push((
        INSTALL_CEILING_VARIABLE,
        String::from(INSTALL_CEILING_MILLIS),
    ));
    let (_service, _pipe): (Held, FullablePipe) = service_on_a_full_pipe(
        &fixture,
        &places,
        &["--instance", instance.as_str()],
        environment.as_slice(),
    );
    let served = commit_a(
        &fixture,
        repo.as_path(),
        runtime_for(name.as_str()).as_path(),
    );
    assert_eq!(
        served.code,
        Some(0),
        "the commit landed while the service's standard error was a full pipe: {}",
        String::from_utf8_lossy(served.stderr.as_slice())
    );
    let local: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let remote: String = git_text(&fixture, origin.as_path(), &["rev-parse", "main"]);
    assert_ne!(
        local.trim(),
        remote.trim(),
        "the held install mark kept the local branch from following the published merge"
    );
    git(
        &fixture,
        repo.as_path(),
        &["merge-base", "--is-ancestor", local.trim(), remote.trim()],
    );
    let _removed = std::fs::remove_file(mark.as_path());
    remove_settled(&fixture);
}

/// The seconds the notice controls make the scratch Git,
/// or its signer,
/// take.
const WAIT_SECONDS: u64 = 3;

/// A signer stand-in for `gpg.program`:
/// it answers Git's status protocol and prints a signature,
/// after `WAIT_SECONDS` seconds.
fn slow_signer(fixture: &Fixture) -> PathBuf {
    let program: PathBuf = fixture.root.join("slow-signer");
    let source: String = format!(
        "#!/bin/sh\n/usr/bin/cat > /dev/null\n/usr/bin/sleep {WAIT_SECONDS}\necho '[GNUPG:] SIG_CREATED D 1 8 00 1 1 ABC' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nZmFrZQ==\\n-----END PGP SIGNATURE-----\\n'\n"
    );
    std::fs::write(&program, source).expect("the signer stand-in");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    return program;
}

/// One wrapped commit of `a.txt` in a repository whose configuration says `configuration`,
/// with a notice interval of one second,
///  extra words after `commit`,
/// and the stand-in Git (when `slow_git`) that sleeps in `commit`;
/// returns what the command wrote to standard error.
fn commit_noticing(
    name: &str,
    configuration: &[(&str, String)],
    extra_words: &[&str],
    slow_git: bool,
) -> String {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = base_repository(&fixture);
    // A configuration key the service does not embed makes Git build the commit, in the scratch repository.
    git_text(&fixture, &repo, &["config", "commit.verbose", "false"]);
    for (key, value) in configuration {
        git_text(&fixture, &repo, &["config", key, value.as_str()]);
    }
    let service_name: String = format!("{name}-{}", std::process::id());
    let places: Places = places_for(&fixture, service_name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    std::fs::write(
        repo.join("a.txt"),
        format!("edit by {}\n", std::process::id()),
    )
    .expect("a.txt");
    let mut arguments: Vec<&str> = vec!["commit"];
    arguments.extend_from_slice(extra_words);
    arguments.extend_from_slice(&["-m", MESSAGE, "--", "a.txt"]);
    let mut command: Command = wrapped_commit(&fixture, &repo, arguments.as_slice());
    command
        .env("XDG_RUNTIME_DIR", runtime_for(service_name.as_str()))
        .env("CLI_GIT_WAIT_NOTICE_SECONDS", "1")
        .env("GIT_EDITOR", "/usr/bin/true");
    command.env(
        git_policy_cli::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_ceiling::SCRATCH_CEILING_VARIABLE,
        CONTROL_CEILING_SECONDS,
    );
    if slow_git {
        let mut path: std::ffi::OsString =
            slow_commit_git(&fixture, SLOW_STEP_SECONDS).into_os_string();
        path.push(":");
        path.push(fixture.root.join("bin"));
        command.env("PATH", path);
    }
    let served = observe(&mut command, b"");
    assert_eq!(
        served.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    let stderr: String = String::from_utf8_lossy(&served.stderr).into_owned();
    remove_settled(&fixture);
    return stderr;
}

/// The commit Git builds in the scratch repository names what the command waits for,
/// like every other wait (issue 1811).
/// Why:
///  That step runs with the terminal attached and no watch,
/// so a commit that waited minutes in it printed nothing at all;
/// the owner asked that it say what it waits for.
/// It is stopped at its ceiling when the message came with the command (owner,
/// 2026-11-07,
/// "limit unless editor"):
/// the line says when.
#[test]
fn a_slow_scratch_commit_says_what_the_command_waits_for() {
    let said: String = commit_noticing("notice-scratch-commit", &[], &[], true);
    let line: &str = said
        .lines()
        .find(|line| {
            return line.contains("`git commit`");
        })
        .unwrap_or_else(|| {
            panic!("a three second wait said nothing about the commit Git builds: {said}")
        });
    assert!(line.starts_with("monochromatic-git-policy-cli: "), "{line}");
    assert!(
        line.contains("`git commit`") && line.contains("scratch repository"),
        "{line}"
    );
    assert!(
        line.contains("stopped if it lasts"),
        "the line says when the step is stopped: {line}"
    );
    assert!(
        !line.contains("no time limit"),
        "the step has a ceiling now: {line}"
    );
    assert!(!line.contains("signs"), "nothing is signed here: {line}");
    assert!(
        !said.contains(MESSAGE),
        "the person's text is not in a notice: {said}"
    );
}

/// With `commit.gpgsign` set the notice says the commit is signed,
/// and names the signing program when it runs.
#[test]
fn a_slow_signing_commit_says_it_waits_for_the_signature() {
    let fixture_for_signer: Fixture = fixture("notice-signer-path");
    let signer: PathBuf = slow_signer(&fixture_for_signer);
    let configuration: Vec<(&str, String)> = vec![
        ("commit.gpgsign", String::from("true")),
        ("gpg.program", signer.display().to_string()),
        ("user.signingkey", String::from("ABC")),
    ];
    let said: String = commit_noticing(
        "notice-signing-commit",
        configuration.as_slice(),
        &[],
        false,
    );
    let line: &str = said
        .lines()
        .find(|line| {
            return line.contains("`git commit`");
        })
        .unwrap_or_else(|| {
            panic!("a three second wait for a signer said nothing about the commit: {said}")
        });
    assert!(
        line.contains("`git commit`")
            && line.contains("signs the commit")
            && line.contains("`commit.gpgsign`"),
        "{line}"
    );
    assert!(
        line.contains("slow-signer"),
        "the signing program is named while it runs: {line}"
    );
    remove_settled(&fixture_for_signer);
}

/// A commit that opens the person's editor says nothing:
/// the person is the wait.
#[test]
fn a_commit_that_opens_an_editor_prints_no_waiting_notice() {
    let said: String = commit_noticing("notice-editor", &[], &["--edit"], true);
    assert!(
        !said.contains("`git commit`"),
        "the person at the editor is not told the command waits: {said}"
    );
}

/// How long a control waits for a compile the service runs in the background.
const WARM_WAIT: Duration = Duration::from_secs(60);

/// How long a control watches for a warm that must not happen.
const NO_WARM_FOR: Duration = Duration::from_secs(4);

/// The rules file the default configuration names.
const WARM_RULES_FILE: &str = "forbidden-strings.local.txt";

/// Every compiled artifact under a cache directory.
fn compiled_rules_in(cache: &Path) -> usize {
    let mut found: usize = 0;
    let mut pending: Vec<PathBuf> = vec![cache.to_path_buf()];
    while let Some(next) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(next) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                pending.push(entry.path());
            } else if entry.file_name() == "rules.bin" {
                found += 1;
            }
        }
    }
    return found;
}

/// Waits until the cache holds a compiled artifact,
/// at most `WARM_WAIT`.
fn artifact_appears(cache: &Path) -> bool {
    let began: Instant = Instant::now();
    while began.elapsed() < WARM_WAIT {
        if compiled_rules_in(cache) > 0 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// A repository whose `main` holds one text of the rules file and whose branch `other` holds another;
/// the worktree is on `main`,
///  and no commit has been made through the wrapper,
/// so no compiled form of either text is anywhere.
fn repository_with_two_rules_texts(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = base_repository(fixture);
    std::fs::write(repo.join(WARM_RULES_FILE), "FIRST_PLANTED_RULE_TEXT\n").expect("rules text");
    crate::support_running_a_command_and_reading_the_answer::git(
        fixture,
        &repo,
        &["add", WARM_RULES_FILE],
    );
    crate::support_running_a_command_and_reading_the_answer::git(
        fixture,
        &repo,
        &["commit", "--quiet", "--message=first rules"],
    );
    crate::support_running_a_command_and_reading_the_answer::git(
        fixture,
        &repo,
        &["checkout", "--quiet", "-b", "other"],
    );
    std::fs::write(repo.join(WARM_RULES_FILE), "SECOND_PLANTED_RULE_TEXT\n").expect("rules text");
    crate::support_running_a_command_and_reading_the_answer::git(
        fixture,
        &repo,
        &["commit", "--quiet", "--all", "--message=second rules"],
    );
    crate::support_running_a_command_and_reading_the_answer::git(
        fixture,
        &repo,
        &["checkout", "--quiet", "main"],
    );
    return repo;
}

/// A service with its own cache directory in the environment,
/// serving `repo`.
fn service_with_cache(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    cache: &Path,
) -> (Held, PathBuf) {
    let places: Places = places_for(fixture, name, repo);
    let instance: String = instance_argument(repo);
    let held: Held = spawn_service_with_environment(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
        &[("FORBIDDEN_STRINGS_CACHE_DIR", cache.display().to_string())],
    );
    return (held, places.socket);
}

/// A `warm` message makes the running service compile the repository's rules.
/// Why:
///  The client that sees a checkout or a merge change the rules text cannot compile it itself without making the next command wait;
///  it asks the service that already runs,
/// once,
/// and the service compiles on its own time.
#[test]
fn a_warm_message_makes_the_running_service_compile_the_rules() {
    let fixture: Fixture = fixture("warm-message");
    let repo: PathBuf = repository_with_two_rules_texts(&fixture);
    let cache: PathBuf = fixture.root.join("warm-cache");
    let name: String = format!("warm-message-{}", std::process::id());
    let (_service, socket): (Held, PathBuf) =
        service_with_cache(&fixture, &repo, name.as_str(), cache.as_path());
    assert_eq!(compiled_rules_in(&cache), 0);
    let git_dir: String = repo.join(".git").display().to_string();
    let line: String = format!(
        "{{\"type\":\"warm\",\"version\":{},\"gitDir\":{git_dir:?},\"repository\":{:?}}}\n",
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
        repo.display().to_string()
    );
    let mut connection =
        std::os::unix::net::UnixStream::connect(&socket).expect("the service listens");
    std::io::Write::write_all(&mut connection, line.as_bytes()).expect("the message is sent");
    assert!(
        artifact_appears(&cache),
        "the service did not compile the rules after a warm message"
    );
    remove_settled(&fixture);
}

/// A checkout that changes the rules text asks the running service to compile it;
/// one that does not,
/// asks nothing;
/// and with no service running the checkout succeeds and starts none.
#[test]
fn a_checkout_that_changes_the_rules_text_asks_the_running_service_to_compile_it() {
    let fixture: Fixture = fixture("warm-checkout");
    let repo: PathBuf = repository_with_two_rules_texts(&fixture);
    let cache: PathBuf = fixture.root.join("warm-cache");
    let name: String = format!("warm-checkout-{}", std::process::id());
    let runtime: PathBuf = runtime_for(name.as_str());
    let (service, _socket): (Held, PathBuf) =
        service_with_cache(&fixture, &repo, name.as_str(), cache.as_path());
    let switch = |branch: &str, quiet: bool| {
        let mut command: Command =
            wrapped_commit(&fixture, &repo, &["checkout", "--quiet", branch]);
        command
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("FORBIDDEN_STRINGS_CACHE_DIR", &cache);
        let done = observe(&mut command, b"");
        assert_eq!(
            done.code,
            Some(0),
            "{}",
            String::from_utf8_lossy(&done.stderr)
        );
        let _ = quiet;
    };
    // A switch that leaves the rules file as it is asks for nothing.
    switch("main", true);
    std::thread::sleep(NO_WARM_FOR);
    assert_eq!(
        compiled_rules_in(&cache),
        0,
        "a checkout that changed no rules text made the service compile"
    );
    // A switch that changes it asks, and the service compiles.
    switch("other", false);
    assert!(
        artifact_appears(&cache),
        "the service did not compile the rules after a checkout changed them"
    );
    drop(service);
    // With no service running, the command still succeeds, and nothing starts one.
    std::fs::remove_dir_all(&cache).expect("remove the cache");
    switch("main", false);
    std::thread::sleep(NO_WARM_FOR);
    assert_eq!(
        compiled_rules_in(&cache),
        0,
        "a service that was not running compiled the rules"
    );
    remove_settled(&fixture);
}

/// The name of the repository configuration the wrapper reads.
const CONFIG_FILE_NAME: &str = "monochromatic-git-policy-cli.config.jsonc";

/// The wall-clock bound of the commit these controls run,
/// in seconds,
/// as the text `timeout` takes.
/// Why not the landing commit's bound:
///  the commit here is refused by a policy the command itself applies,
///  so no landing and no rebuild can make it slow,
///  and a bound this short only catches a wait nothing ends.
const REFUSAL_BOUND_SECONDS: &str = "20";

/// What:
///  How many ceilings the commit with a given-up warm request may spend waiting for the silent service.
/// Why two:
///  the first ceiling is the connect's whole wait,
///  and the second is what the command does instead of the request:
///  it compiles the rules itself and publishes them (`cache_access`).
const GIVE_UP_SLACK_CEILINGS: u32 = 2;

/// What:
///  The summed whole milliseconds and the number of runs of the named span in a record's `prepareSpans`.
/// Why:
///   A control that reads a wait from the record needs the wait's own time,
///  never the wall-clock time of a whole commit on a busy machine.
fn recorded_wait(
    record: &serde_json::Value,
    name: &str,
) -> (u64, u64) {
    let spans: &Vec<serde_json::Value> = record["prepareSpans"]
        .as_array()
        .unwrap_or_else(|| panic!("the record has no spans: {record}"));
    let mut waited: u64 = 0;
    let mut runs: u64 = 0;
    for span in spans {
        if span["name"].as_str() == Some(name) {
            waited += number(span, "totalMs");
            runs += number(span, "calls");
        }
    }
    return (waited, runs);
}

/// The rules of one control's repository,
/// written where its configuration names them.
fn configuration_naming_the_rules_file(rules_file: &str) -> String {
    return format!(
        "{{ \"policies\": {{ \"security/forbidden-strings\": [\"error\", {{ \"builtinRules\": false, \"rulesFile\": {rules_file:?} }}] }} }}\n"
    );
}

/// A repository whose own rules file holds `needle`,
/// with a staged change that matches it.
/// Why real Git stages it:
///  the policy reads the index,
/// and the wrapper's own `add` would refuse the same text first.
fn repository_with_a_staged_match(
    fixture: &Fixture,
    name: &OsStr,
    needle: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, name);
    std::fs::write(repo.join(WARM_RULES_FILE), format!("{needle}\n")).expect("the rules text");
    std::fs::write(
        repo.join(CONFIG_FILE_NAME),
        configuration_naming_the_rules_file(WARM_RULES_FILE),
    )
    .expect("the configuration");
    std::fs::write(repo.join("a.txt"), format!("first\n{needle}\n")).expect("the staged text");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    return repo;
}

/// Whether a command's standard error carries the forbidden-strings refusal of `a.txt`.
fn refused_the_match(observed: &Observed) -> bool {
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    return text.contains("\"code\":\"security/forbidden-strings/forbidden-string\"")
        && text.contains("\"path\":\"a.txt\"");
}

/// What:
///  A listening socket of this control at `path`,
///  with the queue depth it is given,
///  which nothing in the control accepts from.
/// Why:
///  `std::os::unix::net::UnixListener::bind` asks the kernel for the largest queue it allows
/// (`/proc/sys/net/core/somaxconn`,
/// 4,096 here),
/// and a control of a connect that waits fills a queue of its own making instead of thousands of descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listener = aListenerThatNeverAccepts(path, 0);
/// ```
fn a_listener_that_never_accepts(
    path: &Path,
    backlog: libc::c_int,
) -> OwnedFd {
    use std::os::unix::ffi::OsStrExt as _;
    let bytes: &[u8] = path.as_os_str().as_bytes();
    // SAFETY: `sockaddr_un` is plain data, and all zero bytes of it are a valid value.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    assert!(
        bytes.len() < address.sun_path.len(),
        "the control's socket path fits one socket address"
    );
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (slot, byte) in address.sun_path.iter_mut().zip(bytes) {
        *slot = *byte as libc::c_char;
    }
    let length: libc::socklen_t =
        (size_of::<libc::sa_family_t>() + bytes.len() + 1) as libc::socklen_t;
    // SAFETY: `socket` creates a descriptor of the family and type it is given and touches no memory of this process.
    let made: libc::c_int =
        unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    assert!(
        made >= 0,
        "the control's socket: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: `made` is an open descriptor of this process and nothing else owns it.
    let listener: OwnedFd = unsafe { OwnedFd::from_raw_fd(made) };
    // SAFETY: `bind` reads the address it is given and the length says how much of it; the descriptor is this process's.
    let bound: libc::c_int = unsafe {
        libc::bind(
            listener.as_raw_fd(),
            std::ptr::from_ref(&address).cast::<libc::sockaddr>(),
            length,
        )
    };
    assert_eq!(
        bound,
        0,
        "the control's socket is bound: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: `listen` reads the descriptor and the number it is given and touches no memory.
    let listening: libc::c_int = unsafe { libc::listen(listener.as_raw_fd(), backlog) };
    assert_eq!(
        listening,
        0,
        "the control's socket listens: {}",
        std::io::Error::last_os_error()
    );
    return listener;
}

/// What:
///  A process whose start arguments are a commit service's of `instance`,
///  which runs nothing of one,
///  and which is one process with no child of its own.
/// Why:
///   The client asks the process table whether a service of the worktree runs before it connects,
///  so a socket of a service that stopped is never touched;
///  a control of the connect therefore needs a process that looks like that service and is not it.
///  `read` is a shell builtin that waits for the end of its standard input,
///  and this control holds the pipe that input is:
///  the shell waits there as one process,
///  so there is no child for a kill to miss.
///  A shell that forked a `sleep` instead left that `sleep` behind when the shell was killed,
///  reparented to the manager and keeping the test's scope alive for its whole ten minutes
///  (integration pass 31,
///  2026-11-14,
///  its report's first finding).
///  `spawn_owned` puts it in a group of its own,
///  gives it `PR_SET_PDEATHSIG` and has it killed when the test's thread ends,
///  and the control that still holds it ends it by name before it asserts that nothing of it is left
///  (`support::assert_nothing_in_group`).
///  The fixture starts a service of every worktree under it when a wrapped command runs (`bounded_for`,
///  `service_runtime`),
///  so this process says the same thing on the control's own runtime directory,
///  where the service it is not has left no socket.
fn a_process_that_looks_like_the_service(instance: &str) -> Held {
    let mut command: Command = Command::new("/bin/sh");
    // The words after the script are the shell's own arguments, so its command line carries the service's start arguments.
    command.args([
        "-c",
        "read ignored",
        "service",
        "run",
        "--instance",
        instance,
    ]);
    // The read waits for this pipe to close, which happens when this control drops it or ends; a child may not inherit it.
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return Held(spawn_owned(&mut command).expect("the stand-in process starts"));
}

/// One run of the refusing commit.
struct Refusal {
    observed: Observed,
}

/// The refusing commit of `repo`,
/// under `runtime` and `cache`.
fn refusing_commit(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    cache: &Path,
) -> Refusal {
    return refusing_commit_with(fixture, repo, runtime, cache, &[]);
}

/// `refusing_commit` with more variables in the commit's otherwise fixed environment,
/// for a control that arms one of the request's own points.
fn refusing_commit_with(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    cache: &Path,
    environment: &[(&str, String)],
) -> Refusal {
    let mut command: Command = bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(fixture).as_os_str(),
        REFUSAL_BOUND_SECONDS,
    );
    command.current_dir(repo).args([
        "commit",
        "--no-enforce-only",
        "--message",
        "a change the rules refuse",
    ]);
    command
        .env("XDG_RUNTIME_DIR", runtime)
        .env("FORBIDDEN_STRINGS_CACHE_DIR", cache);
    for (name, value) in environment {
        command.env(name, value);
    }
    let observed: Observed = observe(&mut command, b"");
    return Refusal { observed };
}

/// The path a control holds the request's look at the processes at,
/// and the two files it leaves and waits for there.
struct HeldLook {
    /// Where the control named its hold.
    where_the_control_holds_it: PathBuf,
}

/// What:
///  Where a control holds the look's answer,
///  and waits for the request to say the answer is there.
/// Why:
///   The answer is computed in a thread of the commit,
///  so the control has to see it before it does its own work,
///  and neither a sleep nor a race decides the order.
impl HeldLook {
    /// The name of this control's hold under the fixture root.
    fn named(
        fixture: &Fixture,
        name: &str,
    ) -> Self {
        return Self {
            where_the_control_holds_it: fixture.root.join(name),
        };
    }

    /// The value the commit's environment carries to arm the hold.
    fn armed(&self) -> String {
        return self.where_the_control_holds_it.display().to_string();
    }

    /// The file the answer was left in.
    fn answered(&self) -> PathBuf {
        return beside(self.where_the_control_holds_it.as_path(), "answered");
    }

    /// The file that lets the request go on.
    fn release(&self) -> PathBuf {
        return beside(self.where_the_control_holds_it.as_path(), "release");
    }

    /// Waits until the request says its look has its answer,
    /// and fails naming the wait when it never does.
    fn wait_until_answered(&self) {
        let began: Instant = Instant::now();
        while !self.answered().exists() {
            assert!(
                began.elapsed() < PATIENCE,
                "the request never reached the point the control holds: {}",
                self.answered().display()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Lets the request go on.
    fn let_it_go_on(&self) {
        std::fs::write(self.release(), b"").expect("the control's release file");
    }
}

/// The file a control leaves beside the one it named,
/// with its own suffix.
fn beside(
    where_the_control_holds_it: &Path,
    what: &str,
) -> PathBuf {
    let mut path: PathBuf = where_the_control_holds_it.to_path_buf();
    path.set_file_name(format!(
        "{}.{what}",
        where_the_control_holds_it
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
    ));
    return path;
}

/// What:
///  A commit whose rules are not compiled yet answers at its usual time when the service of its worktree takes no
///  connection:
///  the warm request is given up at its bound,
///  the command compiles and publishes the rules itself,
///  and the person reads the same refusal.
/// Why:
///   The forbidden-strings load asks a running service to compile the rules,
///  and a service stopped inside its own process leaves a queue of unaccepted connections:
///  a plain connect into that queue waits until the service resumes,
///  which for a stopped one is never (`wait_ceilings.rs`,
///  `WARM_REQUEST_CONNECT_CEILING`).
///  The request is a help,
/// so the commit's own time must not grow by more than that ceiling.
#[test]
fn a_commit_whose_rules_are_cold_answers_at_its_usual_time_when_the_service_takes_no_connection() {
    let fixture: Fixture = fixture("warm-request-full-queue");
    // The usual time: the same commit with a service that accepts, so the warm request is made and the service compiles.
    let served_name: String = format!("warm-request-served-{}", std::process::id());
    let served_repo: PathBuf =
        repository_with_a_staged_match(&fixture, OsStr::new("served"), "SERVED_PLANTED_RULE_TEXT");
    let served_cache: PathBuf = fixture.root.join("cache-served");
    let (_served, _served_socket): (Held, PathBuf) = service_with_cache(
        &fixture,
        served_repo.as_path(),
        served_name.as_str(),
        served_cache.as_path(),
    );
    // The queue nothing accepts: one connection fills a listener of depth zero, and a process that looks like the service
    //  of this worktree is what lets the request out of the process-table guard.
    let blocked_name: String = format!("warm-request-blocked-{}", std::process::id());
    let blocked_repo: PathBuf = repository_with_a_staged_match(
        &fixture,
        OsStr::new("blocked"),
        "BLOCKED_PLANTED_RULE_TEXT",
    );
    let blocked_cache: PathBuf = fixture.root.join("cache-blocked");
    let blocked_runtime: PathBuf = runtime_for(blocked_name.as_str());
    let blocked_socket: PathBuf = socket_for(
        blocked_runtime.as_path(),
        blocked_repo.join(".git").as_path(),
    );
    std::fs::create_dir_all(blocked_socket.parent().expect("the socket's directory"))
        .expect("the socket directory");
    let _listener: OwnedFd = a_listener_that_never_accepts(blocked_socket.as_path(), 0);
    let _filling: UnixStream = UnixStream::connect(blocked_socket.as_path())
        .expect("a queue of no depth takes one connection");
    let _stand_in: Held =
        a_process_that_looks_like_the_service(instance_argument(blocked_repo.as_path()).as_str());
    assert_eq!(
        compiled_rules_in(blocked_cache.as_path()),
        0,
        "the cold cache of the blocked commit holds nothing yet"
    );
    // What: The two commits are measured back to back after every setup and wait, so the control is measured under the
    //       same machine conditions as the cold commit and never before an unrelated wait.
    // Why:  a control measured earlier on a quiet machine against a commit measured later on a busy one says nothing about
    //       the ceiling the cold commit's warm request is given; the two must share their minute and their conditions.
    let blocked: Refusal = refusing_commit(
        &fixture,
        blocked_repo.as_path(),
        blocked_runtime.as_path(),
        blocked_cache.as_path(),
    );
    let served: Refusal = refusing_commit(
        &fixture,
        served_repo.as_path(),
        runtime_for(served_name.as_str()).as_path(),
        served_cache.as_path(),
    );
    let blocked_record: Option<serde_json::Value> = latest_record(blocked_repo.as_path());
    let served_record: Option<serde_json::Value> = latest_record(served_repo.as_path());
    println!("TIMING RECORD (served): {served_record:?}");
    println!("TIMING RECORD (blocked): {blocked_record:?}");
    assert_eq!(
        served.observed.code,
        Some(1),
        "the policy refuses the change: {} (timing record: {served_record:?})",
        String::from_utf8_lossy(served.observed.stderr.as_slice())
    );
    assert!(
        refused_the_match(&served.observed),
        "the refusal names the match: {} (timing record: {served_record:?})",
        String::from_utf8_lossy(served.observed.stderr.as_slice())
    );
    // The service that answered compiled the rules, so the commit never published them itself.
    assert!(
        artifact_appears(served_cache.as_path()),
        "the service compiled the rules a warm request asked for (timing record: {served_record:?})"
    );
    assert_eq!(
        blocked.observed.code,
        Some(1),
        "the policy refuses the change: {} (timing record: {blocked_record:?})",
        String::from_utf8_lossy(blocked.observed.stderr.as_slice())
    );
    assert!(
        refused_the_match(&blocked.observed),
        "the refusal names the match: {} (timing record: {blocked_record:?})",
        String::from_utf8_lossy(blocked.observed.stderr.as_slice())
    );
    // The stand-in takes no connection and compiles nothing, so an artifact here is the command's own publication,
    //  which happens only when the request was given up (`cache_access`).
    assert!(
        compiled_rules_in(blocked_cache.as_path()) > 0,
        "the command published the rules itself, because its warm request was given up (timing record: {blocked_record:?})"
    );
    let allowed_waited: u64 = u64::try_from(WARM_REQUEST_CONNECT_CEILING.as_millis())
        .expect("the connect ceiling in milliseconds")
        * u64::from(GIVE_UP_SLACK_CEILINGS);
    let (waited_ms, runs): (u64, u64) = recorded_wait(
        blocked_record
            .as_ref()
            .expect("the blocked commit wrote a record"),
        WARM_REQUEST_CONNECT_WAIT,
    );
    let ceiling_ms: u64 = u64::try_from(WARM_REQUEST_CONNECT_CEILING.as_millis())
        .expect("the connect ceiling in milliseconds");
    assert!(
        runs >= 1 && waited_ms + ROUNDING_MS >= ceiling_ms,
        "the connect waited its ceiling, stated as {waited_ms} ms in {runs} waits (timing record: {blocked_record:?})"
    );
    assert!(
        waited_ms <= allowed_waited,
        "the commit waits for the silent service at most {} ceilings of {ceiling_ms} ms, and it waited {waited_ms} ms in {runs} waits (timing record: {blocked_record:?})",
        GIVE_UP_SLACK_CEILINGS
    );
    remove_settled(&fixture);
}

/// What:
///  A commit whose look at the processes does not answer gives the warm request up at the look's own ceiling,
///  and publishes the rules itself.
/// Why:
///   Finding 1 of the review of 2026-11-13:
///  a read of a stuck process's command line waited without end,
///  so a commit with cold rules waited with it,
///  for a request the file calls a help and never a part of the command.
///  The control holds the look where the request's own point lets it
///  (`service_warm_request_control_window.rs`),
///  which is this machine's own hand:
///  the state the ceiling exists for is built by another session's process and may not be built here
///  (`rules-every-pi-brief-carries.md`,
/// the FUSE incident),
///  and a held answer ends at the ceiling exactly as a read that never returns does.
#[test]
fn a_commit_whose_look_at_the_processes_does_not_answer_gives_the_request_up_and_publishes_the_rules()
 {
    let fixture: Fixture = fixture("warm-scan-held");
    let name: String = format!("warm-scan-held-{}", std::process::id());
    let repo: PathBuf =
        repository_with_a_staged_match(&fixture, OsStr::new("repo"), "HELD_LOOK_PLANTED_RULE_TEXT");
    let cache: PathBuf = fixture.root.join("cache");
    let runtime: PathBuf = runtime_for(name.as_str());
    let socket: PathBuf = socket_for(runtime.as_path(), repo.join(".git").as_path());
    std::fs::create_dir_all(socket.parent().expect("the socket's directory"))
        .expect("the socket directory");
    // A listener with room, so a request that were sent would be sent in full: only the look's ceiling can give it up.
    let _listener: OwnedFd = a_listener_that_never_accepts(socket.as_path(), 8);
    // A process whose start arguments are the service's, so the look would find one if it answered.
    let mut stand_in: Held =
        a_process_that_looks_like_the_service(instance_argument(repo.as_path()).as_str());
    let held: HeldLook = HeldLook::named(&fixture, "the-look-is-held");
    let armed: [(&str, String); 1] = [(
        git_policy_cli::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_warm_request_control_window::PARK_VARIABLE,
        held.armed(),
    )];
    let refusal: Refusal = refusing_commit_with(
        &fixture,
        repo.as_path(),
        runtime.as_path(),
        cache.as_path(),
        &armed,
    );
    assert_eq!(
        refusal.observed.code,
        Some(1),
        "the policy refuses the change: {}",
        String::from_utf8_lossy(refusal.observed.stderr.as_slice())
    );
    assert!(
        refused_the_match(&refusal.observed),
        "the refusal names the match: {}",
        String::from_utf8_lossy(refusal.observed.stderr.as_slice())
    );
    // The look is held for a minute, so the record states the ceiling and not the minute it was held for.
    let record: serde_json::Value = latest_record(repo.as_path())
        .expect("the held-look commit wrote a record");
    let (waited_ms, runs): (u64, u64) = recorded_wait(&record, WARM_REQUEST_LOOK_WAIT);
    let ceiling_ms: u64 = u64::try_from(WARM_SCAN_CEILING.as_millis())
        .expect("the look ceiling in milliseconds");
    let allowed_waited: u64 = ceiling_ms * u64::from(GIVE_UP_SLACK_CEILINGS);
    assert!(
        runs >= 1 && waited_ms + ROUNDING_MS >= ceiling_ms,
        "the look waited its ceiling, stated as {waited_ms} ms in {runs} waits: {record}"
    );
    assert!(
        waited_ms <= allowed_waited,
        "the look's ceiling ends the request, and it waited {waited_ms} ms in {runs} waits: {record}"
    );
    // Nothing accepted at the listener, so an artifact here is the command's own publication,
    //  which happens only when the request was given up (`cache_access`).
    assert!(
        compiled_rules_in(cache.as_path()) > 0,
        "the command published the rules itself, because its look did not answer"
    );
    // The stand-in is ended here so this control can prove nothing it started outlives it, which is what a leak looks like.
    let group: libc::pid_t = group_of(&stand_in.0);
    kill_with_everything_it_started(&mut stand_in.0);
    assert_nothing_in_group(group);
    held.let_it_go_on();
    remove_settled(&fixture);
}

/// What:
///  A service killed between the look that found it and the connection is started by that connection,
///  which is the one thing this request cannot promise not to do.
/// Why:
///   Finding 2 of the review of 2026-11-13:
///  the socket unit keeps listening after its service was killed,
///  so the connection is accepted by the manager and starts the service.
///  The control gives the request a peer that behaves as socket activation does,
///  because no service manager may be started on this machine,
///  and it kills the service the look found while the request waits at the point its own seam offers,
///  so the order is the control's and not a race.
///  What it shows is the promise this file may keep:
///  the client writes no unit,
/// asks no manager and starts no process,
///  and a start by the manager is not something a check before the connection can prevent.
#[test]
fn a_service_killed_between_the_look_and_the_connection_is_started_by_the_connection() {
    let fixture: Fixture = fixture("warm-service-killed-after-the-look");
    let name: String = format!("warm-service-killed-{}", std::process::id());
    let repo: PathBuf = repository_with_a_staged_match(
        &fixture,
        OsStr::new("repo"),
        "KILLED_SERVICE_PLANTED_RULE_TEXT",
    );
    let cache: PathBuf = fixture.root.join("cache");
    let runtime: PathBuf = runtime_for(name.as_str());
    let socket: PathBuf = socket_for(runtime.as_path(), repo.join(".git").as_path());
    std::fs::create_dir_all(socket.parent().expect("the socket's directory"))
        .expect("the socket directory");
    let instance: String = instance_argument(repo.as_path());
    // The service the look finds, and which the control kills while the request waits.
    let stand_in: Held = a_process_that_looks_like_the_service(instance.as_str());
    let stand_in_pid: i32 = i32::try_from(stand_in.0.id()).expect("a process ID fits");
    // The peer that behaves as socket activation does: it starts a service when a connection arrives, and that service reads
    //  the request. No manager is started on this machine; this listener is the control's own stand-in for one.
    let listener: UnixListener =
        UnixListener::bind(socket.as_path()).expect("the control's listening socket");
    let (started_told, started_heard) = std::sync::mpsc::channel::<Held>();
    let (alive_told, alive_heard) = std::sync::mpsc::channel::<bool>();
    let (line_told, line_heard) = std::sync::mpsc::channel::<String>();
    let serving_instance: String = instance.clone();
    std::thread::spawn(move || {
        let Ok((accepted, _address)) = listener.accept() else {
            return;
        };
        // SAFETY: `kill` with signal 0 asks whether the process is there and sends nothing.
        let _sent_alive = alive_told.send(unsafe { libc::kill(stand_in_pid, 0) } == 0);
        // The manager starts a service on the connection; this is its stand-in, one process with no child,
        //  owned by the thread that starts it so it cannot outlive this control.
        let _sent_started = started_told.send(a_process_that_looks_like_the_service(
            serving_instance.as_str(),
        ));
        let mut line: String = String::new();
        let _read = std::io::BufReader::new(accepted).read_line(&mut line);
        let _sent_line = line_told.send(line);
    });
    let held: HeldLook = HeldLook::named(&fixture, "the-look-is-held");
    let armed: [(&str, String); 1] = [(
        git_policy_cli::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_warm_request_control_window::PARK_VARIABLE,
        held.armed(),
    )];
    let refusal: Refusal = std::thread::scope(|scope| {
        let committing = scope.spawn(|| {
            return refusing_commit_with(
                &fixture,
                repo.as_path(),
                runtime.as_path(),
                cache.as_path(),
                &armed,
            );
        });
        held.wait_until_answered();
        // The look has its answer and has not given it: the service it found dies here, by this control's own hand.
        let mut dying: Held = stand_in;
        kill_with_everything_it_started(&mut dying.0);
        held.let_it_go_on();
        return committing.join().expect("the commit's thread ends");
    });
    assert_eq!(
        refusal.observed.code,
        Some(1),
        "the policy refuses the change: {}",
        String::from_utf8_lossy(refusal.observed.stderr.as_slice())
    );
    let mut started: Held = started_heard
        .recv_timeout(PATIENCE)
        .expect("the connection was accepted and started a service");
    let alive_when_accepted: bool = alive_heard
        .recv_timeout(PATIENCE)
        .expect("the control knows whether the found service was there");
    assert!(
        !alive_when_accepted,
        "the connection was accepted after the service the look found was killed"
    );
    let line: String = line_heard
        .recv_timeout(PATIENCE)
        .expect("the started service read the request line");
    assert_eq!(
        line,
        format!(
            "{}\n",
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client(
                &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage::Warm {
                    git_dir: repo.join(".git"),
                    repository: repo.clone()
                }
            )
        ),
        "the line is the client's warm request"
    );
    // The started service is this control's own stand-in. It is ended here, and the control then proves that nothing it
    //  started is left: a service-shaped process that outlived its control kept this test's scope alive on 2026-11-14.
    let group: libc::pid_t = group_of(&started.0);
    kill_with_everything_it_started(&mut started.0);
    assert_nothing_in_group(group);
    remove_settled(&fixture);
}

/// What:
///  A stand-in ends by itself when the process that held its input is gone,
///  and the control proves that nothing of it is left.
/// Why:
///   Integration pass 31 found the stand-ins of this branch outliving their tests on 2026-11-14,
///  reparented to the manager and keeping the test's scope alive for ten minutes.
///  The stand-in waits on a pipe this control holds,
///  so the kernel ends it when the holder goes:
///  that is the ending a test binary killed outright gives it,
///  which no guard inside this process would run for.
///  The control drops the pipe itself rather than killing anything,
///  so what ends the stand-in is the same release the kernel makes when a holder disappears.
#[test]
fn a_stand_in_ends_by_itself_when_the_process_that_held_its_input_is_gone() {
    let fixture: Fixture = fixture("warm-stand-in-ends-with-its-holder");
    let mut stand_in: Held =
        a_process_that_looks_like_the_service("an-instance-no-service-of-this-fixture-has");
    assert!(
        stand_in
            .0
            .try_wait()
            .expect("the stand-in's state")
            .is_none(),
        "the stand-in waits while this control holds its input"
    );
    // Its group is asked while it is there, so the check at the end can name the group it was in.
    let group: libc::pid_t = group_of(&stand_in.0);
    // What a killed test binary leaves: its descriptors close. The pipe's write end is this control's, so dropping it is that ending.
    let held_input: std::process::ChildStdin =
        stand_in.0.stdin.take().expect("the stand-in's input pipe");
    drop(held_input);
    let began: Instant = Instant::now();
    loop {
        if stand_in
            .0
            .try_wait()
            .expect("the stand-in's state")
            .is_some()
        {
            break;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "the stand-in ends when the holder of its input went, and it did not in {:?}",
            began.elapsed()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_nothing_in_group(group);
    remove_settled(&fixture);
}

/// What:
///  What a stand-in service does with the requests it receives.
/// Why:
///  The client's own ending is what these controls read,
///  so the answer is the one fact each control varies.
enum StandInAnswer {
    /// Answer a commit with the failure code given,
    /// which is the answer a real service gives without landing anything.
    Fail(git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode),
    /// Answer a commit with that failure after waiting,
    /// so a control can send a signal into the wait and see whether the request is still the service's when it answers.
    FailAfter {
        code: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode,
        after: Duration,
    },
    /// Answer a commit with nothing,
    /// so its client waits,
    /// and answer a withdrawal that it will never land.
    Hold,
}

/// What:
///  A service that greets like one of this release at `places.socket`,
///  writes `saw` once it has read a commit line,
///  and then answers that commit as `answer` says,
///  and answers every withdrawal with `withdrawn`.
/// Why:
///  A control of what the client records cannot wait for a real service to fail in the one way it wants;
///  a listener that speaks the greeting and the two answers is the smallest thing that is still the wrapper's own protocol,
///  and it starts nothing of the account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = spawnStandIn(socket, saw, { fail: 'rejected' });
/// ```
struct StandIn {
    /// Ends the accepting thread when the control is over,
    /// from the control or from a panic.
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The address the thread listens at,
    /// so the end of the control can wake it.
    socket: PathBuf,
    /// The accepting thread,
    /// joined when the control ends.
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        let _wake = std::os::unix::net::UnixStream::connect(&self.socket);
        if let Some(thread) = self.thread.take() {
            let _joined = thread.join();
        }
    }
}

/// `StandIn`:
/// binds the address,
/// then greets and answers on a thread of its own.
fn stand_in(
    places: &Places,
    saw: &Path,
    answer: StandInAnswer,
) -> StandIn {
    use std::io::{
        BufRead as _,
        BufReader,
        Write as _,
    };
    use std::os::unix::net::{
        UnixListener,
        UnixStream,
    };
    std::fs::create_dir_all(places.socket.parent().expect("parent")).expect("socket directory");
    let listener: UnixListener = UnixListener::bind(&places.socket).expect("the stand-in listens");
    listener
        .set_nonblocking(true)
        .expect("a listener that does not block");
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let watched: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::clone(&stop);
    let marker: PathBuf = saw.to_path_buf();
    let socket: PathBuf = places.socket.clone();
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let mut held: Vec<UnixStream> = Vec::new();
        while !watched.load(std::sync::atomic::Ordering::SeqCst) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            let _nonblocking = stream.set_nonblocking(false);
            let mut greeting: String = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                    version: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                    release: Some(String::from(
                        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE,
                    )),
                },
            );
            greeting.push('\n');
            if (&stream).write_all(greeting.as_bytes()).is_err() {
                continue;
            }
            let mut line: String = String::new();
            let _read = BufReader::new(&stream).read_line(&mut line);
            let mut reply: String = String::new();
            // What a connection the stand-in keeps open is held for: a service answers a commit by closing nothing, so a held
            //  request is the wait a stop arrives in.
            let mut keep: bool = false;
            if line.contains("\"type\":\"commit\"") {
                let _written = std::fs::write(&marker, b"the stand-in read a commit");
                match answer {
                    StandInAnswer::Fail(code) => {
                        reply = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                            &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Failed {
                                id: String::new(),
                                code,
                                cause: None,
                            },
                        );
                        keep = true;
                    }
                    StandInAnswer::FailAfter {
                        code,
                        after,
                    } => {
                        let later: UnixStream = stream
                            .try_clone()
                            .expect("a second handle on the same connection");
                        std::thread::spawn(move || {
                            std::thread::sleep(after);
                            let mut answering: String =
                                git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                                    &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Failed {
                                        id: String::new(),
                                        code,
                                        cause: None,
                                    },
                                );
                            answering.push('\n');
                            let _answered = (&later).write_all(answering.as_bytes());
                        });
                        keep = true;
                    }
                    StandInAnswer::Hold => keep = true,
                }
            } else if line.contains("\"type\":\"withdraw\"") {
                reply = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                    &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Withdrawn {
                        id: String::new(),
                    },
                );
            }
            if !reply.is_empty() {
                reply.push('\n');
                let _answered = (&stream).write_all(reply.as_bytes());
            }
            if keep {
                held.push(stream);
            }
        }
    });
    return StandIn {
        stop,
        socket,
        thread: Some(thread),
    };
}

/// What:
///  A commit the service answered without landing states the answer it gave,
///  and the person is told the same cause in words.
/// Why:
///  Seven stopped records of three hours of one release said only `unidentified`,
///  and one of them was answered by a service in 23 ms:
///  the client knew the answer,
///  printed it,
///  and the record kept none of it.
///  The record must name the route and the failure,
///  so a reader can act without reading the terminal of a command that is over.
#[test]
fn a_commit_the_service_answers_with_a_failure_states_what_the_answer_was() {
    let fixture: Fixture = fixture("timing-service-refused");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-service-refused-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let _stand_in: StandIn = stand_in(
        &places,
        &fixture.root.join("saw-commit"),
        StandInAnswer::Fail(git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode::Rejected),
    );
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    let stderr: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert_eq!(served.code, Some(1), "{stderr}");
    assert!(
        stderr.contains("refused"),
        "the person is told what the service answered: {stderr}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing was committed: {stderr}"
    );
    // What the command was asked to commit is where it was: a commit that was not made costs nothing.
    assert!(
        std::fs::read_to_string(repo.join("a.txt"))
            .expect("a.txt")
            .contains("edit "),
        "the worktree file is as it was"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the stopped commit wrote no record"));
    println!("TIMING RECORD (the service answered a failure): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    assert_eq!(
        record["sends"], 1,
        "the answer is to the one request it sent: {record}"
    );
    assert_eq!(record["stop"]["kind"], "client-failure", "{record}");
    assert_eq!(
        record["stop"]["reason"], "refused",
        "the record names the answer the service gave: {record}"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit no service answered says which bound ran out and that nothing answered,
///  where the record used to say only that something had stopped it.
/// Why:
///  Three of the seven live records spent twenty seconds in one exchange with the service manager and then said
///  `unidentified`;
///  a reader could not tell a manager that answered nothing from a release that would not stop,
///  and the person's own words named the wrong one of the two.
///  The wait here is the client's own start wait,
///  which is the bound the record must name.
#[test]
fn a_commit_nothing_answers_states_the_bound_that_ran_out() {
    use std::os::unix::net::UnixListener;
    let fixture: Fixture = fixture("timing-nothing-answered");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-nothing-answered-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    std::fs::create_dir_all(places.socket.parent().expect("parent")).expect("socket directory");
    // A listener that never accepts: its connections wait in the kernel, which is what a service stopped inside its own
    //  process looks like from outside.
    let _quiet: UnixListener =
        UnixListener::bind(&places.socket).expect("a listener that accepts nothing");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let served = commit_a(&fixture, &repo, runtime_for(name.as_str()).as_path());
    let stderr: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert_eq!(served.code, Some(1), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing was committed: {stderr}"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the stopped commit wrote no record"));
    println!("TIMING RECORD (nothing answered): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    assert_eq!(record["sends"], 0, "no request was ever written: {record}");
    assert_eq!(record["stop"]["kind"], "client-failure", "{record}");
    assert_eq!(
        record["stop"]["reason"], "nothing-answered",
        "the record names the bound that ran out: {record}"
    );
    assert!(
        number(record, "reachMs") >= 9_000,
        "the record states the wait the bound covered: {record}"
    );
    remove_settled(&fixture);
}

// The control that stood here, `a_commit_whose_session_bus_answers_nothing_states_the_bound_that_ran_out`,
//  is deleted, because the state it was written for cannot be made any more.
//  It bound a listener at the runtime directory's `bus` that accepted a connection and answered nothing,
//  which is what a stopped or overloaded service manager looks like from outside,
//  and asserted that the commit ended with exit 1 after twenty seconds in one exchange with that manager,
//  that the record said `manager-did-not-answer`,
//  and that the person read "did not answer" and "20 seconds".
//  The decision of 2026-11-12 took its subject away:
//  "the base's behaviour is what happens whenever the manager is absent,
//  slow,
//  refusing or in error",
//  at lines 140 to 142 of
//  `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`.
//  A commit whose manager answers nothing is served by that base, the wrapper's own start, and lands,
//  which `a_commit_whose_manager_answers_nothing_lands` holds.
//  The deleted control's own arrangement could no longer reach a manager:
//  its command carried no session bus address,
//  and a manager is asked only for a bus inside the session's own runtime directory.
//  The bound a commit states when nothing answers is the client's own start wait,
//  which `a_commit_nothing_answers_states_the_bound_that_ran_out` holds.

/// What:
///  A commit whose service manager answers nothing lands,
///  and that manager's silence costs the commit less than the client's own start wait.
/// Why:
///  The decision of 2026-11-12 makes the wrapper's own start the base every other case falls to.
///  Its own words are at lines 140 to 142 of
///  `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`:
///  "the base's behaviour is what happens whenever the manager is absent,
///  slow,
///  refusing or in error".
///  A manager that takes the bus and answers nothing is the slow one,
///  and the library holds that answer on its own:
///  a manager that has not answered the probe by the probe's bound is no manager to this command
///  (`server_start_through_the_service_manager_tests.rs` of the program library,
///  `a_probe_that_does_not_answer_in_time_is_no_manager`).
///  Nothing joined that to a commit:
///  the program library's `start_and_wait_until_it_answers`,
///  which the wrapper's start is one call of,
///  asks the manager only where the probe answered,
///  so a commit whose manager says nothing is served by the base's own start.
///  This control states that ending,
///  and it is what took the subject of
///  `a_commit_whose_session_bus_answers_nothing_states_the_bound_that_ran_out` away:
///  a manager that answers nothing is a commit that lands.
#[test]
fn a_commit_whose_manager_answers_nothing_lands() {
    let fixture: Fixture = fixture("timing-manager-answers-nothing");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-manager-answers-nothing-{}", std::process::id());
    let runtime: PathBuf = runtime_for(name.as_str());
    std::fs::create_dir_all(runtime.as_path()).expect("the runtime directory");
    // What: the session bus, a listener that accepts the connection and answers nothing.
    // Why:  that is what a stopped or overloaded manager looks like from outside, and it is a socket inside the runtime
    //       directory this command is given, which is the one place a manager of its own session is looked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bus = join(runtime, 'bus'); const silent = listen(bus);
    // ```
    let bus: PathBuf = runtime.join("bus");
    let _bus: UnixListener =
        UnixListener::bind(bus.as_path()).expect("a session bus that accepts and answers nothing");
    // What: how long the manager's own program answers nothing for: the whole bound of the commit that asks it, so only
    //       the probe's own bound can end it and the stand-in never ends by itself.
    // Why:  a stand-in that ended on its own would be a manager that answered, which is the other arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const silentFor = Number(COMMIT_BOUND_SECONDS);
    // ```
    let silent_for: u64 = COMMIT_BOUND_SECONDS
        .parse()
        .expect("the bound of one commit is a number of seconds");
    let asked: PathBuf = fixture.root.join("manager-asked.txt");
    // What: the manager's own program, in the folder the command's PATH puts before every other, as `systemd-run`.
    // Why:  the probe asks the program this name finds (`find_on_path`), so this file is the manager this commit reaches;
    //       it records each ask and then answers nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(join(fixture, 'bin/systemd-run'), `#!/bin/sh\nprintf 'asked\\n' >> '${asked}'\nexec /bin/sleep ${silentFor}\n`);
    // ```
    let program: PathBuf = fixture.root.join("bin").join("systemd-run");
    std::fs::write(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'asked\\n' >> '{}'\nexec /bin/sleep {silent_for}\n",
            asked.display()
        ),
    )
    .expect("a manager that records the ask and answers nothing");
    std::fs::set_permissions(
        program.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the manager's program runs");
    // What: the commit, under the session's two facts: the runtime directory it is given, and a bus inside that directory.
    // Why:  a manager is a manager of this session only where both name the same place (`bus_is_ours`), and the fixture's
    //       environment carries no bus address of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commitACommand(fixture, repo, runtime).env('DBUS_SESSION_BUS_ADDRESS', `unix:path=${bus}`);
    // ```
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command = commit_a_command(&fixture, &repo, runtime.as_path());
    command.env(
        "DBUS_SESSION_BUS_ADDRESS",
        format!("unix:path={}", bus.display()),
    );
    let served = observe(&mut command, b"");
    let stderr: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    println!("COMMIT WITH A MANAGER THAT ANSWERS NOTHING: {stderr}");
    assert_eq!(served.code, Some(0), "the commit landed: {stderr}");
    assert_ne!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "the commit is the branch's new tip: {stderr}"
    );
    // What: the manager's own record of the asks the commit made of it.
    // Why:  a commit that never asked could not have found a manager here, and the sentence this control states is about a
    //       manager that was asked and said nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = readFileSync(asked, 'utf8');
    // ```
    let recorded: String =
        std::fs::read_to_string(asked.as_path()).expect("the manager's program records each ask");
    assert!(
        !recorded.trim().is_empty(),
        "the commit asked the manager of its own session: {stderr}"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the landed commit wrote no record"));
    println!("TIMING RECORD (a manager answers nothing and the commit lands): {record}");
    assert_eq!(record["outcome"], "landed", "{record}");
    // What: the client's own start wait, in milliseconds, as the number the record's `provisionMs` is compared with.
    // Why:  it is the bound a commit states when nothing answers, so a start shorter than it is a start the manager's
    //       silence did not cost the whole of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startWaitMs = START_WAIT.asMilliseconds();
    // ```
    let start_wait_ms: u64 =
        u64::try_from(START_WAIT.as_millis()).expect("ten seconds of milliseconds");
    assert!(
        number(record, "provisionMs") < start_wait_ms,
        "a manager that answered nothing cost this commit's start less than the client's own start wait: {record}"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit the person stops says the signal and the process that sent it,
///  so a record tells a keyboard's interrupt from another program's own bound.
/// Why:
///  A caller that gives up on a slow commit sends the same `SIGTERM` a person's stop sends,
///  and seven records of one release were read as if a person had stopped them:
///  who sent the signal is the one fact that separates the two,
///  and it is in the kernel's own report of the signal.
///  The stand-in holds the commit,
/// so the stop arrives where a real one would:
/// while the command waits.
#[test]
fn a_commit_the_person_stops_states_the_signal_and_who_sent_it() {
    let fixture: Fixture = fixture("timing-signal");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-signal-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let saw: PathBuf = fixture.root.join("saw-commit");
    let _stand_in: StandIn = stand_in(&places, saw.as_path(), StandInAnswer::Hold);
    std::fs::write(repo.join("a.txt"), b"edit by the signal control\n").expect("a.txt");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    // No `timeout` in front of the wrapper: it would forward the stop to the wrapper's whole group and the wrapper's own
    //  answer to it would never be exercised (`binary_fault_run.rs`).
    let mut command: Command = super::fault_run::unbounded_wrapper(
        &fixture,
        repo.as_path(),
        &["commit", "-m", MESSAGE, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    let mut running = super::fault_run::spawn_watched(&fixture, &mut command);
    running.wait_for(saw.as_path());
    let sender: i32 = i32::try_from(std::process::id()).expect("a process ID fits");
    // SAFETY: `kill` takes two numbers and touches no memory of this process; the process is the one the control started.
    assert_eq!(
        unsafe { libc::kill(running.id(), libc::SIGTERM) },
        0,
        "the control sends the stop"
    );
    let finished = running.finish();
    let stderr: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    println!("STOPPED COMMIT: status {:?}: {stderr}", finished.status);
    assert!(
        stderr.contains("interrupted with signal"),
        "the person is told in one line: {stderr}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "the commit was not made: {stderr}"
    );
    assert!(
        std::fs::read_to_string(repo.join("a.txt"))
            .expect("a.txt")
            .contains("edit by the signal control"),
        "the worktree file is as it was"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the interrupted commit wrote no record: {stderr}"));
    println!("TIMING RECORD (interrupted): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    assert_eq!(record["stop"]["kind"], "client-signal", "{record}");
    assert_eq!(record["stop"]["signal"], libc::SIGTERM, "{record}");
    assert_eq!(
        record["stop"]["sender"], sender,
        "the record names the process that sent the stop: {record}"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit whose terminal hangs up while it waits says the signal and who sent it,
///  and is not made.
/// Why:
///  `SIGHUP` is what a closing terminal and `loginctl terminate-session` send,
///  and its default action ends the process where it arrives,
///  so a commit that was waiting left no record at all:
///  the branch did not move,
///  the person's staged work was still staged,
///  and nothing on disk said why the commit did not land.
///  The wait answers it as it answers an interrupt,
///  and the record is written before the command ends by the signal.
#[test]
fn a_commit_the_terminal_hangs_up_on_states_the_signal_and_who_sent_it() {
    let fixture: Fixture = fixture("timing-hangup");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-hangup-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let saw: PathBuf = fixture.root.join("saw-commit");
    let _stand_in: StandIn = stand_in(&places, saw.as_path(), StandInAnswer::Hold);
    std::fs::write(repo.join("a.txt"), b"edit by the hang-up control\n").expect("a.txt");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command = super::fault_run::unbounded_wrapper(
        &fixture,
        repo.as_path(),
        &["commit", "-m", MESSAGE, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    // What: This control holds the read end of standard error full and unread until after the timing record appears.
    // Why:  A line the writer thread is still trying to write then sits in the queue when a signal raised before the wait for
    //       the line ends the process; the held pipe makes that order happen every time, where a busy disk made it rare.
    let (mut child, pipe): (
        Child,
        super::support_a_full_standard_error::PipeNobodyDrains,
    ) = started_on_a_full_pipe(&mut command);
    // The parent's copy of the pipe's write end goes, so the pipe reaches its end when the command ends.
    drop(command);
    let running_id: i32 = i32::try_from(child.id()).expect("a process ID fits");
    let saw_began: Instant = Instant::now();
    while !saw.exists() {
        if let Ok(Some(status)) = child.try_wait() {
            panic!("the wrapper ended with {status:?} before the stand-in read its commit");
        }
        assert!(
            saw_began.elapsed() < PATIENCE,
            "the stand-in never read the commit request"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let sender: i32 = i32::try_from(std::process::id()).expect("a process ID fits");
    // SAFETY: `kill` takes two numbers and touches no memory of this process; the process is the one the control started.
    assert_eq!(
        unsafe { libc::kill(running_id, libc::SIGHUP) },
        0,
        "the control hangs up on the commit"
    );
    // Wait for the timing record the command writes before it ends, so this control knows the line has been handed over.
    let timing_file: PathBuf = repo.join(".git").join(TIMING_FILE);
    let record_began: Instant = Instant::now();
    while !timing_file.exists() {
        assert!(
            record_began.elapsed() < PATIENCE,
            "the hung-up commit never wrote its timing record"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // What: Hold the pipe unread for twice the bound one line waits for a reader before draining it.
    // Why:  This is the held step that makes the old order fail for certain without machine load: a signal raised before the line
    //       is written has already ended the process by now, while a process that waits for the line is still waiting here.
    //       A loaded machine may wake this control late, so the hold is a quarter of what the process waits.
    let held_before_draining: Duration = WARNING_WRITE_CEILING * 2;
    std::thread::sleep(held_before_draining);
    let capacity: usize = pipe.capacity;
    let read_end: OwnedFd = pipe.read_end;
    let (told, heard) = std::sync::mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut file: std::fs::File = std::fs::File::from(read_end);
        let mut bytes: Vec<u8> = Vec::new();
        let _read = std::io::Read::read_to_end(&mut file, &mut bytes);
        let _sent = told.send(bytes);
    });
    let drained: Vec<u8> = match heard.recv_timeout(PATIENCE) {
        Ok(bytes) => bytes,
        Err(_) => {
            // SAFETY: the group number is the one `spawn_owned` made for this child, and the signal goes to that group alone.
            unsafe { libc::kill(-running_id, libc::SIGKILL) };
            panic!("the hung-up commit left standard error open and was ended");
        }
    };
    let status: std::process::ExitStatus = wait_bounded(child, PATIENCE, "the hung-up commit");
    let stderr: String =
        String::from_utf8_lossy(&drained[capacity.min(drained.len())..]).into_owned();
    println!("HUNG-UP COMMIT: status {status:?}: {stderr}");
    assert!(
        stderr.contains("interrupted with signal"),
        "the person is told in one line: {stderr}"
    );
    assert_eq!(
        status.signal(),
        Some(libc::SIGHUP),
        "the command ends by the signal the terminal sent: {stderr}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "the commit was not made: {stderr}"
    );
    assert!(
        std::fs::read_to_string(repo.join("a.txt"))
            .expect("a.txt")
            .contains("edit by the hang-up control"),
        "the worktree file is as it was"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the hung-up commit wrote no record: {stderr}"));
    println!("TIMING RECORD (hung up): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    assert_eq!(record["stop"]["kind"], "client-signal", "{record}");
    assert_eq!(record["stop"]["signal"], libc::SIGHUP, "{record}");
    assert_eq!(
        record["stop"]["sender"], sender,
        "the record names the process that hung up: {record}"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit whose terminal hangs up and whose standard error nobody drains
///  still ends by that signal within the bound its end waits for the line,
///  and a margin.
/// Why:
///  A line written by a thread of its own is waited for before a signal ends the process,
///  and a reader that never drains must not turn that wait into one with no end:
///  the person's terminal is gone,
///  so no line will ever reach it,
///  and the process must still end by its signal.
#[test]
fn a_commit_the_terminal_hangs_up_on_ends_within_its_bound_when_nobody_drains() {
    let fixture: Fixture = fixture("timing-hangup-nobody-drains");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-hangup-nobody-drains-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let saw: PathBuf = fixture.root.join("saw-commit");
    let _stand_in: StandIn = stand_in(&places, saw.as_path(), StandInAnswer::Hold);
    std::fs::write(
        repo.join("a.txt"),
        b"edit by the hang-up control nobody drains\n",
    )
    .expect("a.txt");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command = super::fault_run::unbounded_wrapper(
        &fixture,
        repo.as_path(),
        &["commit", "-m", MESSAGE, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    let (mut child, pipe): (
        Child,
        super::support_a_full_standard_error::PipeNobodyDrains,
    ) = started_on_a_full_pipe(&mut command);
    drop(command);
    let running_id: i32 = i32::try_from(child.id()).expect("a process ID fits");
    let saw_began: Instant = Instant::now();
    while !saw.exists() {
        if let Ok(Some(status)) = child.try_wait() {
            panic!("the wrapper ended with {status:?} before the stand-in read its commit");
        }
        assert!(
            saw_began.elapsed() < PATIENCE,
            "the stand-in never read the commit request"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let sender: i32 = i32::try_from(std::process::id()).expect("a process ID fits");
    // SAFETY: `kill` takes two numbers and touches no memory of this process; the process is the one the control started.
    assert_eq!(
        unsafe { libc::kill(running_id, libc::SIGHUP) },
        0,
        "the control hangs up on the commit"
    );
    let timing_file: PathBuf = repo.join(".git").join(TIMING_FILE);
    let record_began: Instant = Instant::now();
    while !timing_file.exists() {
        assert!(
            record_began.elapsed() < PATIENCE,
            "the hung-up commit never wrote its timing record"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // What: How long after its bound the process may still be there.
    // Why:  The control asks whether the process ends at all; a loaded machine may end it late.
    let margin: Duration = PATIENCE;
    let wait_began: Instant = Instant::now();
    let status: std::process::ExitStatus = wait_bounded(
        child,
        SIGNAL_END_WRITE_CEILING + margin,
        "the hung-up commit whose standard error nobody drains",
    );
    let waited: Duration = wait_began.elapsed();
    println!("HUNG-UP COMMIT NOBODY DRAINS: status {status:?} after {waited:?}");
    assert_eq!(
        status.signal(),
        Some(libc::SIGHUP),
        "the command ends by the signal the terminal sent: {status:?}"
    );
    assert!(
        waited < SIGNAL_END_WRITE_CEILING + margin,
        "the command ends within its bound and margin, not after {waited:?}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "the commit was not made"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: &serde_json::Value = found
        .last()
        .unwrap_or_else(|| panic!("the hung-up commit wrote no record"));
    println!("TIMING RECORD (hung up, nobody drains): {record}");
    assert_eq!(record["outcome"], "stopped", "{record}");
    assert_eq!(record["stop"]["kind"], "client-signal", "{record}");
    assert_eq!(record["stop"]["signal"], libc::SIGHUP, "{record}");
    assert_eq!(
        record["stop"]["sender"], sender,
        "the record names the process that hung up: {record}"
    );
    drop(pipe);
    remove_settled(&fixture);
}

/// What:
///  A signal the caller shielded a commit from,
/// the way `nohup` shields a program,
/// is no stop of that commit:
///  the request is still the service's when the service answers,
/// so the record names the service's answer.
/// Why:
///  `nohup` sets `SIGHUP` to `SIG_IGN` and runs the command,
/// and a caller that does means the commit to survive a closing terminal:
///  native Git lands such a commit,
///  and the wrapper landed it until the wait began answering a hang-up.
///  Answering it by replacing the caller's ignore withdrew the request and ended the process by the signal the caller
///  shielded it from,
/// which is a commit that fails where real Git lands one (`SPEC.md`,
/// "Merges and commits never fail"),
///  and the preparation's own relay already keeps an inherited ignore for the same reason
/// (`process/signal_relay.rs`,
/// "A signal the parent ignores stays ignored").
///  The service here answers only after the signal was sent,
/// so the two endings are told apart by what the service saw:
/// the answer to the request,
/// or a withdrawal.
#[test]
fn a_commit_the_caller_shielded_from_the_hang_up_is_not_stopped_by_it() {
    let record: serde_json::Value = shielded_and_answered("timing-shielded-hangup", libc::SIGHUP);
    assert_eq!(
        record["stop"]["kind"], "client-failure",
        "the request stayed the service's after the hang-up the caller ignored, so its answer is what stopped the commit: {record}"
    );
    assert_eq!(
        record["stop"]["reason"], "refused",
        "the record names the answer the service gave: {record}"
    );
}

/// What:
///  The same for a quit,
///  which a caller shields the same way and which the wait answers the same way.
/// Why:
///  `SIGQUIT` reached the watch in the same change as the hang-up,
///  and a caller that ignores it means the command to survive it;
///  one control per signal keeps the fault each one causes legible.
#[test]
fn a_commit_the_caller_shielded_from_the_quit_is_not_stopped_by_it() {
    let record: serde_json::Value = shielded_and_answered("timing-shielded-quit", libc::SIGQUIT);
    assert_eq!(
        record["stop"]["kind"], "client-failure",
        "the request stayed the service's after the quit the caller ignored: {record}"
    );
    assert_eq!(
        record["stop"]["reason"], "refused",
        "the record names the answer the service gave: {record}"
    );
}

/// What:
///  The control that the arms above can tell the two endings apart:
///  a commit whose caller did **not** ignore the stop withdraws its request,
///  and the record names the signal instead of the service's answer.
/// Why:
///  A shielded signal and an answered one end differently only if the signal reaches the wait at all,
///  so this arm proves the harness puts one into the wait and the wait acts on a signal it must.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = run({signal: 'SIGTERM', ignored: false}); expect(record.stop.kind).toBe('client-signal');
/// ```
#[test]
fn a_commit_the_caller_did_not_shield_is_stopped_by_the_stop() {
    use std::os::unix::process::CommandExt as _;
    let fixture: Fixture = fixture("timing-unshielded-stop");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-unshielded-stop-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let saw: PathBuf = fixture.root.join("saw-commit");
    // A service that holds the request, so only the wait can end this command.
    let _stand_in: StandIn = stand_in(&places, saw.as_path(), StandInAnswer::Hold);
    std::fs::write(repo.join("a.txt"), b"edit by the unshielded control\n").expect("a.txt");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command = super::fault_run::unbounded_wrapper(
        &fixture,
        repo.as_path(),
        &["commit", "-m", MESSAGE, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    // SAFETY: between fork and exec only `setrlimit`, an async-signal-safe call, runs; a quit could dump core.
    unsafe {
        command.pre_exec(|| {
            let _core_file: std::io::Result<()> =
                crate::support_resource_limits::LimitKind::CoreFile.apply(0, 0);
            return Ok(());
        });
    }
    let running = super::fault_run::spawn_watched(&fixture, &mut command);
    let began: Instant = Instant::now();
    while !saw.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the request never reached the service"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // SAFETY: `kill` takes two numbers and touches no memory of this process; the process is the one the control started.
    assert_eq!(
        unsafe { libc::kill(running.id(), libc::SIGTERM) },
        0,
        "the control sends the stop the caller did not ignore"
    );
    let finished = running.finish();
    let stderr: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    println!("UNSHIELDED COMMIT: status {:?}: {stderr}", finished.status);
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing landed under a stop that was answered: {stderr}"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: serde_json::Value = found
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("the stopped commit wrote no record: {stderr}"));
    println!("TIMING RECORD (unshielded): {record}");
    assert_eq!(
        record["stop"]["kind"], "client-signal",
        "the wait answers a stop its caller did not ignore: {record}"
    );
    assert_eq!(record["stop"]["signal"], libc::SIGTERM, "{record}");
    remove_settled(&fixture);
}

/// What:
///  One commit with `signal` ignored in the child before it runs (`nohup`'s own shape),
///  sent `signal` once the service has read its request,
///  whose service answers the request only afterwards:
///  the record the commit wrote.
/// Why:
///  The caller's ignore is set in `pre_exec`,
/// exactly as `nohup` sets it before it execs,
///  and the signal is sent after the stand-in read the request but before its answer,
/// so the signal is in the wait and never in the preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(wrapper, ['commit'], {preExec: () => ignore(signal)}); await readRequest(); kill(child, signal); return recordOf(child);
/// ```
fn shielded_and_answered(
    label: &str,
    signal: libc::c_int,
) -> serde_json::Value {
    use std::os::unix::process::CommandExt as _;
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("{label}-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let saw: PathBuf = fixture.root.join("saw-commit");
    // The service answers the request a moment after it read it, which is after the signal was sent.
    let _stand_in: StandIn = stand_in(
        &places,
        saw.as_path(),
        StandInAnswer::FailAfter {
            code: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode::Rejected,
            after: Duration::from_millis(1_200),
        },
    );
    std::fs::write(repo.join("a.txt"), b"edit by the shielded control\n").expect("a.txt");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let mut command: Command = super::fault_run::unbounded_wrapper(
        &fixture,
        repo.as_path(),
        &["commit", "-m", MESSAGE, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    // Why the core limit too: without the fix the command ends by the signal it was shielded from, and a quit dumps core;
    //  the control states an ending and never leaves a core file behind for it.
    // SAFETY: between fork and exec only `signal` and `setrlimit`, async-signal-safe calls, run, and they set the
    //  disposition `nohup` sets for the command it starts.
    unsafe {
        command.pre_exec(move || {
            libc::signal(signal, libc::SIG_IGN);
            let _core_file: std::io::Result<()> =
                crate::support_resource_limits::LimitKind::CoreFile.apply(0, 0);
            return Ok(());
        });
    }
    let running = super::fault_run::spawn_watched(&fixture, &mut command);
    let began: Instant = Instant::now();
    while !saw.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the request never reached the service"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // SAFETY: `kill` takes two numbers and touches no memory of this process; the process is the one the control started.
    assert_eq!(
        unsafe { libc::kill(running.id(), signal) },
        0,
        "the control sends signal {signal} to the commit"
    );
    let finished = running.finish();
    let stderr: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    println!(
        "SHIELDED COMMIT (signal {signal}): status {:?}: {stderr}",
        finished.status
    );
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]),
        before,
        "nothing landed in this control: {stderr}"
    );
    let found: Vec<serde_json::Value> = records(&repo);
    let record: serde_json::Value = found
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("the commit wrote no record: {stderr}"));
    println!("TIMING RECORD (signal {signal}, shielded): {record}");
    remove_settled(&fixture);
    return record;
}

/// What:
///  A commit whose client is killed while it waits is not made,
///  everything that was staged is still staged,
///  and nothing lands later by itself.
/// Why:
///  This is the one cause a record cannot name,
/// because the process that writes the record is the one that was killed:
///  a caller that gives up on a slow commit kills it exactly this way,
///  and the owner's rule is that such a commit ends as one of two things and nothing else.
///  The client used to survive as an orphan whose request landed from the snapshot taken at its start;
///  since `65cc3dddd6` the service drops a request whose connection closed before it landed,
///  and this control reads the whole of that promise from outside:
///  the branch did not move,
/// the index still holds the change,
/// and the service says it dropped the request.
#[test]
fn a_commit_whose_client_is_killed_while_it_waits_is_not_made() {
    let fixture: Fixture = fixture("timing-client-killed");
    let repo: PathBuf = base_repository(&fixture);
    let name: String = format!("timing-client-killed-{}", std::process::id());
    let places: Places = places_for(&fixture, name.as_str(), &repo);
    let instance: String = instance_argument(&repo);
    let _service: Held = spawn_service(
        fixture.root.as_path(),
        &places,
        SAFETY_IDLE_SECONDS,
        &["--instance", instance.as_str()],
    );
    let base: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    // A change the person staged, so "everything they staged is still staged" is a fact this control can read. It is not the
    //  file the foreign commit names, which that commit takes for itself.
    std::fs::write(repo.join("c.txt"), b"staged by the killed control\n").expect("c.txt");
    crate::support_running_a_command_and_reading_the_answer::git(
        &fixture,
        &repo,
        &["add", "--", "c.txt"],
    );
    let staged: String = git_text(&fixture, &repo, &["diff", "--cached", "--name-only"]);
    assert_eq!(
        staged.trim(),
        "c.txt",
        "the change is staged before the commit"
    );
    // A foreign commit holds the repository's index, so this commit waits in the service's landing.
    let (mut holder, release): (Child, PathBuf) = foreign_commit_until_released(&fixture, &repo, 0);
    let mut command: Command =
        super::fault_run::unbounded_wrapper(&fixture, repo.as_path(), &["commit", "-m", MESSAGE]);
    command.env("XDG_RUNTIME_DIR", runtime_for(name.as_str()).as_path());
    let running = super::fault_run::spawn_watched(&fixture, &mut command);
    // What: The commit is given time to prepare and send before the caller gives up on it.
    // Why:  The landing logs nothing while it waits for a foreign lock, so the control measures the wait it grants instead:
    //       a preparation, a build and a send take milliseconds, and five seconds is far beyond any of them.
    std::thread::sleep(Duration::from_secs(5));
    // SAFETY: `kill` takes two numbers and touches no memory of this process; the process is the one the control started.
    assert_eq!(
        unsafe { libc::kill(running.id(), libc::SIGKILL) },
        0,
        "the caller gives up and kills the commit"
    );
    let _finished = running.finish();
    std::fs::write(&release, b"").expect("the foreign commit is told to let go");
    // What: the foreign commit's standard error is read to its end on a thread of its own.
    // Why:  a commit that writes more than a pipe holds would be blocked by this thread's own wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = drain(holder.stderr);
    // ```
    let (said, _ended) = draining(holder.stderr.take().expect("piped standard error"));
    // What: `wait_within` waits for the foreign commit under `PATIENCE` and ends it at that bound, answering its status.
    // Why:  `wait_with_output` waits for the child with no end, and this control reads the status and the text alone;
    //       `PATIENCE` is the deadline the controls of this file give the holder they start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(holder, PATIENCE);
    // ```
    let status: std::process::ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(holder, PATIENCE)
            .expect("the foreign commit ends within the patience of this file");
    assert!(
        status.success(),
        "{}",
        String::from_utf8_lossy(
            said.lock()
                .expect("the bytes of the holder's standard error")
                .as_slice()
        )
    );
    // The service gets time to land anything it is going to land before the branch is read.
    std::thread::sleep(Duration::from_secs(5));
    println!(
        "SERVICE LOG: {}",
        std::fs::read_to_string(&places.log).unwrap_or_default()
    );
    // The foreign commit is the branch's only new commit: the killed commit's own work landed nothing.
    assert_eq!(
        git_text(
            &fixture,
            &repo,
            &[
                "log",
                "--reverse",
                "--format=%s",
                format!("{base}..HEAD").as_str()
            ]
        ),
        "foreign\n",
        "nothing landed after the client was killed"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["diff", "--cached", "--name-only"]),
        staged,
        "what was staged is still staged"
    );
    // Nothing is left for a restart to finish: the intents of the landing are gone.
    let intents: String = format!(
        ".{}",
        git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION
    );
    let left: Vec<String> = std::fs::read_dir(fixture.root.join("journal"))
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .filter(|entry_name| {
                    return entry_name.ends_with(intents.as_str());
                })
                .collect();
        })
        .unwrap_or_default();
    assert!(
        left.is_empty(),
        "no batch is left for a restart to finish: {left:?}"
    );
    remove_settled(&fixture);
}
