//! Controls of the look at a quiet service:
//!  a child process stands for the service,
//!  one that sleeps for good,
//!  one that keeps running,
//!  one a signal holds and one that ended,
//!  and a commit's own wait is run against a listener whose note names such a child.

use super::*;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_send_and_wait::submit;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
    ManagerAnswer,
    ManagerWatch,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_wait_for_the_service::STARTING_NOTICE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ALLOWED_MODES,
    Change,
    CommitRequest,
    PROTOCOL_VERSION,
    RELEASE,
    ServiceMessage,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    spawn_owned_quiet,
    track_for_this_thread,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::io::{
    BufRead,
    BufReader,
    Write,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::time::Instant;

/// How long the client of these controls lets its service say nothing before it looks at the process.
const QUICK_SILENCE: Duration = Duration::from_millis(400);

/// The longest a control waits for anything.
const PATIENCE: Duration = Duration::from_secs(60);

/// How long the working stand-ins say nothing:
/// many silence bounds.
const LONG_QUIET: Duration = Duration::from_secs(4);

/// A shell that runs again every few milliseconds,
/// as a service that is at work does.
const AT_WORK: &[&str] = &["/bin/sh", "-c", "while :; do sleep 0.02; done"];

/// A program that sleeps for good,
/// as a service stuck inside itself does.
const ASLEEP: &[&str] = &["/bin/sleep", "600"];

/// The child that stands for the service's process,
/// ended when the control lets it go.
struct StandInProcess(Option<Child>);

impl StandInProcess {
    fn start(command_line: &[&str]) -> Self {
        let mut command: Command = Command::new(command_line[0]);
        command.args(&command_line[1..]);
        let child: Child = spawn_owned_quiet(&mut command).expect("the stand-in process");
        return Self(Some(child));
    }

    fn pid(&self) -> i32 {
        return self.0.as_ref().expect("the child runs").id().cast_signed();
    }

    fn signal(
        &self,
        signal: libc::c_int,
    ) {
        // SAFETY: `kill` takes no pointers; the number is this control's own child, which is not reaped yet.
        assert_eq!(
            unsafe { libc::kill(self.pid(), signal) },
            0,
            "signal the stand-in"
        );
    }

    fn end(&mut self) {
        let Some(child) = self.0.take() else { return };
        // SAFETY: as above, with the child's own group, which `spawn_owned` made.
        let _sent = unsafe { libc::kill(-child.id().cast_signed(), libc::SIGKILL) };
        let _reaped = wait_within(child, PATIENCE);
    }

    /// Waits until the program has finished starting and only sleeps:
    /// state `S`,
    /// and no turn on a processor between two readings.
    /// A program that just started may read as sleeping and run again a moment later,
    /// which a threaded run of these controls met.
    fn until_asleep(&self) {
        self.until_state('S');
        let task: PathBuf = PathBuf::from(format!("/proc/{}/task/{}", self.pid(), self.pid()));
        let began: Instant = Instant::now();
        let mut before: Option<u64> = scheduled(task.as_path());
        loop {
            std::thread::sleep(QUICK_SILENCE);
            let now: Option<u64> = scheduled(task.as_path());
            if now == before {
                return;
            }
            before = now;
            assert!(began.elapsed() < PATIENCE, "the stand-in never fell asleep");
        }
    }

    /// Waits until the kernel reports the process's state as `state`.
    fn until_state(
        &self,
        state: char,
    ) {
        let began: Instant = Instant::now();
        loop {
            let line: String = std::fs::read_to_string(format!("/proc/{}/stat", self.pid()))
                .expect("the stand-in's status");
            if parse_activity(line.as_str()).map(|(found, _)| return found) == Some(state) {
                return;
            }
            assert!(
                began.elapsed() < PATIENCE,
                "the stand-in never reached {state}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for StandInProcess {
    fn drop(&mut self) {
        self.end();
    }
}

/// A short folder of the control's own,
/// because one socket address holds 107 bytes.
fn folder(name: &str) -> PathBuf {
    let parent: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("a home directory")
        .join("temp/agent")
        .join(format!("q{}-{name}", std::process::id()));
    std::fs::create_dir_all(parent.as_path()).expect("the short folder");
    track_for_this_thread(parent.as_path());
    return parent;
}

/// The address `<folder>/s.sock` with the note beside it that names `process`.
fn address_of(
    folder: &Path,
    process: &StandInProcess,
) -> Bind {
    std::fs::write(
        folder.join("s.pid"),
        note_text(process.pid()).expect("the note of the stand-in"),
    )
    .expect("write the note");
    return Bind::Path(folder.join("s.sock"));
}

#[test]
fn an_address_with_no_note_shows_nothing() {
    let place: PathBuf = folder("nonote");
    let mut watch: WatchOfASilentService = WatchOfASilentService::default();
    assert_eq!(
        watch.look(&Bind::Path(place.join("s.sock"))),
        ServiceIs::Unseen
    );
    assert_eq!(
        watch.look(&Bind::Abstract(String::from("no-note"))),
        ServiceIs::Unseen
    );
    assert_eq!(ServiceIs::Unseen.words(QUICK_SILENCE), None);
}

#[test]
fn a_process_that_sleeps_through_two_looks_is_stuck() {
    let process: StandInProcess = StandInProcess::start(ASLEEP);
    let address: Bind = address_of(folder("asleep").as_path(), &process);
    process.until_asleep();
    let mut watch: WatchOfASilentService = WatchOfASilentService::default();
    assert!(watch.look(&address).is_working(), "one look cannot show it");
    std::thread::sleep(QUICK_SILENCE);
    let found: ServiceIs = watch.look(&address);
    assert_eq!(
        found,
        ServiceIs::Stuck {
            pid: process.pid()
        }
    );
    assert!(
        found
            .words(QUICK_SILENCE)
            .expect("words")
            .contains("is stuck")
    );
    watch.forget();
    assert!(
        watch.look(&address).is_working(),
        "a forgotten look starts over"
    );
}

#[test]
fn a_process_that_runs_between_looks_is_working() {
    let process: StandInProcess = StandInProcess::start(AT_WORK);
    let address: Bind = address_of(folder("atwork").as_path(), &process);
    let mut watch: WatchOfASilentService = WatchOfASilentService::default();
    for _ in 0..4 {
        let found: ServiceIs = watch.look(&address);
        assert!(found.is_working(), "{found:?}");
        std::thread::sleep(QUICK_SILENCE);
    }
}

#[test]
fn a_process_a_signal_holds_is_stopped_at_the_first_look() {
    let process: StandInProcess = StandInProcess::start(ASLEEP);
    let address: Bind = address_of(folder("stopped").as_path(), &process);
    process.signal(libc::SIGSTOP);
    process.until_state('T');
    let found: ServiceIs = WatchOfASilentService::default().look(&address);
    assert_eq!(
        found,
        ServiceIs::Stopped {
            pid: process.pid()
        }
    );
    assert!(
        found
            .words(QUICK_SILENCE)
            .expect("words")
            .contains("is stopped")
    );
}

#[test]
fn a_process_that_ended_is_named_as_ended() {
    let mut process: StandInProcess = StandInProcess::start(ASLEEP);
    let pid: i32 = process.pid();
    let address: Bind = address_of(folder("ended").as_path(), &process);
    process.end();
    let found: ServiceIs = WatchOfASilentService::default().look(&address);
    assert_eq!(
        found,
        ServiceIs::Ended {
            pid
        }
    );
    assert!(
        found
            .words(QUICK_SILENCE)
            .expect("words")
            .contains("has ended")
    );
}

/// The settings of one commit's client against the stand-in listener.
fn config(address: Bind) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address,
        activation: Activation::Managed,
        start_wait: Duration::from_secs(1),
        heartbeat_silence: QUICK_SILENCE,
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: PATIENCE,
        withdraw_ceiling: PATIENCE,
        waiting_notice_after: PATIENCE,
        extra_wait: Duration::from_secs(1),
        start_ceiling: Duration::from_secs(2),
    };
}

/// A request the stand-in listener never looks at.
fn request() -> CommitRequest {
    return CommitRequest {
        id: String::from("quiet-control"),
        repository: PathBuf::from("/nowhere"),
        common_dir: PathBuf::from("/nowhere/.git"),
        git_dir: PathBuf::from("/nowhere/.git"),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        base: "a".repeat(40),
        changes: vec![Change {
            path: PathBuf::from("a.txt"),
            mode: ALLOWED_MODES[0],
            blob: Some("b".repeat(40)),
        }],
        message: String::from("m\n"),
        author: None,
        committer: String::from("T <t@example.invalid> 1793535889 +0000"),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: PathBuf::from("/nowhere/.git/index"),
        scratch: PathBuf::from(
            "/nowhere/.git/monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-quiet-control-0",
        ),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
}

/// Sends one message of the service on `stream`.
fn say(
    mut stream: &UnixStream,
    message: &ServiceMessage,
) {
    let line: String = format!("{}\n", encode_service(message));
    let _sent = stream.write_all(line.as_bytes());
}

fn greet(stream: &UnixStream) {
    say(
        stream,
        &ServiceMessage::Welcome {
            version: PROTOCOL_VERSION,
            release: Some(String::from(RELEASE)),
        },
    );
}

/// Whether a whole request line arrived:
/// a connection the client gave up gives none.
fn read_request(stream: &UnixStream) -> bool {
    let mut line: String = String::new();
    let _read = BufReader::new(stream).read_line(&mut line);
    return line.ends_with('\n');
}

/// Where a stand-in records the moment its long quiet began.
type QuietMark = Arc<Mutex<Option<Instant>>>;

/// Marks the start of the stand-in's long quiet and sleeps through it.
fn quiet_for_long(mark: &QuietMark) {
    *mark.lock().expect("the quiet mark") = Some(Instant::now());
    std::thread::sleep(LONG_QUIET);
}

/// Every connection,
/// the queued ones too,
/// is served once the quiet is over.
fn serves_after_the_quiet(
    listener: &UnixListener,
    mark: &QuietMark,
) {
    quiet_for_long(mark);
    for connection in listener.incoming() {
        let Ok(stream) = connection else { return };
        greet(&stream);
        if read_request(&stream) {
            say(&stream, &landed());
        }
    }
}

fn landed() -> ServiceMessage {
    return ServiceMessage::Landed {
        id: String::from("quiet-control"),
        commit: "c".repeat(40),
        already: false,
        landing: None,
    };
}

/// What one commit's client came to,
/// what it told the person,
/// when it ended and when the stand-in began its quiet.
struct Came {
    answered: Result<Submitted, ClientFailure>,
    said: String,
    took: Duration,
    ended: Instant,
    quiet_began: Option<Instant>,
}

/// Runs one commit's client against `service`,
/// which plays on a thread of its own with the listener at `address`.
/// The client runs on another thread,
/// so a client that waits for good fails the control at `PATIENCE`.
fn commit_against(
    settings: ClientConfig,
    service: fn(&UnixListener, &QuietMark),
) -> Came {
    let Bind::Path(socket) = &settings.address else {
        panic!("these controls use a path");
    };
    let listener: UnixListener = UnixListener::bind(socket).expect("the stand-in listener");
    let quiet: QuietMark = Arc::new(Mutex::new(None));
    let service_quiet: QuietMark = Arc::clone(&quiet);
    std::thread::spawn(move || service(&listener, &service_quiet));
    let (sender, receiver) = mpsc::channel::<Came>();
    std::thread::spawn(move || {
        let mut notices: Vec<u8> = Vec::new();
        let began: Instant = Instant::now();
        let answered = submit(&settings, &request(), &mut notices);
        let ended: Instant = Instant::now();
        let _received = sender.send(Came {
            answered,
            said: String::from_utf8(notices).expect("UTF-8"),
            took: ended.duration_since(began),
            ended,
            quiet_began: None,
        });
    });
    let mut came: Came = receiver
        .recv_timeout(PATIENCE)
        .expect("the client ends within the control's patience");
    came.quiet_began = *quiet.lock().expect("the quiet mark");
    return came;
}

fn assert_landed(came: &Came) {
    assert_eq!(
        came.answered,
        Ok(Submitted::Landed {
            commit: "c".repeat(40),
            already: false
        }),
        "{}",
        came.said
    );
}

/// Asserts the client ended no earlier than one quiet period after the stand-in began its quiet.
fn assert_waited_through_the_quiet(came: &Came) {
    let quiet_began: Instant = came
        .quiet_began
        .expect("the stand-in records when its quiet began");
    let after_the_quiet_began: Duration = came.ended.duration_since(quiet_began);
    assert!(
        after_the_quiet_began >= LONG_QUIET,
        "the client ended {after_the_quiet_began:?} after the stand-in's quiet began"
    );
}

/// The service takes the request and says nothing for many silence bounds,
/// then answers on the same connection.
fn quiet_then_lands(
    listener: &UnixListener,
    mark: &QuietMark,
) {
    let (stream, _) = listener.accept().expect("the client connects");
    greet(&stream);
    let _whole: bool = read_request(&stream);
    quiet_for_long(mark);
    say(&stream, &landed());
    std::thread::sleep(PATIENCE);
}

#[test]
fn a_working_service_that_says_nothing_is_waited_for_and_the_commit_lands() {
    let process: StandInProcess = StandInProcess::start(AT_WORK);
    let settings: ClientConfig = config(address_of(folder("waits").as_path(), &process));
    let came: Came = commit_against(settings, quiet_then_lands);
    assert_landed(&came);
    assert_waited_through_the_quiet(&came);
    assert!(
        came.said.matches("is alive").count() >= 3,
        "the wait is named again and again: {}",
        came.said
    );
    assert!(
        !came.said.contains("is being sent to it again"),
        "a working service is waited for on the same connection: {}",
        came.said
    );
}

/// The first connection ends after the request,
/// and the later ones are served once the quiet is over.
fn closes_then_serves_late(
    listener: &UnixListener,
    mark: &QuietMark,
) {
    let (first, _) = listener.accept().expect("the first connection");
    greet(&first);
    let _whole: bool = read_request(&first);
    drop(first);
    serves_after_the_quiet(listener, mark);
}

#[test]
fn a_working_service_that_is_late_to_greet_again_is_waited_for() {
    let process: StandInProcess = StandInProcess::start(AT_WORK);
    let settings: ClientConfig = config(address_of(folder("again").as_path(), &process));
    let came: Came = commit_against(settings, closes_then_serves_late);
    assert_landed(&came);
    assert_waited_through_the_quiet(&came);
    assert!(came.said.contains("is alive"), "{}", came.said);
}

#[test]
fn a_working_service_that_is_late_past_the_start_wait_is_waited_for() {
    let process: StandInProcess = StandInProcess::start(AT_WORK);
    let settings: ClientConfig = config(address_of(folder("first").as_path(), &process));
    let came: Came = commit_against(settings, serves_after_the_quiet);
    assert_landed(&came);
    assert_waited_through_the_quiet(&came);
    assert!(came.said.contains("is alive"), "{}", came.said);
}

/// A manager that says the service is running,
/// and takes every request to start it.
fn a_manager() -> ManagerWatch {
    return ManagerWatch {
        bus: PathBuf::from("/nonexistent/bus"),
        unit: String::from("quiet-control.service"),
        socket_unit: String::from("quiet-control.socket"),
        // Also how long a command's first greeting is waited for at each try, so it is not a sliver.
        every: Duration::from_millis(200),
        state: |_bus, _unit| return ManagerAnswer::State(String::from("active")),
        start: |_bus, _unit| return true,
        reset: |_bus, _unit| return true,
    };
}

#[test]
fn a_start_that_takes_long_is_said_again_and_again() {
    let place: PathBuf = folder("start");
    let settings: ClientConfig = ClientConfig {
        started_by_this_command: false,
        start_watch: Some(a_manager()),
        start_ceiling: PATIENCE / 2,
        waiting_notice_after: Duration::from_secs(1),
        ..config(Bind::Path(place.join("s.sock")))
    };
    let came: Came = commit_against(settings, serves_after_the_quiet);
    assert_landed(&came);
    assert!(
        came.said.matches(STARTING_NOTICE).count() >= 3,
        "the wait for the start is named for as long as it lasts: {}",
        came.said
    );
}

#[test]
fn the_successor_of_a_service_that_ended_is_waited_for() {
    let mut process: StandInProcess = StandInProcess::start(ASLEEP);
    let settings: ClientConfig = ClientConfig {
        started_by_this_command: false,
        start_watch: Some(a_manager()),
        start_ceiling: PATIENCE / 2,
        ..config(address_of(folder("successor").as_path(), &process))
    };
    process.end();
    let came: Came = commit_against(settings, closes_then_serves_late);
    assert_landed(&came);
    assert_waited_through_the_quiet(&came);
    assert!(
        came.said.contains("has ended") && came.said.contains("takes its place"),
        "{}",
        came.said
    );
}

/// The request is taken and never answered,
/// and no later connection is greeted.
fn never_answers(
    listener: &UnixListener,
    _mark: &QuietMark,
) {
    let (first, _) = listener.accept().expect("the first connection");
    greet(&first);
    let _whole: bool = read_request(&first);
    let later = listener.accept();
    std::thread::sleep(PATIENCE);
    drop((first, later));
}

#[test]
fn a_stuck_service_ends_the_command_and_is_named() {
    let process: StandInProcess = StandInProcess::start(ASLEEP);
    let settings: ClientConfig = config(address_of(folder("stuck").as_path(), &process));
    process.until_asleep();
    let came: Came = commit_against(settings, never_answers);
    assert_eq!(
        came.answered,
        Err(ClientFailure::ServiceSilent),
        "{}",
        came.said
    );
    assert!(came.said.contains("is stuck"), "{}", came.said);
    assert!(came.took >= QUICK_SILENCE * 2, "{:?}", came.took);
    assert!(came.took < PATIENCE / 2, "{:?}", came.took);
}

#[test]
fn a_stopped_service_ends_the_command_and_is_named() {
    let process: StandInProcess = StandInProcess::start(ASLEEP);
    let settings: ClientConfig = config(address_of(folder("held").as_path(), &process));
    process.signal(libc::SIGSTOP);
    process.until_state('T');
    let came: Came = commit_against(settings, never_answers);
    assert_eq!(
        came.answered,
        Err(ClientFailure::ServiceSilent),
        "{}",
        came.said
    );
    assert!(came.said.contains("is stopped"), "{}", came.said);
    assert!(came.took < PATIENCE / 2, "{:?}", came.took);
}

#[test]
fn a_service_that_ended_and_that_nothing_can_start_again_ends_the_command_and_is_named() {
    let mut process: StandInProcess = StandInProcess::start(ASLEEP);
    let settings: ClientConfig = config(address_of(folder("gone").as_path(), &process));
    process.end();
    let came: Came = commit_against(settings, never_answers);
    assert_eq!(
        came.answered,
        Err(ClientFailure::MayNotHaveLanded),
        "{}",
        came.said
    );
    assert!(came.said.contains("has ended"), "{}", came.said);
    assert!(came.took < PATIENCE / 2, "{:?}", came.took);
}

/// Beats for many notice waits,
/// then the answer.
fn beats_then_lands(
    listener: &UnixListener,
    _mark: &QuietMark,
) {
    let (stream, _) = listener.accept().expect("the client connects");
    greet(&stream);
    let _whole: bool = read_request(&stream);
    let began: Instant = Instant::now();
    while began.elapsed() < LONG_QUIET {
        say(&stream, &ServiceMessage::Heartbeat);
        std::thread::sleep(Duration::from_millis(60));
    }
    say(&stream, &landed());
    std::thread::sleep(PATIENCE);
}

#[test]
fn a_long_wait_on_a_beating_service_says_again_and_again_that_it_is_waiting() {
    let place: PathBuf = folder("beats");
    let settings: ClientConfig = ClientConfig {
        started_by_this_command: false,
        waiting_notice_after: Duration::from_millis(500),
        ..config(Bind::Path(place.join("s.sock")))
    };
    let came: Came = commit_against(settings, beats_then_lands);
    assert_landed(&came);
    // One line in each notice wait from the second one on, so fewer than one for each message.
    let said: usize = came
        .said
        .matches("Still waiting for the commit service")
        .count();
    assert!((3..=7).contains(&said), "{said}: {}", came.said);
}
