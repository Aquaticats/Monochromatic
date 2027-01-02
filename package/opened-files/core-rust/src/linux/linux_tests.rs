//! The Linux hand-over on a `dbus-daemon` of the test's own,
//! with a child process for the public entry that reads the session bus from the environment.

// zbus's `interface` macro expands to an `unwrap` in the generated code, which clippy.toml bans.
#![allow(
    clippy::disallowed_methods,
    reason = "the unwrap is in the code zbus's macro generates for the played refusal service"
)]

use std::collections::HashMap;
use std::io::{
    BufRead,
    BufReader,
    Write,
};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::{
    Duration,
    Instant,
};

use zbus::Connection;
use zbus::Variant;
use zbus::connection::Builder;
use zbus::fdo::RequestNameFlags;

use super::*;
use monochromatic_waiting_in_tests::A_HANG;
use monochromatic_waiting_in_tests::wait_until;

/// How long a stalled holder is allowed to hold up a start in the tests that check the bound.
const STALL_BOUND: Duration = Duration::from_millis(500);
/// The application id every test uses,
/// so it collides with nothing on a private bus.
const APP: &str = "dev.monochromatic.opened-files-test";
/// The application id of the child that takes its bus from the environment.
const CHILD_APP: &str = "dev.monochromatic.opened-files-child";
/// The variable that says a process is the holding child.
const CHILD_ROLE: &str = "OPENED_FILES_TEST_CHILD";
/// What starts every answer line of the child.
const ANSWER: &str = "ANSWER ";
/// The variable that says a process is the child started with no further thread.
const NO_THREAD_CHILD_ROLE: &str = "OPENED_FILES_TEST_NO_THREAD_CHILD";
/// The variable that names the private bus of the no-thread child.
const NO_THREAD_CHILD_BUS: &str = "OPENED_FILES_TEST_NO_THREAD_BUS";
/// How many songs the large call carries.
pub(super) const MANY_SONGS: usize = 100_000;

/// A `dbus-daemon` on an abstract socket,
/// killed on drop.
pub(super) struct PrivateBus {
    /// The daemon process.
    daemon: Child,
    /// The address clients connect to.
    pub(super) address: String,
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        if self.daemon.kill().is_err() || self.daemon.wait().is_err() {
            tracing::debug!("the private bus had already ended");
        }
    }
}

/// Starts a `dbus-daemon` on an abstract socket,
/// which leaves no file behind.
pub(super) fn start_bus() -> PrivateBus {
    let mut daemon = Command::new("dbus-daemon")
        .args([
            "--session",
            "--nofork",
            "--print-address",
            "--address=unix:tmpdir=/tmp",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .expect("dbus-daemon starts");
    let mut address = String::new();
    BufReader::new(daemon.stdout.take().expect("piped"))
        .read_line(&mut address)
        .expect("the daemon prints an address");
    return PrivateBus {
        daemon,
        address: address.trim().to_string(),
    };
}

/// Expects a start that holds the name,
/// and hands its holder back.
pub(super) fn holding_of(started: Started) -> Holder {
    return match started {
        Started::Holding(holder) => holder,
        Started::HandedOver => panic!("the name was taken, not free"),
        Started::Alone => panic!("the start was left alone instead of holding the name"),
    };
}

/// The path the served object of the test's application id has.
fn test_object_path() -> String {
    return object_path_of(APP);
}

/// Sends one raw `Open` call to a served object.
fn raw_open(
    address: &str,
    app_id: &str,
    uris: Vec<String>,
    platform: HashMap<&'static str, Variant<'static>>,
) -> zbus::Result<()> {
    let object_path = object_path_of(app_id);
    return bus_bound::step(A_HANG, async {
        let connection: Connection = Builder::address(address)
            .method_timeout(A_HANG)
            .build()
            .await?;
        let _reply = connection
            .call_method(
                Some(app_id),
                object_path.as_str(),
                Some(APPLICATION_INTERFACE),
                "Open",
                &(uris, platform),
            )
            .await?;
        return Ok(());
    });
}

/// Sends one raw `Activate` call to a served object.
fn raw_activate(
    address: &str,
    app_id: &str,
    platform: HashMap<&'static str, Variant<'static>>,
) -> zbus::Result<()> {
    let object_path = object_path_of(app_id);
    return bus_bound::step(A_HANG, async {
        let connection: Connection = Builder::address(address)
            .method_timeout(A_HANG)
            .build()
            .await?;
        let _reply = connection
            .call_method(
                Some(app_id),
                object_path.as_str(),
                Some(APPLICATION_INTERFACE),
                "Activate",
                &(platform,),
            )
            .await?;
        return Ok(());
    });
}

/// A holder that serves the application interface and never answers.
struct NeverAnsweringHolder {
    /// How many application calls arrived.
    calls: Arc<AtomicUsize>,
    /// How many answers it gave.
    answers: Arc<AtomicUsize>,
}

#[zbus::interface(name = "org.freedesktop.Application")]
impl NeverAnsweringHolder {
    #[zbus(name = "Open")]
    async fn open(
        &self,
        _uris: Vec<String>,
        _platform_data: HashMap<String, zbus::OwnedVariant>,
    ) -> zbus::fdo::Result<()> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let result: zbus::fdo::Result<()> = std::future::pending().await;
        self.answers.fetch_add(1, Ordering::SeqCst);
        return result;
    }

    #[zbus(name = "Activate")]
    async fn activate(
        &self,
        _platform_data: HashMap<String, zbus::OwnedVariant>,
    ) -> zbus::fdo::Result<()> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let result: zbus::fdo::Result<()> = std::future::pending().await;
        self.answers.fetch_add(1, Ordering::SeqCst);
        return result;
    }
}

/// Takes `app_id` on the bus at `address` with a holder that never answers,
/// and gives the connection,
/// the calls it got and the answers it gave.
fn holder_that_never_answers(
    address: &str,
    app_id: &str,
) -> (Connection, Arc<AtomicUsize>, Arc<AtomicUsize>) {
    let app = app_id.to_string();
    let calls = Arc::new(AtomicUsize::new(0));
    let answers = Arc::new(AtomicUsize::new(0));
    let served_calls = Arc::clone(&calls);
    let served_answers = Arc::clone(&answers);
    let object_path = object_path_of(app_id);
    let built: zbus::Result<Connection> = bus_bound::step(A_HANG, async move {
        let connection: Connection = Builder::address(address)
            .method_timeout(A_HANG)
            .serve_at(
                object_path.as_str(),
                NeverAnsweringHolder {
                    calls: served_calls,
                    answers: served_answers,
                },
            )
            .build()
            .await?;
        let _reply = connection
            .request_name_with_flags(app.as_str(), RequestNameFlags::DO_NOT_QUEUE)
            .await?;
        return Ok(connection);
    });
    return (
        built.expect("the holder connects and takes the name"),
        calls,
        answers,
    );
}

#[test]
fn a_start_that_finds_the_name_free_holds_it_and_later_opens_arrive_in_order() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    // Two starts send before the program registers its callback, so both wait in the queue.
    let first = vec![PathBuf::from("/music/one.flac")];
    assert!(matches!(
        hand_over_on(&bus.address, APP, &first, A_HANG),
        Started::HandedOver
    ));
    let second = vec![
        PathBuf::from("/music/z.flac"),
        PathBuf::from("/music/a.flac"),
    ];
    assert!(matches!(
        hand_over_on(&bus.address, APP, &second, A_HANG),
        Started::HandedOver
    ));
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let queued_first = receiver
        .recv_timeout(A_HANG)
        .expect("the first queued open arrives");
    assert_eq!(queued_first.paths, first);
    let queued_second = receiver
        .recv_timeout(A_HANG)
        .expect("the second queued open arrives");
    assert_eq!(queued_second.paths, second);
    // A start after the registration goes straight to the callback.
    let third = vec![PathBuf::from("/music/later.flac")];
    assert!(matches!(
        hand_over_on(&bus.address, APP, &third, A_HANG),
        Started::HandedOver
    ));
    let delivered_third = receiver
        .recv_timeout(A_HANG)
        .expect("the later open arrives");
    assert_eq!(delivered_third.paths, third);
}

#[test]
fn a_start_without_songs_while_the_name_is_held_activates_the_holder_and_ends() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    assert!(matches!(
        hand_over_on(&bus.address, APP, &[], A_HANG),
        Started::HandedOver
    ));
    let activated = receiver
        .recv_timeout(A_HANG)
        .expect("the activation arrives");
    assert!(activated.paths.is_empty());
    assert_eq!(activated.activation_token, None);
    assert!(!activated.start_playing);
}

#[test]
fn a_start_without_songs_forwards_the_play_at_once_flag() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    assert!(matches!(
        hand_over_on_with_flag(&bus.address, APP, &[], true, A_HANG),
        Started::HandedOver
    ));
    let activated = receiver
        .recv_timeout(A_HANG)
        .expect("the activation arrives");
    assert!(activated.paths.is_empty());
    assert!(activated.start_playing, "Activate carries --start-playing");
}

#[test]
fn an_activate_call_carries_the_token_to_the_program() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let platform = HashMap::from([(
        platform_data::ACTIVATION_TOKEN,
        Variant::from("token-for-activation"),
    )]);
    raw_activate(&bus.address, APP, platform).expect("the served object answers Activate");
    let activated = receiver
        .recv_timeout(A_HANG)
        .expect("the activation arrives");
    assert!(activated.paths.is_empty());
    assert_eq!(
        activated.activation_token.as_deref(),
        Some("token-for-activation")
    );
    assert!(!activated.start_playing);
}

#[test]
fn a_start_with_songs_forwards_the_play_at_once_flag() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let song = vec![PathBuf::from("/music/plays.flac")];
    assert!(matches!(
        hand_over_on_with_flag(&bus.address, APP, &song, true, A_HANG),
        Started::HandedOver
    ));
    let delivered = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(delivered.paths, song);
    assert!(delivered.start_playing);
    // A flag of another type counts as absent.
    let wrong_flag = HashMap::from([(platform_data::START_PLAYING, Variant::from("yes"))]);
    raw_open(&bus.address, APP, uris::uris_of(&song), wrong_flag)
        .expect("the served object answers Open");
    let plain = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert!(!plain.start_playing);
}

#[test]
fn the_token_of_the_call_reaches_the_program() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let song = vec!["file:///music/song.flac".to_string()];
    let platform = HashMap::from([(
        platform_data::ACTIVATION_TOKEN,
        Variant::from("token-from-wayland"),
    )]);
    raw_open(&bus.address, APP, song.clone(), platform).expect("the served object answers Open");
    let with_token = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(with_token.paths, vec![PathBuf::from("/music/song.flac")]);
    assert_eq!(
        with_token.activation_token.as_deref(),
        Some("token-from-wayland")
    );
    let hasty_platform = HashMap::from([(
        platform_data::DESKTOP_STARTUP_ID,
        Variant::from("startup-id-old"),
    )]);
    raw_open(&bus.address, APP, song.clone(), hasty_platform)
        .expect("the served object answers Open");
    let with_startup = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(
        with_startup.activation_token.as_deref(),
        Some("startup-id-old")
    );
    let both_platform = HashMap::from([
        (
            platform_data::ACTIVATION_TOKEN,
            Variant::from("wayland-token"),
        ),
        (
            platform_data::DESKTOP_STARTUP_ID,
            Variant::from("startup-id-old"),
        ),
    ]);
    raw_open(&bus.address, APP, song.clone(), both_platform)
        .expect("the served object answers Open");
    let with_both = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(with_both.activation_token.as_deref(), Some("wayland-token"));
    let non_text_platform = HashMap::from([(platform_data::ACTIVATION_TOKEN, Variant::from(true))]);
    raw_open(&bus.address, APP, song.clone(), non_text_platform)
        .expect("the served object answers Open");
    let with_non_text = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(with_non_text.activation_token, None);
    let no_token = HashMap::new();
    raw_open(&bus.address, APP, song, no_token).expect("the served object answers Open");
    let plain = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(plain.activation_token, None);
    assert!(!plain.start_playing);
}

#[test]
fn an_address_that_is_not_a_file_address_is_left_out_and_logged() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    raw_open(
        &bus.address,
        APP,
        vec![
            "https://example.invalid/a.flac".to_string(),
            "file:///music/real.flac".to_string(),
        ],
        HashMap::new(),
    )
    .expect("the served object answers Open");
    let delivered = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(delivered.paths, vec![PathBuf::from("/music/real.flac")]);
}

#[test]
fn a_path_with_a_space_a_quote_and_a_letter_outside_ascii_round_trips_through_the_bus() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let path = PathBuf::from("/run/user/1000/doc/abc123/it's ü.flac");
    assert!(matches!(
        hand_over_on(&bus.address, APP, std::slice::from_ref(&path), A_HANG),
        Started::HandedOver
    ));
    let delivered = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(delivered.paths, vec![path]);
    let non_utf8 = PathBuf::from("/music").join(std::ffi::OsStr::from_bytes(b"caf\xe9.flac"));
    assert!(matches!(
        hand_over_on(&bus.address, APP, std::slice::from_ref(&non_utf8), A_HANG),
        Started::HandedOver
    ));
    let delivered_non_utf8 = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(delivered_non_utf8.paths, vec![non_utf8]);
}

#[test]
fn one_call_with_many_songs_arrives_whole_and_in_order() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let songs: Vec<PathBuf> = (0..MANY_SONGS)
        .map(|number| return PathBuf::from(format!("/music/{number:06}.flac")))
        .collect();
    assert!(matches!(
        hand_over_on(&bus.address, APP, &songs, A_HANG),
        Started::HandedOver
    ));
    let delivered = receiver.recv_timeout(A_HANG).expect("the open arrives");
    assert_eq!(delivered.paths.len(), songs.len());
    assert_eq!(delivered.paths.first(), songs.first());
    assert_eq!(
        delivered.paths.get(MANY_SONGS / 2),
        songs.get(MANY_SONGS / 2)
    );
    assert_eq!(delivered.paths.last(), songs.last());
}

#[test]
fn a_start_without_a_bus_goes_on_alone() {
    let started = hand_over_on(
        "unix:path=/nonexistent/opened-files-test-bus",
        APP,
        &[PathBuf::from("/music/a.flac")],
        STALL_BOUND,
    );
    assert!(matches!(started, Started::Alone));
}

#[test]
fn a_holder_that_does_not_answer_ends_at_the_bound_and_the_start_goes_on_alone() {
    let bus = start_bus();
    let (_owner, calls, answers) = holder_that_never_answers(&bus.address, APP);
    let song = vec![PathBuf::from("/music/a.flac")];
    let (ended_tx, ended_rx) = mpsc::channel();
    let address = bus.address.clone();
    let handle = std::thread::spawn(move || {
        let started_at = Instant::now();
        let started = hand_over_on(&address, APP, &song, STALL_BOUND);
        let _ = ended_tx.send((matches!(started, Started::Alone), started_at.elapsed()));
    });
    wait_until("the holder got the Open call", || {
        return calls.load(Ordering::SeqCst) > 0;
    });
    let (alone, elapsed) = ended_rx
        .recv_timeout(A_HANG)
        .expect("the call ends since the holder never answers");
    handle.join().expect("the call's thread ends");
    assert!(alone);
    assert!(
        elapsed >= STALL_BOUND / 2,
        "the call did not wait for the bound: {elapsed:?}"
    );
    assert_eq!(
        answers.load(Ordering::SeqCst),
        0,
        "the holder gave no answer"
    );
}

#[test]
fn a_holder_that_does_not_answer_activate_ends_at_the_bound_and_the_start_goes_on_alone() {
    let bus = start_bus();
    let (_owner, calls, answers) = holder_that_never_answers(&bus.address, APP);
    let (ended_tx, ended_rx) = mpsc::channel();
    let address = bus.address.clone();
    let handle = std::thread::spawn(move || {
        let started_at = Instant::now();
        let started = hand_over_on(&address, APP, &[], STALL_BOUND);
        let _ = ended_tx.send((matches!(started, Started::Alone), started_at.elapsed()));
    });
    wait_until("the holder got the Activate call", || {
        return calls.load(Ordering::SeqCst) > 0;
    });
    let (alone, elapsed) = ended_rx
        .recv_timeout(A_HANG)
        .expect("the activation ends since the holder never answers");
    handle.join().expect("the activation's thread ends");
    assert!(alone);
    assert!(
        elapsed >= STALL_BOUND / 2,
        "the activation did not wait for the bound: {elapsed:?}"
    );
    assert_eq!(
        answers.load(Ordering::SeqCst),
        0,
        "the holder gave no answer"
    );
}

/// A served object of the refusal test:
/// it takes the name and answers every `Open` with an error.
struct RefusingService;

#[zbus::interface(name = "org.freedesktop.Application")]
impl RefusingService {
    #[zbus(name = "Open")]
    fn open(
        &self,
        _uris: Vec<String>,
        _platform_data: HashMap<String, zbus::OwnedVariant>,
    ) -> zbus::fdo::Result<()> {
        return Err(zbus::fdo::Error::Failed(
            "the program refuses the call".to_string(),
        ));
    }

    #[zbus(name = "Activate")]
    fn activate(
        &self,
        _platform_data: HashMap<String, zbus::OwnedVariant>,
    ) -> zbus::fdo::Result<()> {
        return Err(zbus::fdo::Error::Failed(
            "the program refuses the activation".to_string(),
        ));
    }
}

#[test]
fn a_holder_that_refuses_the_call_leaves_this_start_its_own_program() {
    let bus = start_bus();
    let object_path = test_object_path();
    let app = APP.to_string();
    let address = bus.address.clone();
    let owner: Connection = bus_bound::step(A_HANG, async move {
        let connection: Connection = Builder::address(address.as_str())
            .method_timeout(A_HANG)
            .serve_at(object_path.as_str(), RefusingService)
            .build()
            .await?;
        let _reply = connection
            .request_name_with_flags(app.as_str(), RequestNameFlags::DO_NOT_QUEUE)
            .await?;
        return Ok(connection);
    })
    .expect("the refusing owner takes the name");
    let song = vec![PathBuf::from("/music/a.flac")];
    let started = hand_over_on(&bus.address, APP, &song, STALL_BOUND);
    assert!(matches!(started, Started::Alone));
    let refusal_path = test_object_path();
    let uris = uris::uris_of(&song);
    let platform = HashMap::new();
    let error = bus_bound::step(
        STALL_BOUND,
        send_open(&owner, APP, &refusal_path, &uris, &platform),
    )
    .expect_err("the refusal comes back as an error");
    assert!(
        !matches!(&error, zbus::Error::InputOutput(io) if io.kind() == std::io::ErrorKind::TimedOut),
        "the refusal was a timeout instead of an error from the holder: {error}"
    );
}

#[test]
fn a_holder_that_refuses_activate_leaves_this_start_its_own_program() {
    let bus = start_bus();
    let object_path = test_object_path();
    let app = APP.to_string();
    let address = bus.address.clone();
    let _owner: Connection = bus_bound::step(A_HANG, async move {
        let connection: Connection = Builder::address(address.as_str())
            .method_timeout(A_HANG)
            .serve_at(object_path.as_str(), RefusingService)
            .build()
            .await?;
        let _reply = connection
            .request_name_with_flags(app.as_str(), RequestNameFlags::DO_NOT_QUEUE)
            .await?;
        return Ok(connection);
    })
    .expect("the refusing owner takes the name");
    let started = hand_over_on(&bus.address, APP, &[], STALL_BOUND);
    assert!(matches!(started, Started::Alone));
}

#[test]
fn a_holder_that_quits_gives_the_name_up_once() {
    let bus = start_bus();
    let first = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let song = vec![PathBuf::from("/music/a.flac")];
    assert!(matches!(
        hand_over_on(&bus.address, APP, &song, A_HANG),
        Started::HandedOver
    ));
    first.release_name();
    first.release_name();
    // The name is free again, so the next start takes it as the new player.
    let second = holding_of(hand_over_on(&bus.address, APP, &song, A_HANG));
    drop(second);
}

#[test]
fn of_two_simultaneous_starts_exactly_one_becomes_the_player_and_the_other_hands_its_songs_over() {
    let bus = start_bus();
    let address_a = bus.address.clone();
    let address_b = bus.address.clone();
    let song_a = vec![PathBuf::from("/music/a.flac")];
    let song_b = vec![PathBuf::from("/music/b.flac")];
    let handle_a = std::thread::spawn(move || {
        let started = hand_over_on(&address_a, APP, &song_a, A_HANG);
        return (started, song_a);
    });
    let handle_b = std::thread::spawn(move || {
        let started = hand_over_on(&address_b, APP, &song_b, A_HANG);
        return (started, song_b);
    });
    let (started_a, songs_from_a) = handle_a.join().expect("the first start thread ends");
    let (started_b, songs_from_b) = handle_b.join().expect("the second start thread ends");
    let (holding, handed_songs) = match (started_a, started_b) {
        (Started::Holding(holder), Started::HandedOver) => (holder, songs_from_b),
        (Started::HandedOver, Started::Holding(holder)) => (holder, songs_from_a),
        (Started::Alone, _) | (_, Started::Alone) => {
            panic!("a simultaneous start was left alone instead of holding or handing over")
        }
        (Started::Holding(_), Started::Holding(_)) => {
            panic!("both simultaneous starts held the name")
        }
        (Started::HandedOver, Started::HandedOver) => {
            panic!("both simultaneous starts handed their songs over to nobody")
        }
    };
    let (sender, receiver) = mpsc::channel::<Opened>();
    holding.deliver_to(move |opened| {
        sender
            .send(opened)
            .expect("the test reads the delivered opens");
    });
    let delivered = receiver
        .recv_timeout(A_HANG)
        .expect("the loser's songs arrive");
    assert_eq!(delivered.paths, handed_songs);
}

/// A running holder,
/// started as the child of a private-bus test.
#[test]
#[ignore = "runs only as the child of a private-bus test"]
fn holder_in_a_child_process() {
    if std::env::var_os(CHILD_ROLE).is_none() {
        return;
    }
    let started = crate::hand_over_or_serve(CHILD_APP, &[], false, A_HANG);
    let holder = match started {
        Started::Holding(holder) => holder,
        _ => {
            println!("{ANSWER}not-holding");
            return;
        }
    };
    let (sender, receiver) = mpsc::channel::<ChildEvent>();
    let opens = sender.clone();
    holder.deliver_to(move |opened| {
        opens
            .send(ChildEvent::Opened(opened))
            .expect("the child's main loop reads");
    });
    println!("{ANSWER}holding");
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(text) = line else {
                return;
            };
            sender
                .send(ChildEvent::Command(text))
                .expect("the child's main loop reads");
        }
    });
    for event in receiver {
        match event {
            ChildEvent::Opened(opened) => {
                for path in opened.paths {
                    println!("{ANSWER}path {}", path.display());
                }
                println!("{ANSWER}opened");
            }
            ChildEvent::Command(command) => match command.as_str() {
                "release" => {
                    holder.release_name();
                    println!("{ANSWER}released");
                }
                "end" => return,
                other => println!("{ANSWER}unknown {other}"),
            },
        }
    }
}

/// What the holding child hears.
enum ChildEvent {
    /// A delivered open.
    Opened(Opened),
    /// A line from its standard input.
    Command(String),
}

/// A holding child of the public entry that takes its bus from the environment.
struct HoldingChild {
    child: Child,
    commands: ChildStdin,
    answers: Receiver<String>,
}

impl HoldingChild {
    /// Starts the child on the bus at `address`.
    fn start(address: &str) -> HoldingChild {
        let mut child = Command::new(std::env::current_exe().expect("the test binary has a path"))
            .args([
                "--exact",
                "linux::tests::holder_in_a_child_process",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD_ROLE, "yes")
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            .env_remove("XDG_RUNTIME_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the test binary starts again");
        let commands = child.stdin.take().expect("the child's stdin is piped");
        let stdout = child.stdout.take().expect("the child's stdout is piped");
        let (sender, answers) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(text) = line else {
                    return;
                };
                if let Some((_, answer)) = text.split_once(ANSWER)
                    && sender.send(answer.to_string()).is_err()
                {
                    return;
                }
            }
        });
        return HoldingChild {
            child,
            commands,
            answers,
        };
    }

    /// The child's next answer.
    fn answer(&self) -> String {
        return self
            .answers
            .recv_timeout(A_HANG)
            .expect("the holding child answers");
    }

    /// Sends one command line to the child.
    fn command(
        &mut self,
        line: &str,
    ) {
        writeln!(self.commands, "{line}").expect("the child reads its standard input");
    }
}

impl Drop for HoldingChild {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn the_public_entry_holds_the_name_from_the_session_bus_of_the_environment_and_serves_a_later_start()
 {
    let bus = start_bus();
    let mut child = HoldingChild::start(&bus.address);
    assert_eq!(child.answer(), "holding");
    let song = PathBuf::from("/music/handed over ü.flac");
    assert!(matches!(
        hand_over_on(&bus.address, CHILD_APP, std::slice::from_ref(&song), A_HANG),
        Started::HandedOver
    ));
    assert_eq!(child.answer(), format!("path {}", song.display()));
    assert_eq!(child.answer(), "opened");
    child.command("release");
    assert_eq!(child.answer(), "released");
    // After the child gave the name up, a new start holds it.
    let next_holder = holding_of(hand_over_on(&bus.address, CHILD_APP, &[], A_HANG));
    drop(next_holder);
    child.command("end");
    let status = child.child.wait().expect("the child ends");
    assert!(status.success(), "the child ended with {status}");
}

/// A child that checks the token forwarding reads its environment.
#[test]
#[ignore = "runs only as the child of a forwarding test"]
fn forwarding_token_in_a_child_process() {
    if std::env::var_os(CHILD_ROLE).is_none() {
        return;
    }
    let data = platform_data::from_environment(true);
    let wayland = match data.get(platform_data::ACTIVATION_TOKEN) {
        Some(Variant::Str(text)) => text.to_string(),
        other => panic!("no wayland token: {other:?}"),
    };
    let startup = match data.get(platform_data::DESKTOP_STARTUP_ID) {
        Some(Variant::Str(text)) => text.to_string(),
        other => panic!("no startup id: {other:?}"),
    };
    let start_playing = match data.get(platform_data::START_PLAYING) {
        Some(Variant::Bool(flag)) => *flag,
        other => panic!("no start-playing flag: {other:?}"),
    };
    assert_eq!(wayland, "wayland-token");
    assert_eq!(startup, "startup-id-old");
    assert!(start_playing);
    println!("{ANSWER}ready");
}

/// A child that lowers its own thread limit to one and runs a start against the private bus.
#[test]
#[ignore = "runs only as the child of a no-thread test"]
fn start_with_no_further_thread_in_a_child_process() {
    let Ok(address) = std::env::var(NO_THREAD_CHILD_BUS) else {
        return;
    };
    let process_id = std::process::id().to_string();
    let limited = Command::new("prlimit")
        .args(["--pid", process_id.as_str(), "--nproc=1"])
        .status()
        .expect("prlimit runs");
    assert!(limited.success(), "prlimit sets the thread limit");
    let started_at = Instant::now();
    let started = hand_over_on(
        &address,
        APP,
        &[PathBuf::from("/music/a.flac")],
        STALL_BOUND,
    );
    let kind: &str = match started {
        Started::HandedOver => "handed-over",
        Started::Holding(_) => "holding",
        Started::Alone => "alone",
    };
    println!("{ANSWER}{kind} {}", started_at.elapsed().as_millis());
}

/// Runs the no-thread child once and gives back its kind and the milliseconds it took.
fn no_thread_start(address: &str) -> (String, u128) {
    let output = Command::new(std::env::current_exe().expect("the test binary has a path"))
        .args([
            "--exact",
            "linux::tests::start_with_no_further_thread_in_a_child_process",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(NO_THREAD_CHILD_ROLE, "yes")
        .env(NO_THREAD_CHILD_BUS, address)
        .env_remove("XDG_RUNTIME_DIR")
        .output()
        .expect("the test binary runs again");
    assert!(
        output.status.success(),
        "the child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let answer = stdout
        .lines()
        .find_map(|line| {
            return line
                .split_once(ANSWER)
                .map(|(_, rest)| return rest.to_string());
        })
        .unwrap_or_else(|| panic!("the child gave no answer: {stdout}"));
    let mut words = answer.split_whitespace();
    let kind = words
        .next()
        .expect("the answer names what the start became")
        .to_string();
    let milliseconds: u128 = words
        .next()
        .expect("the answer gives its milliseconds")
        .parse()
        .expect("the milliseconds are a number");
    return (kind, milliseconds);
}

#[test]
fn a_later_start_gets_its_answer_within_the_bound_when_the_system_gives_it_no_further_thread() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (kind, milliseconds) = no_thread_start(&bus.address);
    assert_eq!(kind, "alone");
    assert!(
        milliseconds <= STALL_BOUND.as_millis(),
        "the start answered after {milliseconds} ms"
    );
    let (sender, receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        let _ = sender.send(opened);
    });
    let song = vec![PathBuf::from("/music/a.flac")];
    assert!(matches!(
        hand_over_on(&bus.address, APP, &song, STALL_BOUND),
        Started::HandedOver
    ));
    let delivered = receiver
        .recv_timeout(A_HANG)
        .expect("the holder still answers");
    assert_eq!(delivered.paths, song);
}

#[test]
fn a_second_callback_takes_over_from_the_first() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (first_sender, first_receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        let _ = first_sender.send(opened);
    });
    let (second_sender, second_receiver) = mpsc::channel::<Opened>();
    holder.deliver_to(move |opened| {
        let _ = second_sender.send(opened);
    });
    let song = vec![PathBuf::from("/music/a.flac")];
    assert!(matches!(
        hand_over_on(&bus.address, APP, &song, STALL_BOUND),
        Started::HandedOver
    ));
    let delivered = second_receiver
        .recv_timeout(A_HANG)
        .expect("the callback registered last gets the open");
    assert_eq!(delivered.paths, song);
    assert!(
        first_receiver.try_recv().is_err(),
        "the first callback is no longer called"
    );
}

#[test]
fn a_first_start_with_no_further_thread_answers_alone_within_the_bound_and_claims_no_name() {
    let bus = start_bus();
    let (kind, milliseconds) = no_thread_start(&bus.address);
    assert_eq!(kind, "alone");
    assert!(
        milliseconds <= STALL_BOUND.as_millis(),
        "the start answered after {milliseconds} ms"
    );
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], STALL_BOUND));
    drop(holder);
}

#[test]
fn a_later_start_is_answered_while_the_programs_callback_is_stuck() {
    let bus = start_bus();
    let holder = holding_of(hand_over_on(&bus.address, APP, &[], A_HANG));
    let (callback_started_sender, callback_started_receiver) = mpsc::channel::<()>();
    let release = Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
    let callback_release = Arc::clone(&release);
    holder.deliver_to(move |_opened| {
        let _ = callback_started_sender.send(());
        let (lock, wake) = &*callback_release;
        let mut released = lock
            .lock()
            .unwrap_or_else(|poisoned| return poisoned.into_inner());
        while !*released {
            released = wake
                .wait(released)
                .unwrap_or_else(|poisoned| return poisoned.into_inner());
        }
    });
    let song = vec![PathBuf::from("/music/a.flac")];
    let address = bus.address.clone();
    let (result_sender, result_receiver) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        let started_at = Instant::now();
        let started = hand_over_on(&address, APP, &song, STALL_BOUND);
        let _ = result_sender.send((matches!(started, Started::HandedOver), started_at.elapsed()));
    });
    callback_started_receiver
        .recv_timeout(A_HANG)
        .expect("the callback began");
    let (handed_over, elapsed) = result_receiver
        .recv_timeout(A_HANG)
        .expect("the later start answers");
    handle.join().expect("the later start's thread ends");
    let (lock, wake) = &*release;
    *lock
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner()) = true;
    wake.notify_all();
    assert!(handed_over, "the later start was not handed over");
    assert!(
        elapsed < STALL_BOUND,
        "the later start waited for the bound: {elapsed:?}"
    );
}

#[test]
fn the_environment_token_is_forwarded_under_both_specification_keys() {
    let output = Command::new(std::env::current_exe().expect("the test binary has a path"))
        .args([
            "--exact",
            "linux::tests::forwarding_token_in_a_child_process",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_ROLE, "yes")
        .env("XDG_ACTIVATION_TOKEN", "wayland-token")
        .env("DESKTOP_STARTUP_ID", "startup-id-old")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("XDG_RUNTIME_DIR")
        .output()
        .expect("the test binary runs again");
    assert!(
        output.status.success(),
        "the child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("ANSWER ready"),
        "the child did not answer: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}
