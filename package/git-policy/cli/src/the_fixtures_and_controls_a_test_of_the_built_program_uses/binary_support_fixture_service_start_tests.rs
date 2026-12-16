//! What:
//!  The controls of the two roads a fixture's service could take into this machine's journal:
//!  the standard error that decides whether its lines go there as datagrams,
//!  and the native socket its own entries are sent to.
//! Why:
//!  On 2026-11-14 this machine's user journal held twelve lines of services saying their release at start,
//!  written by debug builds in two agents' worktrees,
//!  in units that were those agents' transient scopes.
//!  A service decides both roads from its own environment
//!  (`journald_native_the_sink.rs`,
//!  `client_journal.rs`),
//!  and a disposable `HOME` and `XDG_RUNTIME_DIR` move neither:
//!  the socket is a fixed path of this machine,
//!  and the stream is the one the process running the tests was given.
//!  So the support every fixture's service is started through answers both,
//!  and these controls read that answer,
//!  show the road it closes really carries a service's words when it is open,
//!  and show the service still says them where a control reads them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(supportEnv.JOURNAL_STREAM).toBeUndefined();          // the support takes the trigger away
//! expect(entriesAt(standIn)).toEqual([...]);                   // and the road really carries, when it is open
//! expect(linesOf(fixtureLog)).toContain('started release=');   // while the service still speaks
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::{
    journal_nobody_listens_at,
    service_command,
};
use std::ffi::OsStr;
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

/// How long a control waits for a state it started,
/// which is far beyond what a healthy run needs.
const PATIENCE: Duration = Duration::from_secs(30);

/// The pause between two looks at a state a control waits for.
const LOOK_EVERY: Duration = Duration::from_millis(20);

/// The words the service says of itself before it answers anything,
/// which is the line the incident's twelve held.
const STARTED: &str = "started release=";

/// A service process that is ended when the control ends,
/// whether it passed or panicked.
struct Held(Child);

impl Drop for Held {
    fn drop(&mut self) {
        let _killed = self.0.kill();
        reap_a_service_this_control_ended(&mut self.0);
    }
}

/// What:
///  Reaps a service this control has just ended,
///  within this file's own patience.
/// Why:
///  A control may not wait for a child without a bound
///  (`checking_the_source_tree_against_the_rules/every_test_wait_is_bounded_tests.rs`),
///  and a killed service ends at once,
///  so this loop is the end of the child and never a wait for work.
///  A service that is still there when the patience passes is left to the harness's own backstop,
///  which ends the test with the child named.
fn reap_a_service_this_control_ended(child: &mut Child) {
    let began: Instant = Instant::now();
    while began.elapsed() < PATIENCE {
        match child.try_wait() {
            Ok(Some(_ended)) => return,
            Ok(None) => std::thread::sleep(LOOK_EVERY),
            Err(_unreadable) => return,
        }
    }
}

/// What the support states about one name of the service's environment.
enum Stated {
    /// The support takes the name away from the child.
    Taken,
    /// The support gives it this value.
    Given(String),
    /// The support says nothing of it,
    /// so the child inherits whatever the run has.
    Inherited,
}

/// What:
///  What the support states about `name` in the command it builds.
/// Why:
///  `Command` keeps the edits apart from the environment it inherits,
/// and a name it removes is an entry with no value:
///  that entry is the support's answer,
///  and no control can hand its child a variable the run itself does not have without writing that entry.
fn stated(
    command: &Command,
    name: &str,
) -> Stated {
    for (said, value) in command.get_envs() {
        if said != OsStr::new(name) {
            continue;
        }
        return match value {
            None => Stated::Taken,
            Some(text) => Stated::Given(text.to_string_lossy().into_owned()),
        };
    }
    return Stated::Inherited;
}

/// What:
///  The identity `$JOURNAL_STREAM` carries for the file at `path`:
///  its device and inode,
///  as `systemd.exec(5)` words it.
fn identity_of(path: &Path) -> String {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path).expect("the file a service writes to");
    return format!("{}:{}", metadata.dev(), metadata.ino());
}

/// What:
///  A datagram socket bound on an abstract name of this control's own,
///  emptied by a thread so a sender never blocks,
///  and read for what arrived.
/// Why:
///   The service sends an entry of its own to the journal's native socket when its standard error is the journal,
///  so a control that binds that address reads everything such an entry carried,
///  and an empty answer is the claim.
struct StandIn {
    /// The abstract name the socket is bound at.
    name: String,
    /// Every entry the socket took.
    received: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// Set when the thread that reads the socket should end.
    ending: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl StandIn {
    /// Binds a socket on a name built from `label`,
    /// which this process's number keeps its own.
    fn bound(label: &str) -> Self {
        use std::os::linux::net::SocketAddrExt;
        let name: String = format!("cli-git-test-journal-{}-{label}", std::process::id());
        let address = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
            .expect("an abstract address");
        let socket: std::os::unix::net::UnixDatagram =
            std::os::unix::net::UnixDatagram::bind_addr(&address).expect("the stand-in's socket");
        socket
            .set_read_timeout(Some(LOOK_EVERY))
            .expect("a read timeout");
        let received: std::sync::Arc<std::sync::Mutex<Vec<String>>> =
            std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let ending: std::sync::Arc<std::sync::atomic::AtomicBool> =
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let taken = std::sync::Arc::clone(&received);
        let stop = std::sync::Arc::clone(&ending);
        let _reader: std::thread::JoinHandle<()> = std::thread::spawn(move || {
            let mut page: Vec<u8> = vec![0; 1 << 16];
            while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                if let Ok(count) = socket.recv(page.as_mut_slice()) {
                    taken.lock().expect("the entries").push(
                        String::from_utf8_lossy(page.get(..count).unwrap_or_default()).into_owned(),
                    );
                }
            }
        });
        return Self {
            name,
            received,
            ending,
        };
    }

    /// The address in the spelling the test-only switch reads.
    fn address(&self) -> String {
        return format!("@{}", self.name);
    }

    /// Every entry the socket took.
    fn entries(&self) -> Vec<String> {
        return self.received.lock().expect("the entries").clone();
    }

    /// How many entries the socket took that name the service's start.
    fn starts(&self) -> usize {
        return self
            .entries()
            .iter()
            .filter(|entry| {
                return entry.contains(STARTED);
            })
            .count();
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.ending.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

/// What:
///  Wait until the file at `log` holds a line with `words`.
/// Why:
///  A service says its `started` line before it listens,
///  so a control that reads the log without waiting reads it too early.
/// The wait is bounded,
///  so a service that never said it fails here instead of holding the run.
fn until_the_log_says(
    log: &Path,
    words: &str,
) -> Vec<String> {
    let began: Instant = Instant::now();
    loop {
        let lines: Vec<String> = std::fs::read_to_string(log)
            .map(|text: String| {
                return text.lines().map(str::to_owned).collect();
            })
            .unwrap_or_default();
        if lines.iter().any(|line| {
            return line.contains(words);
        }) {
            return lines;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "the service never said {words} in {} within {PATIENCE:?}: {lines:?}",
            log.display()
        );
        std::thread::sleep(LOOK_EVERY);
    }
}

/// What:
///  The name a service of this control listens at,
///  on an abstract socket of its own.
/// Why:
///   A socket path must fit one socket address and a fixture root is deep
///  (`path must be shorter than SUN_LEN`,
///  measured on a rented machine),
///  so the address is an abstract name built from this process's number and the arm it serves.
fn listening_name(label: &str) -> String {
    return format!(
        "cli-git-test-journal-service-{}-{label}",
        std::process::id()
    );
}

/// What:
///  The support every fixture's service is started through hands it neither road into this machine's journal.
/// Why:
///   The service's standard error decides whether its lines leave as datagrams for
///  `/run/systemd/journal/socket` (`journald_native_the_sink.rs`),
///  and the trigger for that decision is `$JOURNAL_STREAM`,
///  which the process running the tests holds whenever the run is a unit of the user manager:
///  that is the shape the twelve lines of 2026-11-14 were written in.
///  The support states the trigger taken away and a socket nothing listens at,
///  so a service that inherits either from the run reaches no journal.
///  A name nobody stated would be inherited,
///  which is why an absent entry is a finding here and not a pass.
#[test]
fn the_fixture_service_support_takes_both_roads_to_the_machines_journal_away() {
    let support: Command = service_command();
    assert!(
        matches!(
            stated(
                &support,
                git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE
            ),
            Stated::Taken
        ),
        "the support leaves `{}` as the run has it, so a fixture's service under a unit believes its own stream is the \
         journal and sends every line there",
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE
    );
    match stated(
        &support,
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
    ) {
        Stated::Given(text) => {
            assert!(
                text == journal_nobody_listens_at(),
                "the support points the service's own entries at {text}, which is not this process's own unused name"
            );
            assert!(
                text.starts_with('@'),
                "the support's address {text} is a path on this machine, where a journal could listen"
            );
        }
        Stated::Taken | Stated::Inherited => panic!(
            "the support leaves `{}` as the run has it, so a fixture's service sends the entries of its own work to the \
             journal socket of this machine",
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE
        ),
    }
}

/// What:
///  A service handed the trigger and a listening socket carries its words there as datagrams and writes nothing on its
///  own stream,
///  and one handed the listening socket alone carries them there and writes its own line beside them.
/// Why:
///   The control above reads what the support states,
///  and a reader has to know that answer is about something:
///  this one opens the road on purpose and reads the service's words arriving,
///  so the empty answer of the support's own case is a refusal and not a service that said nothing.
///  The trigger is put back by the control itself,
///  which is what a run of the suite under a unit inherits without any line of a control.
///  What it proves:
///  with `$JOURNAL_STREAM` naming the stream the service writes to,
///  the service's start is one datagram at that socket and no line on its stream;
///  with the socket listening and no trigger,
///  the same start is a datagram at that socket and a line on the stream the control gave it,
///  which is the copy a person reads after a start that did not greet (`journald_native_the_sink.rs`).
#[test]
fn a_service_hands_its_words_to_the_journal_only_when_the_roads_are_open() {
    let root: Fixture = fixture("service-journal-roads");
    let stand_in: StandIn = StandIn::bound("roads");
    let open_name: String = listening_name("open");
    let closed_name: String = listening_name("closed");
    // The arm that shows the road carries: the trigger, the stream and the socket are all the service's own.
    let open_log: PathBuf = root.root.join("open.log");
    std::fs::write(open_log.as_path(), b"").expect("the log");
    let open_stream: std::fs::File = std::fs::OpenOptions::new()
        .append(true)
        .open(open_log.as_path())
        .expect("the stream");
    let mut open: Command = service_command();
    open.args(["--journal"])
        .arg(root.root.join("journal"))
        .arg("--abstract")
        .arg(&open_name)
        // The two facts a unit of the user manager hands a service, put here by the control because the support takes
        //  them away and a control may not change the process it runs in.
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE,
            identity_of(open_log.as_path()),
        )
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            stand_in.address(),
        )
        .stderr(Stdio::from(open_stream));
    let carried: Held =
        Held(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut open).expect("the service starts"));
    // With the trigger set, the service's start reaches the socket as one datagram and never its own stream,
    //  so this arm reads what arrived there rather than a line.
    let began: Instant = Instant::now();
    while stand_in.starts() == 0 {
        assert!(
            began.elapsed() < PATIENCE,
            "a service handed the trigger and a listening socket carried nothing to it within {PATIENCE:?}, so this \
             control cannot show that an empty answer means anything: {:?}",
            stand_in.entries()
        );
        std::thread::sleep(LOOK_EVERY);
    }
    assert_eq!(
        stand_in.starts(),
        1,
        "one start is one entry: {:?}",
        stand_in.entries()
    );
    drop(carried);
    // The arm the support makes: the trigger taken away, so the stream alone no longer says the journal is there,
    //  and the socket is a road of its own: the sink asks it, and the line its datagram carried is written beside it.
    let closed_log: PathBuf = root.root.join("closed.log");
    std::fs::write(closed_log.as_path(), b"").expect("the log");
    let closed_stream: std::fs::File = std::fs::OpenOptions::new()
        .append(true)
        .open(closed_log.as_path())
        .expect("the stream");
    let mut closed: Command = service_command();
    closed
        .args(["--journal"])
        .arg(root.root.join("journal"))
        .arg("--abstract")
        .arg(&closed_name)
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            stand_in.address(),
        )
        .stderr(Stdio::from(closed_stream));
    let quiet: Held =
        Held(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut closed).expect("the service starts"));
    let said: Vec<String> = until_the_log_says(closed_log.as_path(), STARTED);
    assert!(
        said.iter().any(|line| {
            return line.contains(STARTED);
        }),
        "the service said nothing of itself, so this arm would pass a service that never ran: {said:?}"
    );
    let waited: Instant = Instant::now();
    while stand_in.starts() < 2 {
        assert!(
            waited.elapsed() < PATIENCE,
            "the second service's start never reached the journal's socket within {PATIENCE:?}: {:?}",
            stand_in.entries()
        );
        std::thread::sleep(LOOK_EVERY);
    }
    assert_eq!(
        stand_in.starts(),
        2,
        "one more start is one more entry at the socket the service found listening: {:?}",
        stand_in.entries()
    );
    drop(quiet);
    remove(&root);
}

/// What:
///  A fixture's service still says what it did,
///  where a control reads it.
/// Why:
///   The control above moves where a service's entries may go,
///  and a change that made the service fail to start,
///  or go quiet,
///  would pass it.
///  So this one starts a service through the support itself,
///  asks it nothing,
///  and reads its own `started` line in the file the fixture gave it.
///  The file is a stream of the control's own,
///  which is what the crate's guide gives a control that reads what its service said
///  (`doc/how-to-write-this-packages-code-and-tests.md`,
///  "Own every child,
///  end it on every path").
#[test]
fn a_fixture_service_still_says_its_release_where_a_control_reads_it() {
    let root: Fixture = fixture("service-journal-still-speaks");
    let log: PathBuf = root.root.join("service.log");
    std::fs::write(log.as_path(), b"").expect("the log");
    let stream: std::fs::File = std::fs::OpenOptions::new()
        .append(true)
        .open(log.as_path())
        .expect("the stream");
    let name: String = listening_name("speaks");
    let mut command: Command = service_command();
    command
        .args(["--journal"])
        .arg(root.root.join("journal"))
        .arg("--abstract")
        .arg(&name)
        .stderr(Stdio::from(stream));
    let started: Held =
        Held(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the service starts"));
    let lines: Vec<String> = until_the_log_says(log.as_path(), STARTED);
    assert!(
        lines.iter().any(|line| {
            return line.contains("release=");
        }),
        "the service named no release: {lines:?}"
    );
    drop(started);
    remove(&root);
}
