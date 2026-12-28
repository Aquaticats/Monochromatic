//! What:
//!  Controls for reaching the commit service when the unit the manager holds is not running:
//! what the client asks the manager,
//! and what it does with the answer.
//! Why:
//!  Provisioning leaves an installed unit alone when its text is current and its socket file is there,
//! and systemd keeps a stopped or failed unit's socket file,
//! so the client is the only place that can repair either state.
//! Leaving it to the client also costs the healthy path nothing:
//! the manager is asked only after a connection found nothing listening
//!  (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
//! findings 2 and 5).
//! Every control here hands the client a stand-in for the manager's two calls,
//! never the account's own manager.
//!  The stand-in is one value of the whole test process (`MANAGER` below),
//!  and `cargo test` runs a crate's tests as threads of one process,
//!  so every control here runs its body in a child of its own
//!  (`testing/process_wide_state_child_test_support.rs`):
//!  two controls of one threaded run wrote each other's unit state and reads of what was asked,
//!  and nine of the fourteen failed that way (issue 6522).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const manager = { state: () => 'failed', start: () => service.listen() };
//! // expect(await reach(config)).toBeDefined();
//! ```
#![cfg(target_os = "linux")]

/// The client,
/// its settings and the manager watch it asks.
use super::*;
/// How the client asks the manager about a unit,
/// and what its answers keep apart.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ManagerAnswer,
    ManagerWatch,
};
use crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
/// The line a service greets with,
/// and the reading of a line a service's client sent.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    PROTOCOL_VERSION,
    RELEASE,
    ServiceMessage,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// Reading the lines a stand-in service's client sends,
/// and writing its greeting.
use std::io::{
    BufRead,
    Write,
};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{
    SocketAddr,
    UnixListener,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Mutex;
use std::time::Duration;

/// What:
///  The stand-in for the account's manager that every control here shares.
/// Why:
///   `ManagerWatch` holds plain functions,
/// not a trait object,
/// so what a control configures has to outlive them in one place of the test process.
/// A control sets it up under the lock before it starts reaching and reads it back after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manager = { socket: undefined as string | undefined, state: 'failed', asked: [] as string[] };
/// ```
struct StandIn {
    /// The address the manager's start makes the service listen on,
    /// an abstract name so no path length can refuse it.
    socket: Option<String>,
    /// What `ActiveState` answers,
    /// until a start replaces it.
    state: Option<String>,
    /// The release the service greets with,
    /// and this release unless a control says otherwise.
    release: Option<String>,
    /// What the client asked for,
    /// in order.
    asked: Vec<String>,
    /// Whether the service of the stand-in accepts connections and greets none of them,
    /// which is what a service stopped inside its own process looks like;
    /// the control clears it when it ends.
    wedged: bool,
    /// Whether the thread of a stand-in service keeps accepting,
    /// which a control clears so no thread waits on a test that ended.
    keep_serving: bool,
    /// Whether the manager cannot be asked at all,
    /// which is what a bus this command cannot reach leaves;
    /// it answers that instead of a state or a word that it holds no such unit.
    unreachable: bool,
}

impl StandIn {
    /// A manager that holds nothing and answers nothing.
    const fn empty() -> Self {
        return Self {
            socket: None,
            state: None,
            release: None,
            asked: Vec::new(),
            wedged: false,
            keep_serving: true,
            unreachable: false,
        };
    }
}

/// How many connections the stand-in service greets before its thread ends:
/// a control reconnects a few times a second,
/// and this is a bound of its own so no thread waits on a test that ended.
const SERVED_CONNECTIONS: u32 = 400;

/// The one stand-in of the process one control runs in,
/// which the starter gives a control of its own.
static MANAGER: Mutex<StandIn> = Mutex::new(StandIn::empty());

/// What:
///  The `ActiveState` the client asks for,
///  recorded and answered from the stand-in.
/// Why:
///  A stand-in with no state answers the way the manager answers for a unit it unloaded when its service stopped,
///  `NoSuchUnit`,
///  which says the unit can be started rather than that the manager cannot be asked;
///  a control says so itself when it needs the other answer.
fn stand_in_state(
    _bus: &Path,
    unit: &str,
) -> ManagerAnswer {
    let mut manager = MANAGER.lock().expect("lock");
    let held: Option<String> = manager.state.clone();
    let answer: ManagerAnswer = match (&manager.unreachable, held.clone()) {
        (true, _) => ManagerAnswer::Unreachable,
        (false, Some(state)) => ManagerAnswer::State(state),
        (false, None) => ManagerAnswer::NotHeld,
    };
    let recorded: String = held.unwrap_or_else(|| {
        return String::from("held-nothing");
    });
    manager.asked.push(format!("state {unit} {recorded}"));
    return answer;
}

/// The reset the client asks for,
/// recorded and taken from the stand-in.
fn stand_in_reset(
    _bus: &Path,
    unit: &str,
) -> bool {
    MANAGER
        .lock()
        .expect("lock")
        .asked
        .push(format!("reset-failed {unit}"));
    return true;
}

/// The start the client asks for,
/// recorded and performed from the stand-in:
/// one service greets the next connection,
/// as the manager's socket activation would have it.
fn stand_in_start(
    _bus: &Path,
    unit: &str,
) -> bool {
    let name: String = {
        let mut manager = MANAGER.lock().expect("lock");
        manager.asked.push(format!("start {unit}"));
        match manager.socket.clone() {
            Some(name) => name,
            None => return false,
        }
    };
    let listener: UnixListener = match listen_at(name.as_str()) {
        Ok(listener) => listener,
        Err(error) => {
            MANAGER
                .lock()
                .expect("lock")
                .asked
                .push(format!("bind failed: {error}"));
            return false;
        }
    };
    // The service greets the connections the client makes next, one after another: a control of a service that will not
    //  retire reconnects until its wait ends.
    let _served = std::thread::spawn(move || {
        let _set = listener.set_nonblocking(true);
        for _attempt in 0..SERVED_CONNECTIONS {
            match listener.accept() {
                Ok((mut stream, _address)) => {
                    let greeting: String = manager_release();
                    let mut line: String = encode_service(&ServiceMessage::Welcome {
                        version: PROTOCOL_VERSION,
                        release: Some(greeting),
                    });
                    line.push('\n');
                    let _sent = stream.write_all(line.as_bytes());
                }
                Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    });
    let mut manager = MANAGER.lock().expect("lock");
    manager.state = Some(String::from("active"));
    return true;
}

/// The release the stand-in service greets with:
/// this one unless a control named another.
fn manager_release() -> String {
    let named: Option<String> = MANAGER.lock().expect("lock").release.clone();
    return named.unwrap_or_else(|| {
        return String::from(RELEASE);
    });
}

/// The stand-in service's listening socket at an abstract name,
/// which no path length can refuse.
fn listen_at(name: &str) -> std::io::Result<UnixListener> {
    return UnixListener::bind_addr(&SocketAddr::from_abstract_name(name.as_bytes())?);
}

/// What the client asked of the stand-in,
/// in order.
fn asked() -> Vec<String> {
    return MANAGER.lock().expect("lock").asked.clone();
}

/// What:
///  The settings of a client that reaches a socket the stand-in's start makes,
/// asking the stand-in whenever nothing answers.
/// Why:
///   The waits are milliseconds,
/// so a control tells the failing case from the repaired one in well under a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reachConfig({ socket, every: 40, startWait: 200, startCeiling: 5000 })
/// ```
fn config(
    socket: &str,
    unit: &str,
    socket_unit: &str,
) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address: Bind::Abstract(String::from(socket)),
        activation: Activation::Managed,
        // A whole second, so the covered case cannot spend it unnoticed: the client must ask after the first answer.
        start_wait: Duration::from_secs(1),
        heartbeat_silence: Duration::from_millis(200),
        start_watch: Some(ManagerWatch {
            bus: PathBuf::from("/nonexistent/bus"),
            unit: String::from(unit),
            socket_unit: String::from(socket_unit),
            every: Duration::from_millis(40),
            state: stand_in_state,
            start: stand_in_start,
            reset: stand_in_reset,
        }),
        keep_fresh: None,
        answer_ceiling: Duration::from_secs(5),
        withdraw_ceiling: Duration::from_secs(5),
        waiting_notice_after: Duration::from_secs(60),
        extra_wait: Duration::from_secs(1),
        start_ceiling: Duration::from_secs(5),
    };
}

/// An abstract address of its own for one control,
/// so two controls of this process never share a socket.
fn address(name: &str) -> String {
    return format!("cli-git-test-reach-{}-{name}", std::process::id());
}

/// What:
///  A unit the manager reports `inactive` while nothing listens on its socket,
/// which is what a person's `systemctl --user stop` leaves:
/// the socket file stays,
///  provisioning counts the installation as in place,
/// and nothing listens.
/// Why:
///  The client asked the manager to start such a unit only after the start wait had passed,
/// and that wait is ten seconds
///  (`START_WAIT`),
/// so the first commit after a stop took ten seconds longer than native Git,
/// against the owner's rule "commits vs native git should not take 5s longer"
/// (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
/// finding 5).
/// An `inactive` unit with the client's connection refused is one nothing is starting,
/// so the first such answer is reason enough to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stateAsksBeforeTheStart).toBeLessThanOrEqual(2);
/// ```
#[test]
fn the_first_inactive_answer_asks_the_manager_to_start_the_unit() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_first_inactive_answer_asks_the_manager_to_start_the_unit",
        || {
            let socket: String = address("client-reach-inactive");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.socket = Some(socket.clone());
                manager.state = Some(String::from("inactive"));
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut announced: bool = false;
            let reached = reach(
                &config(socket.as_str(), unit.as_str(), socket_unit.as_str()),
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            );
            let asked_of_the_manager: Vec<String> = asked();
            let (reader, version, _release) = reached.unwrap_or_else(|failure| {
        panic!("the service the manager was asked to start must be reached: {failure:?} after {asked_of_the_manager:?}")
    });
            assert_eq!(version, PROTOCOL_VERSION);
            drop(reader);
            // The start comes from the first answer, not from the start wait: the answers before it are counted, not timed.
            let before_the_start: usize = asked_of_the_manager
                .iter()
                .take_while(|call| {
                    return !call.starts_with("start ");
                })
                .filter(|call| {
                    return call.starts_with("state ");
                })
                .count();
            assert!(
                before_the_start <= 2,
                "{before_the_start} state answers came before the start request: {asked_of_the_manager:?}"
            );
        },
    );
}

/// What:
///  A unit the manager holds no such unit for is asked to start,
///  so the service the start brings up is reached.
/// Why:
///   A service that stopped is unloaded by the manager,
///   and `GetUnit` then answers `NoSuchUnit` for it rather than `inactive`
///   (measured against this machine's manager with `gdbus call … Manager.GetUnit`,
///   2026-11-14:
///   `Error: GDBus.Error:org.freedesktop.systemd1.NoSuchUnit: Unit … not loaded.`).
///   The client read that answer as "the manager cannot be asked",
///   so the start its own words promise ("the client's own wait starts the unit when it finds it inactive",
///   `service_own_socket_of_a_retire_that_served_nothing.rs`) was never asked for:
///   a service that retired before serving anything stops its own socket,
///   and every merge's hand-off of that worktree then ended with "the commit service did not start"
///   (`2026-11-14T20:51:03-05:00` and three later merges of one worktree).
///   A start is what loads the unit again,
///   so that answer is a reason to ask for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(configWhoseManagerHoldsNothing)).toBeDefined(); expect(asked()).toContain('start ' + unit);
/// ```
#[test]
fn a_unit_the_manager_holds_no_such_unit_for_is_asked_to_start() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_unit_the_manager_holds_no_such_unit_for_is_asked_to_start",
        || {
            let socket: String = address("client-reach-held-nothing");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.socket = Some(socket.clone());
                manager.state = None;
                manager.unreachable = false;
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut announced: bool = false;
            let reached = reach(
                &config(socket.as_str(), unit.as_str(), socket_unit.as_str()),
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            );
            let asked_of_the_manager: Vec<String> = asked();
            let (reader, version, _release) = reached.unwrap_or_else(|failure| {
        panic!("a unit the manager holds no such unit for must be started: {failure:?} after {asked_of_the_manager:?}")
    });
            assert_eq!(version, PROTOCOL_VERSION);
            drop(reader);
            assert!(
                asked_of_the_manager.iter().any(|call| {
                    return call == &format!("start {unit}");
                }),
                "the unit the manager holds no such unit for is asked to start: {asked_of_the_manager:?}"
            );
        },
    );
}

/// What:
///  A manager that cannot be asked at all gives no start and says so,
///  in the wait's notice and in the failure's own facts.
/// Why:
///   "The commit service did not start" was printed where no start was ever asked for,
///   and the notice said the manager "does not hold" the unit,
///   which is the manager's answer about a unit rather than the silence of a manager nothing could reach.
///   A reader needs the two apart:
///   one is a service to start,
///   the other a session whose service manager this command cannot reach,
///   and the failure names the unit and the wait's own answer so a later record can tell them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(failure).toEqual({ didNotStart: { answer: undefined, startAsked: false, unit } }); expect(notices).toContain('could not be asked');
/// ```
#[test]
fn a_manager_that_cannot_be_asked_names_itself_and_asks_for_no_start() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_manager_that_cannot_be_asked_names_itself_and_asks_for_no_start",
        || {
            let socket: String = address("client-reach-cannot-be-asked");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.socket = Some(socket.clone());
                manager.state = None;
                manager.unreachable = true;
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            // Past the notice grace, so this control also reads the line the wait prints.
            settings.start_wait = Duration::from_millis(1_200);
            let mut announced: bool = false;
            let mut notices: Vec<u8> = Vec::new();
            let failure: ClientFailure = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing answers and no manager can start anything");
            let asked_of_the_manager: Vec<String> = asked();
            assert_eq!(
                failure,
                ClientFailure::DidNotStart {
                    unit: Some(unit.clone()),
                    answer: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ManagerLastWords::Silent,
                    asked: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::RequestedStart::Nothing,
                }
            );
            assert!(
                !asked_of_the_manager.iter().any(|call| {
                    return call.starts_with("start ");
                }),
                "no start is asked for where nothing can be asked: {asked_of_the_manager:?}"
            );
            let said: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
            assert!(
                said.contains("could not be asked about"),
                "the notice says the manager could not be asked: {said:?}"
            );
            assert!(
                !said.contains("holds no"),
                "and never that it holds no such unit: {said:?}"
            );
            let rendered: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure);
            assert!(
                rendered.contains(unit.as_str()),
                "the person reads which unit was asked about: {rendered}"
            );
            // The failure says what the manager did, which is to answer nothing, and what this command asked, which is nothing:
            //  the two clauses of the words a wait that ends without a greeting prints.
            assert!(
                rendered.contains("gave no answer"),
                "and that the manager answered nothing: {rendered}"
            );
            assert!(
                rendered.contains("asked it for nothing itself"),
                "and that nothing of this command asked for a start: {rendered}"
            );
            let reason: String =
                match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_work_that_was_not_handed_over::not_handed_over(
                    failure,
                ) {
                    ClientFailure::WorkNotHandedOver(reason) => reason,
                    other => panic!("work that was not handed over says so: {other:?}"),
                };
            assert!(
                reason.contains(unit.as_str()),
                "the record names the unit too: {reason}"
            );
        },
    );
}

/// What:
///  A service of another release that will not retire ends the command,
/// and nothing is asked of the manager but this worktree's own unit.
/// Why:
///   Another release's answer means the unit the manager loaded is not the one the files describe,
/// and the repair is that service's own retirement:
/// it finishes its batch and exits,
/// the manager unloads the unit once nothing runs in it,
///  and the next start reads the file as it is now
/// (`service_server_start_by_the_wrapper.rs`).
/// A manager asked to re-read every unit it holds would stall every other client of it,
/// which is what ended a desktop session on 2026-11-12
///  (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`),
/// so no command may ask for it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reachCurrent(configWithAnotherRelease)).toEqual({ otherRelease: true }); expect(asked).not.toContain('reload');
/// ```
#[test]
fn a_service_of_another_release_that_will_not_stop_asks_the_manager_for_nothing_global() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_of_another_release_that_will_not_stop_asks_the_manager_for_nothing_global",
        || {
            let socket: String = address("client-reach-other-release");
            let listener: UnixListener = listen_at(socket.as_str()).expect("the service listens");
            // The service answers every connection as a later release of this wrapper, which reads no retire of this one.
            let done: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let serving_done: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::clone(&done);
            let serving = std::thread::spawn(move || {
                let _set = listener.set_nonblocking(true);
                let began: std::time::Instant = std::time::Instant::now();
                while !serving_done.load(std::sync::atomic::Ordering::Relaxed)
                    && began.elapsed() < Duration::from_secs(30)
                {
                    match listener.accept() {
                        Ok((mut stream, _address)) => {
                            let mut line: String = encode_service(&ServiceMessage::Welcome {
                                version: PROTOCOL_VERSION,
                                release: Some(String::from("another-release")),
                            });
                            line.push('\n');
                            let _sent = stream.write_all(line.as_bytes());
                        }
                        Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
                    }
                }
            });
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            // The socket answers every time, so no manager is asked; the wait for the retire is the whole of this control.
            settings.start_watch = None;
            settings.start_wait = Duration::from_millis(300);
            MANAGER.lock().expect("lock").asked.clear();
            let mut announced: bool = false;
            let failure: ClientFailure = reach_current(
                &settings,
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
            )
            .expect_err("a service of another release that will not stop ends the command");
            assert_eq!(failure, ClientFailure::OtherRelease);
            assert!(
                asked().is_empty(),
                "nothing of the manager was asked for: {:?}",
                asked()
            );
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the service's thread");
        },
    );
}

/// What:
///  A service of another release that is still there at the bound it was given ends the command,
///  and the manager is asked for nothing.
/// Why:
///   That bound is the commit's,
///  and a service finishing a batch or a push it planned to try again outlasts it.
///  This round cut the manager's restart,
///  so the client ends with the words for another release,
///  and the next command asks that service to retire again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reachCurrent(anotherReleaseThatOutlastsTheBound)).toEqual(Err(OtherRelease)); expect(asked()).toEqual([]);
/// ```
#[test]
fn a_service_of_another_release_that_outlasts_the_bound_ends_the_command() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_of_another_release_that_outlasts_the_bound_ends_the_command",
        || {
            let socket: String = address("client-reach-other-release-ends");
            let listener: UnixListener = listen_at(socket.as_str()).expect("the service listens");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.asked.clear();
                manager.release = Some(String::from("another-release"));
            }
            let done: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let serving_done: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::clone(&done);
            let serving = std::thread::spawn(move || {
                let _set = listener.set_nonblocking(true);
                let began: std::time::Instant = std::time::Instant::now();
                while !serving_done.load(std::sync::atomic::Ordering::Relaxed)
                    && began.elapsed() < Duration::from_secs(30)
                {
                    match listener.accept() {
                        Ok((mut stream, _address)) => {
                            // The release the service answers with, which the control sets to another release in one arm.
                            let mut line: String = encode_service(&ServiceMessage::Welcome {
                                version: PROTOCOL_VERSION,
                                release: Some(manager_release()),
                            });
                            line.push('\n');
                            let _sent = stream.write_all(line.as_bytes());
                        }
                        Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
                    }
                }
            });
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            // What: The bound the commit grants the retiring service, and the ceiling it then waits under.
            // Why:  Both are short so this control reads them in well under a second.
            settings.start_wait = Duration::from_millis(300);
            settings.start_ceiling = Duration::from_millis(3000);
            let mut notices: Vec<u8> = Vec::new();
            let mut announced: bool = false;
            let reached = reach_current(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
            );
            assert!(
                matches!(reached, Err(ClientFailure::OtherRelease)),
                "the service of another release that outlasts the bound ends the command: {reached:?}"
            );
            assert!(
                !asked().iter().any(|call| {
                    return call.starts_with("restart ") || call.as_str() == "reload";
                }),
                "and the client asks the manager for no restart and no reload: {:?}",
                asked()
            );
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the service's thread");
            MANAGER.lock().expect("lock").release = None;
        },
    );
}

/// What:
///  A greeting that is four seconds late lands the commit,
/// and the client asks the manager to restart nothing.
/// Why:
///  This is the first link of the 2026-11-12 chain:
/// a commit waited three seconds for the greeting of a service that was starting,
/// read that silence as a service stopped inside its own process,
/// asked the manager to restart it,
///  and then asked the manager for a reload that held it for 139,770 ms and ended the desktop session
///  (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
/// The service greeted five seconds later
///  when the person ran the commit again.
/// A fraction of a slow machine's start is no evidence of a stopped service,
/// and only the whole start ceiling is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(configWithAServiceThatGreetsAfterFourSeconds)).toBeDefined(); expect(asked).not.toContain('restart ');
/// ```
#[test]
fn a_greeting_four_seconds_late_lands_the_commit_and_nothing_is_restarted() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_greeting_four_seconds_late_lands_the_commit_and_nothing_is_restarted",
        || {
            let socket: String = address("client-reach-late-greeting");
            let listener: UnixListener = listen_at(socket.as_str()).expect("the service listens");
            let began: std::time::Instant = std::time::Instant::now();
            let serving = std::thread::spawn(move || {
                let _set = listener.set_nonblocking(true);
                // Long enough to outlast the late greeting and the wait of the control; the client stops asking when it is reached.
                let deadline: std::time::Instant = began + Duration::from_secs(8);
                while std::time::Instant::now() < deadline {
                    match listener.accept() {
                        Ok((mut stream, _address)) => {
                            // Nothing greets for the first seconds, exactly as a service whose program is still starting answers.
                            if began.elapsed() >= LATE_GREETING {
                                let mut line: String = encode_service(&ServiceMessage::Welcome {
                                    version: PROTOCOL_VERSION,
                                    release: Some(String::from(RELEASE)),
                                });
                                line.push('\n');
                                let _sent = stream.write_all(line.as_bytes());
                            }
                        }
                        Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
                    }
                }
            });
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.state = Some(String::from("active"));
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            settings.start_ceiling = Duration::from_secs(20);
            let mut announced: bool = false;
            let (_reader, version, release) = reach(
                &settings,
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect("a greeting that is late still lands the commit");
            assert_eq!(version, PROTOCOL_VERSION);
            assert_eq!(release.as_deref(), Some(RELEASE));
            let asked_of_the_manager: Vec<String> = asked();
            assert!(
                !asked_of_the_manager.iter().any(|call| {
                    return call.starts_with("restart ");
                }),
                "a late greeting is no evidence of a service stopped inside its own process: {asked_of_the_manager:?}"
            );
            assert!(
                !asked_of_the_manager.iter().any(|call| {
                    return call == "reload";
                }),
                "and nothing asks the manager to read every unit: {asked_of_the_manager:?}"
            );
            serving.join().expect("the service's thread");
        },
    );
}

/// How late the stand-in service's greeting is in `a_greeting_four_seconds_late_lands_the_commit_and_nothing_is_restarted`:
/// longer than the three-second silence the releases before this one read as a stopped service.
const LATE_GREETING: Duration = Duration::from_secs(4);

/// What:
///  A unit the manager reports running that has greeted nothing through the whole start ceiling ends the wait,
///  and the manager is asked for nothing at all.
/// Why:
///  A service greets a connection before it restores anything,
///  so a service that has run a whole start ceiling with nothing to say is one whose program stopped inside its own
///  process.
///  This round cut the manager's restart,
///  so the client ends with the words for a start that did not come,
///  and asks the manager for neither a restart nor a read of every unit it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(configWithAWedge)).toEqual(Err(DidNotStart)); expect(asked()).toEqual([]);
/// ```
#[test]
fn a_unit_that_never_greets_ends_the_wait_at_the_start_ceiling_and_nothing_is_asked() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_unit_that_never_greets_ends_the_wait_at_the_start_ceiling_and_nothing_is_asked",
        || {
            let socket: String = address("client-reach-gone-unit");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.socket = Some(socket.clone());
                manager.state = Some(String::from("active"));
                manager.wedged = false;
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            // Nothing listens at the address, so every connection is refused and the wait is the whole of this control.
            settings.start_wait = Duration::from_millis(100);
            settings.start_ceiling = Duration::from_millis(600);
            let mut announced: bool = false;
            let reached = reach(
                &settings,
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            );
            let asked_of_the_manager: Vec<String> = asked();
            assert!(
                reached.is_err(),
                "a unit that never greets ends the wait: {reached:?}"
            );
            assert!(
                !asked_of_the_manager
                    .iter()
                    .any(|call| return call.starts_with("restart ")),
                "the manager is asked for no restart: {asked_of_the_manager:?}"
            );
            assert!(
                !asked_of_the_manager
                    .iter()
                    .any(|call| return call.as_str() == "reload"),
                "and nothing asks it to read every unit it holds: {asked_of_the_manager:?}"
            );
            MANAGER.lock().expect("lock").state = None;
        },
    );
}
/// What:
///  The stand-in service that accepts every connection and greets none while the stand-in is wedged,
/// which is what a service stopped inside its own process looks like.
/// Why:
///   The client could not tell this from a service that is still starting before the restart,
/// and the commit it held failed with "the commit service did not start" where nothing had stopped the service.
/// A connection is taken and closes at once while `wedged` stands,
/// so the client meets silence and never a greeting,
/// exactly as it does against a frozen program that the manager's socket still holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listener = listen_at(address); serve(listener, () => MANAGER.wedged ? close() : greet());
/// ```
fn serve_silence(listener: UnixListener) -> std::thread::JoinHandle<()> {
    return std::thread::spawn(move || {
        let _set = listener.set_nonblocking(true);
        while MANAGER.lock().expect("lock").keep_serving {
            match listener.accept() {
                Ok((mut stream, _address)) => {
                    if MANAGER.lock().expect("lock").wedged {
                        continue;
                    }
                    let mut line: String = encode_service(&ServiceMessage::Welcome {
                        version: PROTOCOL_VERSION,
                        release: Some(String::from(RELEASE)),
                    });
                    line.push('\n');
                    let _sent = stream.write_all(line.as_bytes());
                }
                Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    });
}

/// What:
///  A unit the manager reports `active` whose service greets nothing ends the wait at the start ceiling,
///  without asking the manager to restart it,
///  and the wait says what it waits for and where.
/// Why:
///  A service greets a connection before it restores anything,
///  so a running unit that greets nothing is one whose program stopped inside its own process.
///  This round cut the manager's restart,
///  so the client ends with the words for a start that did not come;
///  a commit held here is still a commit that says what it waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(config)).toEqual(Err(DidNotStart)); expect(asked).toEqual([]); expect(notices).toContain('nothing has answered at');
/// ```
#[test]
fn a_running_unit_that_greets_nothing_ends_the_wait_without_a_restart() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_running_unit_that_greets_nothing_ends_the_wait_without_a_restart",
        || {
            let socket: String = address("client-reach-wedged");
            let listener: UnixListener =
                listen_at(socket.as_str()).expect("the service's address is bound");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.socket = Some(socket.clone());
                manager.state = Some(String::from("active"));
                manager.wedged = true;
                manager.asked.clear();
            }
            let serving: std::thread::JoinHandle<()> = serve_silence(listener);
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            // Long enough for the wait's own notice, which is said after one second, and short enough to read here.
            settings.start_ceiling = Duration::from_millis(1500);
            let mut announced: bool = false;
            let mut notices: Vec<u8> = Vec::new();
            let reached = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            );
            let asked_of_the_manager: Vec<String> = asked();
            assert!(
                reached.is_err(),
                "a running unit that greets nothing ends the wait: {reached:?}"
            );
            assert!(
                !asked_of_the_manager
                    .iter()
                    .any(|call| return call.starts_with("restart ")),
                "the manager is asked for no restart: {asked_of_the_manager:?}"
            );
            assert!(
                !asked_of_the_manager
                    .iter()
                    .any(|call| return call.as_str() == "reload"),
                "and nothing asks it to read every unit it holds: {asked_of_the_manager:?}"
            );
            // The wait says what it waits for and where, so a commit held here is never a commit held in silence.
            let said: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
            assert!(
                said.contains("nothing has answered at"),
                "the wait names what it waits for and where: {said:?}"
            );
            MANAGER.lock().expect("lock").keep_serving = false;
            serving.join().expect("the stand-in service's thread");
            MANAGER.lock().expect("lock").wedged = false;
            MANAGER.lock().expect("lock").keep_serving = true;
        },
    );
}

/// What:
///  A service that accepts every connection and greets none,
/// for the length of a control.
/// Why:
///  A connection that is taken and never answered is what a service stopped inside its own process looks like,
/// and a control must be able to make it without a manager and without a real service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = takeEveryConnectionAndSayNothing(listener);
/// ```
fn take_connections_and_greet_nothing(
    listener: UnixListener
) -> (
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    std::sync::Arc<std::sync::Mutex<Vec<UnixStream>>>,
    std::thread::JoinHandle<()>,
) {
    let finished: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let serving_finished: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::clone(&finished);
    let held: std::sync::Arc<std::sync::Mutex<Vec<UnixStream>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let serving_held: std::sync::Arc<std::sync::Mutex<Vec<UnixStream>>> =
        std::sync::Arc::clone(&held);
    let serving = std::thread::spawn(move || {
        let _set = listener.set_nonblocking(true);
        while !serving_finished.load(std::sync::atomic::Ordering::Relaxed) {
            match listener.accept() {
                // The connection is held open and nothing is written on it: silence, never a close.
                Ok((stream, _address)) => serving_held.lock().expect("held").push(stream),
                Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    });
    return (finished, held, serving);
}

/// What:
///  Where a manager could not be asked and nothing answered,
/// the failure says what the wait proved and never that the service did not start.
/// Why:
///  `DidNotStart` was printed in this state,
/// where the service had started and then stopped inside its own process,
/// and it sent the person to a log that holds nothing about it
/// (`~/.claude/../sonnet-audits/integration-tip-never-stuck/report.md`,
/// finding 3 of the after-alpha.9 audit).
/// The wait says what it waits for and where within a second,
/// so a commit held here is never a commit held in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(config)).toEqual({ nothingAnswered: { address, waited } }); expect(notices).toContain(address);
/// ```
#[test]
fn an_address_that_answers_nothing_with_no_manager_to_ask_is_named_truly() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_address_that_answers_nothing_with_no_manager_to_ask_is_named_truly",
        || {
            let socket: String = address("client-reach-silent-no-manager");
            let listener: UnixListener = listen_at(socket.as_str()).expect("the address is bound");
            let (finished, held, serving) = take_connections_and_greet_nothing(listener);
            let settings: ClientConfig = ClientConfig {
                started_by_this_command: false,
                address: Bind::Abstract(socket.clone()),
                activation: Activation::Managed,
                // Past the notice grace, so this control also reads the line the wait prints.
                start_wait: Duration::from_millis(1_200),
                heartbeat_silence: Duration::from_millis(200),
                start_watch: None,
                keep_fresh: None,
                answer_ceiling: Duration::from_secs(5),
                withdraw_ceiling: Duration::from_secs(5),
                waiting_notice_after: Duration::from_secs(60),
                extra_wait: Duration::from_secs(1),
                start_ceiling: Duration::from_secs(5),
            };
            let mut announced: bool = false;
            let mut notices: Vec<u8> = Vec::new();
            let began: std::time::Instant = std::time::Instant::now();
            let failure: ClientFailure = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing answered, so nothing is reached");
            assert!(
                began.elapsed() < Duration::from_secs(3),
                "the wait ends at its own bound: {:?}",
                began.elapsed()
            );
            let ClientFailure::NothingAnswered {
                address: named,
                waited,
            } = &failure
            else {
                panic!("the failure says what the wait proved: {failure:?}")
            };
            assert!(
                named.contains(socket.as_str()),
                "the address is named: {named}"
            );
            // The wait that ended is the one the wait counted: it lasts the start wait and no longer than the pause after the last
            //  look, so a reader of the record is told what the wait came to and never the bound it was granted.
            assert!(
                *waited >= settings.start_wait,
                "the wait lasted its bound: {waited:?}"
            );
            assert!(
                *waited < settings.start_wait + Duration::from_millis(200),
                "and no longer than that plus one pause: {waited:?}"
            );
            let rendered: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure);
            assert!(
                rendered.contains(socket.as_str()),
                "the person reads the address: {rendered}"
            );
            assert!(
                rendered.contains("signal")
                    || rendered.contains("stopped")
                    || rendered.contains("frozen"),
                "the words name what a silent address means: {rendered}"
            );
            assert!(
                !rendered.contains("did not start"),
                "the service did start: {rendered}"
            );
            let said: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
            assert!(
                said.contains(socket.as_str()),
                "the wait names the address before it ends: {said:?}"
            );
            assert!(
                said.contains("no service manager"),
                "and says whom it cannot ask: {said:?}"
            );
            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the stand-in service's thread");
            drop(held);
        },
    );
}

/// What:
///  An address nothing listens on is still the service that did not start.
/// Why:
///   The two states have different next steps,
/// and a word that covers both sends the person to the wrong one:
/// nothing listening means no service was started,
/// and a connection nothing answers means one was and stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(unboundAddress)).toEqual({ didNotStart: true });
/// ```
#[test]
fn an_address_nothing_listens_on_is_the_service_that_did_not_start() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_address_nothing_listens_on_is_the_service_that_did_not_start",
        || {
            let socket: String = address("client-reach-nothing-listening");
            let settings: ClientConfig = ClientConfig {
                started_by_this_command: false,
                address: Bind::Abstract(socket),
                activation: Activation::Managed,
                start_wait: Duration::from_millis(200),
                heartbeat_silence: Duration::from_millis(200),
                start_watch: None,
                keep_fresh: None,
                answer_ceiling: Duration::from_secs(5),
                withdraw_ceiling: Duration::from_secs(5),
                waiting_notice_after: Duration::from_secs(60),
                extra_wait: Duration::from_secs(1),
                start_ceiling: Duration::from_secs(5),
            };
            let mut announced: bool = false;
            let failure: ClientFailure = reach(
                &settings,
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing listens, so nothing is reached");
            // No manager can be asked here, so no unit was named to one and none answered.
            assert_eq!(
                failure,
                ClientFailure::DidNotStart {
                    unit: None,
                    answer: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ManagerLastWords::Silent,
                    asked: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::RequestedStart::Nothing,
                }
            );
        },
    );
}

/// The instance name every control's unit carries,
/// in the shape systemd's instance units use.
const INSTANCE: &str = "0123456789abcdef0123456789abcdef";

/// What:
///  A unit the manager reports as `failed`,
/// with its socket file still there and nothing listening,
/// which is what a stopped or failed start leaves behind.
/// Why:
///  Provisioning reads the two unit texts and the socket file and finds everything in place,
/// so nothing clears the failed state and nothing starts the unit:
/// the client heard `failed` twice and gave up with "run the commit again",
/// which cannot work (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
/// finding 2).
/// Reaching the service must repair it instead,
/// by asking the manager to start the unit the failed state belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reach(config)).toBeDefined();
/// expect(asked).toContain('start monochromatic-git-policy-cli@….service');
/// ```
#[test]
fn a_unit_the_manager_calls_failed_is_asked_to_start_again_and_the_service_is_reached() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_unit_the_manager_calls_failed_is_asked_to_start_again_and_the_service_is_reached",
        || {
            let socket: String = address("client-reach-failed");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.socket = Some(socket.clone());
                manager.state = Some(String::from("failed"));
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut announced: bool = false;
            let reached = reach(
                &config(socket.as_str(), unit.as_str(), socket_unit.as_str()),
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            );
            let asked_of_the_manager: Vec<String> = asked();
            let (reader, version, release) = reached.unwrap_or_else(|failure| {
        panic!("the service the manager was asked to start must be reached: {failure:?} after {asked_of_the_manager:?}")
    });
            assert_eq!(version, PROTOCOL_VERSION);
            assert_eq!(release.as_deref(), Some(RELEASE));
            drop(reader);
            // The reset comes first: a unit that failed too often refuses a start as "repeated too quickly".
            let reset: String = format!("reset-failed {unit}");
            let start: String = format!("start {unit}");
            let reset_at: Option<usize> = asked_of_the_manager.iter().position(|call| {
                return *call == reset;
            });
            let start_at: Option<usize> = asked_of_the_manager.iter().position(|call| {
                return *call == start;
            });
            assert!(
                reset_at.is_some(),
                "the failed state is forgotten: {asked_of_the_manager:?}"
            );
            assert!(
                start_at.is_some(),
                "the unit is asked to start: {asked_of_the_manager:?}"
            );
            assert!(
                reset_at < start_at,
                "the reset comes before the start: {asked_of_the_manager:?}"
            );
            // The socket unit is required by the service unit, so its failed state is forgotten in the same repair.
            let socket_reset: String = format!("reset-failed {socket_unit}");
            assert!(
                asked_of_the_manager.iter().any(|call| {
                    return *call == socket_reset;
                }),
                "the socket unit's failed state is forgotten too: {asked_of_the_manager:?}"
            );
        },
    );
}

/// What:
///  A sink of the notice lines that keeps the line and the moment it was written,
/// so a control reads when the person saw it and not only what it said.
/// Why:
///   The audit's finding was the silence of the wait and not only its words:
/// a line the person reads when the command is already over says nothing about the ten seconds before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const times = timesOfLines(); reach(config, times, ...); expect(times.lines()[0][0]).toBeLessThan(1500);
/// ```
struct TimesOfLines {
    /// When the wait began.
    began: std::time::Instant,
    /// Every line,
    /// with the moment it was written.
    lines: std::sync::Arc<std::sync::Mutex<Vec<(Duration, String)>>>,
}

impl TimesOfLines {
    /// A sink that records every line from now on.
    fn start() -> Self {
        return Self {
            began: std::time::Instant::now(),
            lines: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        };
    }

    /// The lines written so far,
    /// each with the moment of its writing.
    fn lines(&self) -> Vec<(Duration, String)> {
        return self.lines.lock().expect("lines").clone();
    }
}

impl std::io::Write for TimesOfLines {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.lines.lock().expect("lines").push((
            self.began.elapsed(),
            String::from_utf8_lossy(bytes).into_owned(),
        ));
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A wait with no service manager to ask says what it waits for while it is still waiting,
/// never only when it ends.
/// Why:
///   The ten seconds of silence the audit measured were one socket read:
/// the attempt waited the whole start wait,
///  so the loop that says the line only reached it at the bound that ended the wait.
/// The wait still says the same thing within the grace,
/// and still ends at the bound it was granted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(times.lines()).toHaveLength(1); expect(times.lines()[0][0]).toBeLessThan(startWait / 2);
/// ```
#[test]
fn the_notice_of_a_wait_with_no_manager_reaches_the_person_before_the_wait_ends() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_notice_of_a_wait_with_no_manager_reaches_the_person_before_the_wait_ends",
        || {
            let socket: String = address("client-reach-notice-while-waiting");
            let listener: UnixListener = listen_at(socket.as_str()).expect("the address is bound");
            let (finished, held, serving) = take_connections_and_greet_nothing(listener);
            let settings: ClientConfig = ClientConfig {
                started_by_this_command: false,
                address: Bind::Abstract(socket.clone()),
                activation: Activation::Managed,
                // Twice the notice grace, so the line and the end of the wait are a second apart at the least.
                start_wait: Duration::from_millis(2_400),
                heartbeat_silence: Duration::from_millis(200),
                start_watch: None,
                keep_fresh: None,
                answer_ceiling: Duration::from_secs(5),
                withdraw_ceiling: Duration::from_secs(5),
                waiting_notice_after: Duration::from_secs(60),
                extra_wait: Duration::from_secs(1),
                start_ceiling: Duration::from_secs(5),
            };
            let mut notices: TimesOfLines = TimesOfLines::start();
            let mut announced: bool = false;
            let began: std::time::Instant = std::time::Instant::now();
            let failure: ClientFailure = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing answered, so nothing is reached");
            let waited: Duration = began.elapsed();
            // A formatting call may hand the sink the text and its line feed in two writes, so the text is read as one and the
            //  moment is the first write's.
            let said: Vec<(Duration, String)> = notices.lines();
            let text: String = said
                .iter()
                .map(|(_when, line)| {
                    return line.as_str();
                })
                .collect();
            let telling: Vec<&(Duration, String)> = said
                .iter()
                .filter(|(_when, line)| {
                    return line.contains("nothing has answered at");
                })
                .collect();
            assert_eq!(telling.len(), 1, "one line, and one only: {text:?}");
            let (when, _line): &(Duration, String) = telling[0];
            assert!(
                text.contains(socket.as_str()),
                "the line names the address: {text}"
            );
            assert!(
                *when < Duration::from_millis(1_500),
                "the line is read while the wait goes on ({when:?} of {waited:?}): {text}"
            );
            assert!(
                waited >= settings.start_wait,
                "and the wait still ends at its own bound: {waited:?}"
            );
            assert!(
                waited < settings.start_wait + Duration::from_millis(200),
                "and no later than that plus one pause: {waited:?}"
            );
            assert!(
                matches!(failure, ClientFailure::NothingAnswered { .. }),
                "the end says what the wait proved: {failure:?}"
            );
            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the stand-in service's thread");
            drop(held);
        },
    );
}

/// What:
///  A unit the manager reports as `activating` is described as a start under way,
///  and never as one nothing asked to start.
/// Why:
///   A socket-activated unit is started by a connection to its socket,
///   which is what this command makes:
///   the connection sits in the socket unit's queue,
///   the manager starts the service,
///   and the service greets nothing until it is ready.
///   The manager's answer is then `activating` at every poll,
///   which is neither `inactive` nor a unit it holds no such unit for,
///   so this command asks for no explicit start:
///   a message that read that as "nothing asked it to start" would say the opposite of the state,
///   and would send a reader after a start that was never requested instead of one that is stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(render(failure)).toContain('under way'); expect(render(failure)).not.toContain('nothing asked it to start');
/// ```
#[test]
fn a_start_the_manager_reports_as_under_way_is_not_described_as_never_asked_for() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_start_the_manager_reports_as_under_way_is_not_described_as_never_asked_for",
        || {
            let socket: String = address("client-reach-activating");
            // The socket unit holds the address and nothing accepts: the connection this control makes is the one that asks the
            //  manager to start the service, and no service greets it while the program starts.
            let _held_by_the_socket_unit: UnixListener =
                listen_at(socket.as_str()).expect("the socket unit holds the address");
            {
                let mut manager = MANAGER.lock().expect("lock");
                manager.state = Some(String::from("activating"));
                manager.unreachable = false;
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            settings.start_wait = Duration::from_millis(200);
            settings.start_ceiling = Duration::from_millis(400);
            let mut announced: bool = false;
            let failure: ClientFailure = reach(
                &settings,
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing greets while the manager says a start is under way");
            let asked_of_the_manager: Vec<String> = asked();
            let rendered: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure);
            assert!(
                rendered.contains(unit.as_str()),
                "the person reads which unit was asked about: {rendered}"
            );
            assert!(
                rendered.contains("activating"),
                "the manager's own word is carried: {rendered}"
            );
            assert!(
                rendered.contains("under way"),
                "the person is told a start is under way: {rendered}"
            );
            assert!(
                !rendered.contains("nothing asked"),
                "and never that nothing asked it to start: {rendered}"
            );
            assert!(
                !asked_of_the_manager.iter().any(|call| {
                    return call.starts_with("start ");
                }),
                "a unit the manager reports as activating is left alone: {asked_of_the_manager:?}"
            );
        },
    );
}

/// What:
///  A unit the manager answers it holds no such unit for,
///  after a start of it was asked,
///  is described by that answer,
///  never as a manager that gave no answer.
/// Why:
///   The start asked for a unit the manager unloaded is the one repair that state has,
///   and a start can be refused or bring nothing up.
///   When the manager goes on answering that it holds no such unit,
///   a message that says it gave no answer afterwards names a silence that did not happen,
///   and sends the reader to look for a broken exchange with a manager that answered every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(render(failure)).toContain('holds no such unit'); expect(render(failure)).not.toContain('no answer');
/// ```
#[test]
fn a_unit_the_manager_holds_no_such_unit_for_is_not_described_as_a_manager_that_gave_no_answer() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_unit_the_manager_holds_no_such_unit_for_is_not_described_as_a_manager_that_gave_no_answer",
        || {
            let socket: String = address("client-reach-held-nothing-after-a-start");
            {
                let mut manager = MANAGER.lock().expect("lock");
                // The manager holds no such unit at every poll, and the start it is asked for brings nothing up: no socket is
                //  named, so the start takes nothing and nothing listens.
                manager.socket = None;
                manager.state = None;
                manager.unreachable = false;
                manager.asked.clear();
            }
            let unit: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance(INSTANCE);
            let socket_unit: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(INSTANCE);
            let mut settings: ClientConfig =
                config(socket.as_str(), unit.as_str(), socket_unit.as_str());
            settings.start_wait = Duration::from_millis(200);
            settings.start_ceiling = Duration::from_millis(500);
            let mut announced: bool = false;
            let failure: ClientFailure = reach(
                &settings,
                &mut std::io::sink(),
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing answers, and the manager holds no such unit");
            let asked_of_the_manager: Vec<String> = asked();
            assert!(
                asked_of_the_manager.iter().any(|call| {
                    return call == &format!("start {unit}");
                }),
                "the unit is asked to start, which is the repair of that state: {asked_of_the_manager:?}"
            );
            let rendered: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure);
            assert!(
                rendered.contains(unit.as_str()),
                "the person reads which unit was asked about: {rendered}"
            );
            assert!(
                rendered.contains("holds no such unit"),
                "the manager's own answer is carried: {rendered}"
            );
            assert!(
                !rendered.contains("no answer"),
                "and never that it gave no answer: {rendered}"
            );
        },
    );
}

/// What:
/// How long a stand-in service of another release waits for a line of the client it greeted,
/// before it closes that connection and takes the next one.
/// Why:
/// A client that keeps a service writes nothing on the connection,
/// so the read that proves no ask came has an end of its own;
/// and a service that kept the connection open for the length of a control
/// would answer the next connection only when the client closed the first one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_LINE_WAIT = 500; // ms
/// ```
const NO_LINE_WAIT: Duration = Duration::from_millis(500);

/// What:
/// The release text this build's own release is followed by:
/// the same major number,
/// raised by one.
/// Why:
/// A typed text such as `0.6.1-alpha.99` stops being the newer one the day this build passes it,
/// so a control that turns red for a version bump would be a control nobody trusts;
/// the numbers decide the order,
/// so one higher major number is newer than any text this build can be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aNewerRelease = () => `${Number(RELEASE.split('.')[0]) + 1}.0.0`;
/// ```
fn a_newer_release() -> String {
    let major_text: &str = RELEASE
        .split('.')
        .next()
        .expect("a release text begins with its major number");
    let major: u64 = major_text.parse().expect("the major number is a number");
    return format!("{}.0.0", major + 1);
}

/// What:
/// The smallest release text this program's order can read,
/// which is older than every release this build can be.
/// Why:
/// The older direction needs a text the numbers prove lesser,
/// whatever this build's own numbers are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anOlderRelease = () => '0.0.0';
/// ```
fn an_older_release() -> String {
    assert_ne!(
        RELEASE, "0.0.0",
        "this control needs a build above the smallest release text there is"
    );
    return String::from("0.0.0");
}

/// What:
/// The settings of a client that asks no service manager about the service at `socket`,
/// because a control's stand-in service is already listening there.
/// Why:
/// These controls are about the release a service announces and not about the manager,
/// so nothing is asked of a manager,
/// and a state of the manager can never answer for the client's decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reachConfig({ address: socket, startWatch: undefined, startWait })
/// ```
fn settings_beside_a_service_of_another_release(
    socket: &str,
    start_wait: Duration,
) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address: Bind::Abstract(String::from(socket)),
        activation: Activation::Managed,
        start_wait,
        heartbeat_silence: Duration::from_millis(200),
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: Duration::from_secs(5),
        withdraw_ceiling: Duration::from_secs(5),
        waiting_notice_after: Duration::from_secs(60),
        extra_wait: Duration::from_secs(1),
        start_ceiling: Duration::from_secs(5),
    };
}

/// What:
/// A stand-in commit service of another release for one control:
/// it greets every connection with the release a control's own rule names,
/// and it keeps every line the client sent on that connection.
/// Why:
/// The ask this round is about is one line on the connection,
/// so a control reads it where the service reads it,
/// never through a count of the client's own making;
/// and the rule is asked what to greet with after each connection,
/// which is how a control lets the service that leaves give the next connection to this release's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aServiceOfAnotherRelease(listener, (heard) => heard.includes('retire') ? RELEASE : '0.0.0');
/// // service.heard holds every line the clients sent, in order
/// ```
fn a_service_of_another_release(
    listener: UnixListener,
    greeting: impl Fn(&[String]) -> String + Send + 'static,
) -> (
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    std::thread::JoinHandle<()>,
) {
    // What:
    // The flag a control sets to end the serving thread,
    // shared with it.
    // Why:
    // A thread that outlived its control would answer connections for a test that is over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = { value: false };
    // ```
    let finished: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let serving_finished: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::clone(&finished);
    // What:
    // Every line the client sent,
    // in the order the service read them.
    // Why:
    // This is the measurement a control asserts on:
    // an empty list is an ask that never happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = { lines: [] };
    // ```
    let heard: std::sync::Arc<std::sync::Mutex<Vec<String>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let serving_heard: std::sync::Arc<std::sync::Mutex<Vec<String>>> =
        std::sync::Arc::clone(&heard);
    let serving = std::thread::spawn(move || {
        let _set = listener.set_nonblocking(true);
        let began: std::time::Instant = std::time::Instant::now();
        // Thirty seconds is the bound of the thread and not of the control's claim:
        // a control that ended leaves it by the
        // flag,
        // and one whose client hung ends here.
        while !serving_finished.load(std::sync::atomic::Ordering::Relaxed)
            && began.elapsed() < Duration::from_secs(30)
        {
            match listener.accept() {
                Ok((stream, _address)) => {
                    serve_one_connection(stream, &greeting, serving_heard.as_ref());
                }
                Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    });
    // What:
    // The three things a control reads and ends:
    // the flag,
    // the lines,
    // and the thread.
    // Why:
    // A tuple of three names the thread's own end without a type nobody else reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { finished, heard, serving };
    // ```
    return (finished, heard, serving);
}

/// What:
/// Greets one connection with the release the control's rule names,
/// then keeps every line the client sends on it until the client closes or the read's own bound ends.
/// Why:
/// A greeting is what a service says first,
/// so it is written before anything is read,
/// and the read that follows is the one place a retire can be seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveOneConnection(stream, greeting, heard) {
///   stream.write(encodeWelcome(greeting(heard.lines)) + '\n');
///   stream.setTimeout(NO_LINE_WAIT);
///   for (const line of readLines(stream)) heard.lines.push(line);
/// }
/// ```
fn serve_one_connection(
    mut stream: UnixStream,
    greeting: &impl Fn(&[String]) -> String,
    heard: &std::sync::Mutex<Vec<String>>,
) {
    let release: String = {
        let so_far: std::sync::MutexGuard<'_, Vec<String>> = heard.lock().expect("heard");
        greeting(so_far.as_slice())
    };
    let mut line: String = encode_service(&ServiceMessage::Welcome {
        version: PROTOCOL_VERSION,
        release: Some(release),
    });
    line.push('\n');
    let _sent = stream.write_all(line.as_bytes());
    let _timeout = stream.set_read_timeout(Some(NO_LINE_WAIT));
    let mut reader: std::io::BufReader<UnixStream> = std::io::BufReader::new(stream);
    loop {
        let mut said: String = String::new();
        match reader.read_line(&mut said) {
            // The client closed the connection:
            // nothing else will come.
            Ok(0) => return,
            Ok(_read) => {
                let said_line: String = said.trim_end_matches('\n').to_string();
                heard.lock().expect("heard").push(said_line);
            }
            // The read's bound ended,
            // or the connection was reset:
            // either way this connection says nothing more.
            Err(_ended_or_silent) => return,
        }
    }
}

/// What:
/// How many of the lines a stand-in service read are the client's ask to leave.
/// Why:
/// The ask is a line of this crate's own protocol,
/// so a control reads it through the decoder the service itself reads,
/// and no control spells the wire text a producer writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asksToLeave = (heard) => heard.filter((line) => decodeClient(line)?.type === 'retire').length;
/// ```
fn asks_to_leave(heard: &[String]) -> usize {
    return heard
        .iter()
        .filter(|line| {
            return decode_client(line).as_ref() == Ok(&ClientMessage::Retire);
        })
        .count();
}

/// What:
/// A client keeps a commit service of a release at least as new as its own,
/// and asks it to leave not once.
/// Why:
/// A service of a newer release is the better program,
/// and it is running:
/// asking it to leave exits it,
/// the account's manager starts the newer program again,
/// and the older client asks again,
/// which is a changeover spending a commit on a program that was there and better.
/// A service is asked to leave only when it is known to be the older program,
/// so the ask is read where the service reads it:
/// the connection holds no retire line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aServiceOfAnotherRelease(listener, () => aNewerRelease());
/// const reader = await reachCurrent(config); expect(reader).toBeDefined();
/// expect(service.heard).toEqual([]); expect(trace.retiresSent).toBe(0);
/// ```
#[test]
fn a_client_keeps_a_service_of_a_newer_release_and_asks_it_to_leave_not_once() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_client_keeps_a_service_of_a_newer_release_and_asks_it_to_leave_not_once",
        || {
            let socket: String = address("client-reach-newer-release-kept");
            let listener: UnixListener =
                listen_at(socket.as_str()).expect("the newer service listens");
            let newer: String = a_newer_release();
            let greeted: String = newer.clone();
            let (finished, heard, serving) =
                a_service_of_another_release(listener, move |_heard| {
                    return greeted.clone();
                });
            let settings: ClientConfig = settings_beside_a_service_of_another_release(
                socket.as_str(),
                Duration::from_secs(1),
            );
            let mut notices: Vec<u8> = Vec::new();
            let mut announced: bool = false;
            let mut trace: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default();
            let reader = reach_current(&settings, &mut notices, &mut announced, &mut trace, false)
                .expect("a service of a newer release is kept, so this command is served");
            drop(reader);
            let said: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
            assert_eq!(
                trace.answered_by.as_deref(),
                Some(newer.as_str()),
                "the newer service served this command: {trace:?}"
            );
            assert_eq!(
                trace.retires_sent, 0,
                "and this command asked nothing to leave: {trace:?}"
            );
            assert_eq!(
                trace.releases_seen,
                vec![newer.clone()],
                "one greeting was read, and it named the newer release: {trace:?}"
            );
            let sent: Vec<String> = heard.lock().expect("heard").clone();
            assert_eq!(
                asks_to_leave(sent.as_slice()),
                0,
                "the newer service read no ask to leave: {sent:?}"
            );
            assert!(
                !said.contains("Updating the commit service"),
                "and the person was told nothing of an update: {said:?}"
            );
            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the stand-in service's thread");
        },
    );
}

/// What:
/// A client replaces a commit service of an older release,
/// and its own service serves the command afterwards.
/// Why:
/// A service older than this build is the one case where asking it to leave is right,
/// because it is the program whose faults this release was installed to remove;
/// and the direction is what a control reads:
/// a rule that keeps any service it cannot place keeps this one too,
/// and a machine that installs a release then goes on being served by the old program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aServiceOfAnotherRelease(listener, (heard) => heard.includes('retire') ? RELEASE : anOlderRelease());
/// expect(await reachCurrent(config)).toBeDefined(); expect(service.heard).toEqual(['retire']);
/// expect(trace.answeredBy).toBe(RELEASE);
/// ```
#[test]
fn a_client_replaces_a_service_of_an_older_release() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_client_replaces_a_service_of_an_older_release",
        || {
            let socket: String = address("client-reach-older-release-replaced");
            let listener: UnixListener =
                listen_at(socket.as_str()).expect("the older service listens");
            let older: String = an_older_release();
            let older_greeting: String = older.clone();
            let (finished, heard, serving) =
                a_service_of_another_release(listener, move |so_far| {
                    // What:
                    // A service that read the ask has left,
                    // and the program this release installs answers next.
                    // Why:
                    // That is the state the control is about:
                    // the ask went out,
                    // the old program went,
                    // and the command is
                    // served by this release.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return asksToLeave(so_far) > 0 ? RELEASE : olderGreeting;
                    // ```
                    if asks_to_leave(so_far) > 0 {
                        return String::from(RELEASE);
                    }
                    return older_greeting.clone();
                });
            let settings: ClientConfig = settings_beside_a_service_of_another_release(
                socket.as_str(),
                Duration::from_secs(2),
            );
            let mut notices: Vec<u8> = Vec::new();
            let mut announced: bool = false;
            let mut trace: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default();
            let reader = reach_current(&settings, &mut notices, &mut announced, &mut trace, false)
                .expect("the older service is asked to leave and this release's program serves the command");
            drop(reader);
            let sent: Vec<String> = heard.lock().expect("heard").clone();
            assert_eq!(
                asks_to_leave(sent.as_slice()),
                1,
                "the older service read the ask, and one ask reached it: {sent:?}"
            );
            assert_eq!(
                trace.retires_sent, 1,
                "this command asked one service to leave: {trace:?}"
            );
            assert_eq!(
                trace.answered_by.as_deref(),
                Some(RELEASE),
                "and this release's own service served it: {trace:?}"
            );
            assert_eq!(
                trace.releases_seen,
                vec![older.clone(), String::from(RELEASE)],
                "the older greeting came first and this release's answer second: {trace:?}"
            );
            let said: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
            assert_eq!(
                said.matches("Updating the commit service").count(),
                1,
                "the person is told of the update once: {said:?}"
            );
            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the stand-in service's thread");
        },
    );
}

/// What:
/// A service whose release text this build cannot order is asked to leave,
/// and the person is told why it is not kept.
/// Why:
/// A text that cannot be ordered is not proven newer,
/// so the old answer stands and the service is asked to leave;
/// keeping a service whose version cannot be read is how a broken service outlives its fix.
/// The sentence names the text the service announced and this build's own,
/// so a reader of a slow or failed commit knows which two texts could not be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aServiceOfAnotherRelease(listener, () => 'another-release');
/// expect(await reachCurrent(config)).toEqual({ otherRelease: true }); expect(service.heard).toContain('retire');
/// ```
#[test]
fn a_service_of_another_release_is_asked_to_retire() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_of_another_release_is_asked_to_retire",
        || {
            let socket: String = address("client-reach-other-release-asked");
            let listener: UnixListener =
                listen_at(socket.as_str()).expect("the service of another release listens");
            let unreadable: String = String::from("another-release");
            let greeted: String = unreadable.clone();
            let (finished, heard, serving) =
                a_service_of_another_release(listener, move |_heard| {
                    return greeted.clone();
                });
            let settings: ClientConfig = settings_beside_a_service_of_another_release(
                socket.as_str(),
                Duration::from_millis(300),
            );
            let mut notices: Vec<u8> = Vec::new();
            let mut announced: bool = false;
            let mut trace: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default();
            let failure: ClientFailure =
                reach_current(&settings, &mut notices, &mut announced, &mut trace, false)
                    .expect_err("a service that will not leave ends the command");
            assert_eq!(failure, ClientFailure::OtherRelease);
            let sent: Vec<String> = heard.lock().expect("heard").clone();
            assert!(
                asks_to_leave(sent.as_slice()) == sent.len() && !sent.is_empty(),
                "every line this service read was the ask to leave: {sent:?}"
            );
            assert!(
                trace.retires_sent >= 1,
                "the command asked a service it does not keep to leave: {trace:?}"
            );
            let said: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
            assert_eq!(
                said.matches("is not proven newer").count(),
                1,
                "the person is told once that the service is not proven newer: {said:?}"
            );
            assert!(
                said.contains(unreadable.as_str()) && said.contains(RELEASE),
                "and reads both texts, the one announced and this build's own: {said:?}"
            );
            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the stand-in service's thread");
        },
    );
}

/// A config of a command that started its own service and waits without a manager watch.
fn config_of_a_command_that_started_its_service(
    socket: &str,
    start_wait: Duration,
    started_by_this_command: bool,
) -> ClientConfig {
    return ClientConfig {
        address: Bind::Abstract(String::from(socket)),
        activation: Activation::Managed,
        start_wait,
        heartbeat_silence: Duration::from_millis(200),
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: Duration::from_secs(5),
        withdraw_ceiling: Duration::from_secs(5),
        waiting_notice_after: Duration::from_secs(60),
        extra_wait: Duration::from_secs(1),
        start_ceiling: Duration::from_secs(5),
        started_by_this_command,
    };
}

/// What:
///  A service this command started whose socket is gone ends the wait at once,
///  ending as it ends at its bound.
/// Why:
///  The address nothing listens on is the end of the service it started,
///  and waiting the bound for it would make every command wait on a service that already ended.
#[test]
fn a_service_this_command_started_that_ended_ends_the_wait_at_once() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_this_command_started_that_ended_ends_the_wait_at_once",
        || {
            let socket: String = address("client-reach-ended-own-service");
            let settings: ClientConfig = config_of_a_command_that_started_its_service(
                socket.as_str(),
                Duration::from_secs(10),
                true,
            );
            let mut announced: bool = false;
            let mut notices: Vec<u8> = Vec::new();
            let began: std::time::Instant = std::time::Instant::now();
            let failure: ClientFailure = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing listens, so nothing is reached");
            assert!(
                began.elapsed() < Duration::from_secs(1),
                "the wait ends at the end of the service, not at its bound: {:?}",
                began.elapsed()
            );
            assert!(
                matches!(failure, ClientFailure::DidNotStart { .. }),
                "the ending is the one the bound gives with nothing listening: {failure:?}"
            );
        },
    );
}

/// What:
///  A service this command started that is slow but alive past a second still greets and is used.
/// Why:
///  The end of the wait is the service's own end and never a shorter clock.
#[test]
fn a_service_this_command_started_that_greets_late_is_used() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_this_command_started_that_greets_late_is_used",
        || {
            let socket: String = address("client-reach-late-own-service");
            let listener: UnixListener = listen_at(socket.as_str()).expect("the address is bound");
            let finished: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let serving_flag: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::clone(&finished);
            let serving: std::thread::JoinHandle<()> = std::thread::spawn(move || {
                let _set = listener.set_nonblocking(true);
                let mut greeted: bool = false;
                while !serving_flag.load(std::sync::atomic::Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((mut stream, _address)) => {
                            if !greeted {
                                std::thread::sleep(Duration::from_millis(1200));
                                greeted = true;
                            }
                            let mut line: String = encode_service(&ServiceMessage::Welcome {
                                version: PROTOCOL_VERSION,
                                release: Some(String::from(RELEASE)),
                            });
                            line.push('\n');
                            let _sent = stream.write_all(line.as_bytes());
                        }
                        Err(_nothing_yet) => {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                    }
                }
            });
            let settings: ClientConfig = config_of_a_command_that_started_its_service(
                socket.as_str(),
                Duration::from_secs(10),
                true,
            );
            let mut announced: bool = false;
            let mut notices: Vec<u8> = Vec::new();
            let reached = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            );
            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            serving.join().expect("the stand-in service's thread");
            assert!(
                reached.is_ok(),
                "a slow service that greets is used: {reached:?}"
            );
        },
    );
}

/// What:
///  A service another command started keeps its bound when nothing listens.
/// Why:
///  This command cannot know whether the other command's service ended or is still coming up,
///  so its wait keeps the bound it always had.
#[test]
fn a_service_another_command_started_keeps_its_bound() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_service_another_command_started_keeps_its_bound",
        || {
            let socket: String = address("client-reach-ended-other-service");
            let settings: ClientConfig = config_of_a_command_that_started_its_service(
                socket.as_str(),
                Duration::from_millis(400),
                false,
            );
            let mut announced: bool = false;
            let mut notices: Vec<u8> = Vec::new();
            let began: std::time::Instant = std::time::Instant::now();
            let failure: ClientFailure = reach(
                &settings,
                &mut notices,
                &mut announced,
                &mut crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace::default(),
                false,
                false,
            )
            .expect_err("nothing listens, so nothing is reached");
            assert!(
                began.elapsed() >= settings.start_wait,
                "the wait of a service another command started keeps its bound: {:?}",
                began.elapsed()
            );
            assert!(
                matches!(failure, ClientFailure::DidNotStart { .. }),
                "and ends as it always did: {failure:?}"
            );
        },
    );
}
