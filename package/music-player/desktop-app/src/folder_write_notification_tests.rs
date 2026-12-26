//! Tests for the notifier thread in `folder_write_notification.rs`.
//! They run against a private bus with a recording notification service;
//! the user's session bus is never used.

use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};
use crate::time_limits_for_tests::A_HANG;
use crate::unplayable_notification_bus_support::{
    Behavior,
    PrivateBus,
};
use monochromatic_desktop_notification::linux::freedesktop::{
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_PATH,
};

fn identity() -> Identity {
    return Identity {
        bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        icon_file: None,
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
}

fn notice(situation: FolderWriteFailureSituation) -> FolderWriteFailureNotice {
    return FolderWriteFailureNotice {
        text: situation.text("Permission denied"),
        situation,
    };
}

fn folder(name: &str) -> PathBuf {
    return PathBuf::from("/invented/library").join(name);
}

fn config_for(
    bus: &PrivateBus,
    timeout: Duration,
) -> FolderWriteNotificationConfig {
    let address = bus.address.clone();
    return FolderWriteNotificationConfig {
        identity: identity(),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                timeout,
            );
        }),
        open_help: Arc::new(|_url: &str| {}),
    };
}

fn config_with_opener(
    bus: &PrivateBus,
    timeout: Duration,
    open_help: Arc<dyn Fn(&str) + Send + Sync + 'static>,
) -> FolderWriteNotificationConfig {
    let address = bus.address.clone();
    return FolderWriteNotificationConfig {
        identity: identity(),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                timeout,
            );
        }),
        open_help,
    };
}

fn wait_for_calls(
    calls: &crate::unplayable_notification_bus_support::Calls,
    count: usize,
) {
    let deadline = Instant::now() + A_HANG;
    while calls.lock().expect("the calls lock is not poisoned").len() < count
        && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        calls.lock().expect("the calls lock is not poisoned").len(),
        count,
        "the expected number of notifications arrived"
    );
}

/// Runs `action` on a thread of its own and fails at `A_HANG` when it has not ended:
/// only a call that waits for the silent stand-in reaches the limit.
fn returns_within_a_hang(
    what: &str,
    action: impl FnOnce() + Send + 'static,
) {
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        action();
        let _ = done_tx.send(());
    });
    assert!(done_rx.recv_timeout(A_HANG).is_ok(), "{what}");
    thread.join().expect("the action's thread ends");
}

#[test]
fn the_same_folder_and_situation_posts_once_and_a_changed_situation_posts_again() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    let place = folder("once");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let shared = notice(FolderWriteFailureSituation::SharedFolder);
    notifier.notify(&place, &full);
    notifier.notify(&place, &full);
    wait_for_calls(&calls, 1);
    notifier.notify(&place, &shared);
    wait_for_calls(&calls, 2);
    notifier.notify(&place, &shared);
    notifier.shutdown();
    let seen = calls
        .lock()
        .expect("the calls lock is not poisoned")
        .clone();
    assert_eq!(seen.len(), 2, "one for each situation: {seen:?}");
    assert_eq!(seen[0].summary, "This drive is full.");
    assert_eq!(seen[1].summary, "This shared folder is read-only for you.");
}

#[test]
fn a_different_folder_with_the_same_situation_posts_its_own_notification() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    let full = notice(FolderWriteFailureSituation::FullDrive);
    notifier.notify(&folder("first"), &full);
    notifier.notify(&folder("second"), &full);
    wait_for_calls(&calls, 2);
    notifier.shutdown();
}

#[test]
fn a_delivered_notification_stays_quiet_after_restart_and_a_changed_situation_posts() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let place = folder("restart");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let shared = notice(FolderWriteFailureSituation::SharedFolder);
    let before = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    before.notify(&place, &full);
    wait_for_calls(&calls, 1);
    before.shutdown();
    let restarted = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    restarted.notify(&place, &full);
    restarted.notify(&place, &shared);
    wait_for_calls(&calls, 2);
    restarted.shutdown();
    let seen = calls
        .lock()
        .expect("the calls lock is not poisoned")
        .clone();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[1].summary, "This shared folder is read-only for you.");
}

#[test]
fn the_history_file_holds_no_readable_folder_name() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let place = PathBuf::from("/invented/library/Secret Album Folder");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.notify(&place, &full);
    wait_for_calls(&calls, 1);
    notifier.shutdown();
    let directory = crate::identity::config_dir().expect("the disposable profile exists");
    assert!(directory.starts_with(crate::test_scratch::scratch_root()));
    let saved = std::fs::read_to_string(directory.join("folder-write-notices.json"))
        .expect("the history file is written");
    assert!(
        !saved.contains("Secret") && !saved.contains("Album") && !saved.contains("/invented"),
        "the remembered history holds no readable path: {saved}"
    );
}

#[test]
fn a_failed_post_logs_one_line_without_the_folder_name_and_shows_nothing() {
    let place = PathBuf::from("/invented/library/Secret Album Folder");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let mut worker = worker::Worker {
        line: monochromatic_desktop_notification::Poster::on_bus(
            identity(),
            Box::new(|| {
                return Err(zbus::Error::Failure("no bus in this test".to_string()));
            }),
        ),
        open_help: Arc::new(|_url: &str| {}),
        ledger: Some(crate::folder_write_notification_logic::Ledger::new()),
    };
    let records = crate::logging::log_capture::capture_records(None, || {
        worker.handle(&place, &full);
        worker.handle(&folder("Second Secret Album"), &full);
    });
    let warnings = records
        .lines()
        .filter(|line| return line.contains("folder write notification could not be posted"))
        .count();
    assert_eq!(warnings, 1, "one warning line is logged: {records:?}");
    assert!(
        !records.contains("Secret") && !records.contains("Album") && !records.contains("/invented"),
        "the logged line holds no folder name or path: {records:?}"
    );
}

#[test]
fn a_failed_post_is_not_remembered_after_restart() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications_with_capabilities(
        Behavior {
            delay: Duration::ZERO,
            refuse_first: 1,
        },
        &["actions"],
    );
    let place = folder("refused-restart");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let before = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    before.notify(&place, &full);
    before.shutdown();
    assert!(
        calls
            .lock()
            .expect("the calls lock is not poisoned")
            .is_empty(),
        "the refused first post is not recorded as a notification"
    );
    let after = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    after.notify(&place, &full);
    wait_for_calls(&calls, 1);
    after.shutdown();
}

#[test]
fn a_failed_post_is_not_retried_for_the_same_folder_and_situation_in_the_same_process() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications_with_capabilities(
        Behavior {
            delay: Duration::ZERO,
            refuse_first: 1,
        },
        &["actions"],
    );
    let place = folder("refused-same-process");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.notify(&place, &full);
    notifier.notify(&place, &full);
    notifier.shutdown();
    assert!(
        calls
            .lock()
            .expect("the calls lock is not poisoned")
            .is_empty(),
        "the refused attempt is not retried for the same folder and situation"
    );
}

/// A write that worked before any report in a later run clears the saved entry,
/// so a later failure of the same folder is told again.
#[test]
fn a_write_that_worked_before_any_report_releases_the_saved_history_entry() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let place = folder("worked-before-report");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let before = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    before.notify(&place, &full);
    wait_for_calls(&calls, 1);
    before.shutdown();
    let worked = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    worked.write_worked(&place);
    worked.shutdown();
    let later = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    later.notify(&place, &full);
    wait_for_calls(&calls, 2);
    later.shutdown();
    assert_eq!(
        calls.lock().expect("the calls lock is not poisoned").len(),
        2,
        "the folder that fails again is told again"
    );
}

#[test]
fn posting_returns_before_a_wedged_service_answers_and_shutdown_is_bounded() {
    let bus = PrivateBus::start();
    // Longer than the hang limit, so a caller that waits for the service answers past the limit.
    let bound = A_HANG + A_HANG;
    let (_service, calls) = bus.serve_notifications_with_capabilities(
        Behavior {
            delay: bound,
            refuse_first: 0,
        },
        &["actions"],
    );
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, bound));
    let calling = notifier.clone();
    let place = folder("wedged");
    let notice = notice(FolderWriteFailureSituation::SharedFolder);
    returns_within_a_hang(
        "notify returned before the wedged service answered",
        move || {
            calling.notify(&place, &notice);
        },
    );
    assert!(
        calls
            .lock()
            .expect("the calls lock is not poisoned")
            .is_empty(),
        "the wedged service still has not answered"
    );
    let shutting = notifier;
    returns_within_a_hang(
        "shutdown ends after its own bound while the service still waits",
        move || {
            shutting.shutdown();
        },
    );
    assert!(
        calls
            .lock()
            .expect("the calls lock is not poisoned")
            .is_empty(),
        "the service never answered before the end returned"
    );
}

#[test]
fn the_learn_more_action_opens_the_release_help_page() {
    let bus = PrivateBus::start();
    let (service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let (sender, receiver) = mpsc::channel::<String>();
    let recorder = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&recorder);
    let opener: Arc<dyn Fn(&str) + Send + Sync + 'static> = Arc::new(move |url: &str| {
        recorded
            .lock()
            .expect("the recorded urls lock is not poisoned")
            .push(url.to_string());
        if sender.send(url.to_string()).is_err() {
            tracing::debug!("the help url test receiver is gone");
        }
    });
    let notifier =
        FolderWriteNotifier::spawn(config_with_opener(&bus, Duration::from_secs(3), opener));
    notifier.notify(
        &folder("action"),
        &notice(FolderWriteFailureSituation::SharedFolder),
    );
    wait_for_calls(&calls, 1);
    crate::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(1_u32, "learn-more"),
    ))
    .expect("the action signal is sent");
    let opened = receiver
        .recv_timeout(A_HANG)
        .expect("the action opens the help page");
    assert_eq!(
        opened,
        crate::folder_write_notice::help_page_url(env!("CARGO_PKG_VERSION"))
    );
    notifier.shutdown();
}

#[test]
fn a_server_without_the_actions_capability_gets_the_text_without_an_action() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["body"]);
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.notify(
        &folder("no-actions"),
        &notice(FolderWriteFailureSituation::SharedFolder),
    );
    wait_for_calls(&calls, 1);
    notifier.shutdown();
    let seen = calls
        .lock()
        .expect("the calls lock is not poisoned")
        .clone();
    assert!(
        seen[0].actions.is_empty(),
        "the text stands alone: {seen:?}"
    );
}

#[test]
fn the_change_messages_carry_normal_urgency_and_ordinary_ones_low() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions"]);
    let notifier = FolderWriteNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.notify(
        &folder("change-urgency"),
        &notice(FolderWriteFailureSituation::FullDrive),
    );
    notifier.notify(
        &folder("ordinary-urgency"),
        &notice(FolderWriteFailureSituation::SharedFolder),
    );
    wait_for_calls(&calls, 2);
    notifier.shutdown();
    let seen = calls
        .lock()
        .expect("the calls lock is not poisoned")
        .clone();
    assert_eq!(seen[0].urgency, Some(1), "a full drive is a change message");
    assert_eq!(seen[1].urgency, Some(0), "a shared folder is ordinary");
}

/// The opener runs on a thread of its own:
/// the caller is back while the program still runs.
#[test]
fn the_help_page_opener_is_not_waited_for() {
    let root =
        crate::test_scratch::scratch_root().join(format!("help-opener-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("the scratch folder");
    let gate = root.join("gate");
    let made = std::process::Command::new("mkfifo")
        .arg(&gate)
        .status()
        .expect("mkfifo starts");
    assert!(made.success(), "the gate pipe is made");
    let mut command = std::process::Command::new("cat");
    command.arg(&gate);
    let timed_out = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = Arc::clone(&timed_out);
    let gate_for_guard = gate.clone();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = std::thread::spawn(move || {
        if stop_rx.recv_timeout(A_HANG).is_err() {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = std::fs::write(&gate_for_guard, b"go\n");
        }
    });
    let thread = run_on_a_thread(command).expect("a thread starts");
    let finished_early = thread.is_finished();
    let _ = stop_tx.send(());
    guard.join().expect("the guard thread finishes");
    assert!(
        !timed_out.load(std::sync::atomic::Ordering::SeqCst),
        "the caller did not wait for the program"
    );
    assert!(!finished_early, "the program is still running");
    std::fs::write(&gate, b"go\n").expect("the program is let go");
    thread.join().expect("the opener's thread ends");
    std::fs::remove_dir_all(&root).ok();
}
