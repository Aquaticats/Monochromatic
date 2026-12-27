//! Tests for the notifier thread in `unplayable_notification.rs`,
//! pulled in by `#[cfg(test)] #[path = "unplayable_notification_tests.rs"] mod tests;` at the bottom of that file.
//! They run against a private bus with a recording notification service;
//! the user's session bus is never used.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::unplayable_notification_bus_support::{
    Behavior,
    PrivateBus,
};
use monochromatic_waiting_in_tests::{
    A_HANG,
    returns_within_a_hang,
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

fn config_for(
    bus: &PrivateBus,
    timeout: Duration,
) -> UnplayableConfig {
    let address = bus.address.clone();
    return UnplayableConfig {
        identity: identity(),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                timeout,
            );
        }),
    };
}

fn files(names: &[&str]) -> Vec<PathBuf> {
    return names
        .iter()
        .map(|name| return PathBuf::from("/invented/library").join(name))
        .collect();
}

#[test]
fn a_report_becomes_exactly_one_notification_and_a_repeat_adds_none() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.report(&files(&["Example Track.flac"]));
    notifier.report(&files(&["Example Track.flac"]));
    notifier.shutdown();
    let seen = calls.lock().expect("not poisoned").clone();
    assert_eq!(
        seen.len(),
        1,
        "the repeat of the same file posts nothing: {seen:?}"
    );
    assert_eq!(seen[0].summary, "Cannot play a file");
    assert_eq!(seen[0].body, "Example Track.flac can't be played.");
}

#[test]
fn a_report_of_a_file_without_sound_names_that_it_has_no_sound() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.report_no_sound(&files(&["Silent Reel.mkv"]));
    notifier.shutdown();
    let seen = calls.lock().expect("not poisoned").clone();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0].body,
        "Silent Reel.mkv can't be played. It has no sound."
    );
}

#[test]
fn several_files_in_one_report_are_one_notification_with_a_count() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.report(&files(&["a.wav", "b.wav", "c.wav"]));
    notifier.shutdown();
    let seen = calls.lock().expect("not poisoned").clone();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].body, "3 files can't be played, including a.wav.");
}

#[test]
fn an_empty_report_posts_nothing_and_does_not_even_connect() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&attempts);
    let notifier = UnplayableNotifier::spawn(UnplayableConfig {
        identity: identity(),
        connect: Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            return Err(zbus::Error::Failure("no bus in this test".to_string()));
        }),
    });
    notifier.report(&[]);
    notifier.shutdown();
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        0,
        "nothing to say, so the bus is never opened"
    );
}

#[test]
fn a_new_file_after_an_earlier_report_posts_a_second_notification_for_that_file_only() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.report(&files(&["a.wav"]));
    notifier.report(&files(&["a.wav", "b.wav"]));
    notifier.shutdown();
    let bodies: Vec<String> = calls
        .lock()
        .expect("not poisoned")
        .iter()
        .map(|call| return call.body.clone())
        .collect();
    assert_eq!(
        bodies,
        vec![
            "a.wav can't be played.".to_string(),
            "b.wav can't be played.".to_string()
        ]
    );
}

#[test]
fn a_refused_post_is_not_retried_and_a_later_report_still_reaches_the_service() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications_with(Behavior {
        delay: Duration::ZERO,
        refuse_first: 1,
    });
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.report(&files(&["early.wav"]));
    notifier.report(&files(&["late.wav"]));
    notifier.shutdown();
    let bodies: Vec<String> = calls
        .lock()
        .expect("not poisoned")
        .iter()
        .map(|call| return call.body.clone())
        .collect();
    assert_eq!(
        bodies,
        vec!["late.wav can't be played.".to_string()],
        "the refused early file is not told again"
    );
}

#[test]
fn a_bus_with_no_notification_service_ends_quietly_and_shows_nothing_to_wait_for() {
    let bus = PrivateBus::start();
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    let one = files(&["a.wav"]);
    let more = files(&["b.wav", "c.wav"]);
    returns_within_a_hang("a missing service does not hold the caller", move || {
        notifier.report(&one);
        notifier.report(&more);
        notifier.shutdown();
    });
}

#[test]
fn a_connection_that_cannot_be_made_never_panics_and_report_returns_at_once() {
    let notifier = UnplayableNotifier::spawn(UnplayableConfig {
        identity: identity(),
        connect: Box::new(|| return Err(zbus::Error::Failure("no bus in this test".to_string()))),
    });
    let calling = notifier.clone();
    returns_within_a_hang("report only posts a message", move || {
        calling.report(&files(&["a.wav"]));
        calling.report(&files(&["b.wav"]));
    });
    notifier.shutdown();
}

#[test]
fn a_service_that_never_answers_does_not_block_the_caller_and_shutdown_waits_only_the_method_timeout()
 {
    let bus = PrivateBus::start();
    // Longer than the hang limit, so a caller that waits for the service answers past the limit.
    let bound = A_HANG + A_HANG;
    let (_service, calls) = bus.serve_notifications(bound);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, bound));
    let calling = notifier.clone();
    let reported = files(&["a.wav"]);
    returns_within_a_hang("report returns before the service answers", move || {
        calling.report(&reported);
    });
    assert!(
        calls.lock().expect("not poisoned").is_empty(),
        "the service has not answered"
    );
    returns_within_a_hang(
        "shutdown ends after its own bound while the service still waits",
        move || {
            notifier.shutdown();
        },
    );
    assert!(
        calls.lock().expect("not poisoned").is_empty(),
        "the service never answered before the end returned"
    );
}

#[test]
fn reporting_after_shutdown_is_harmless() {
    let notifier = UnplayableNotifier::spawn(UnplayableConfig {
        identity: identity(),
        connect: Box::new(|| return Err(zbus::Error::Failure("no bus in this test".to_string()))),
    });
    notifier.shutdown();
    notifier.report(&files(&["a.wav"]));
    notifier.shutdown();
}

#[test]
fn dropping_every_handle_without_shutdown_still_delivers_what_was_posted_and_ends_the_thread() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.report(&files(&["a.wav"]));
    drop(notifier);
    let end = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while calls.lock().expect("not poisoned").is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        calls.lock().expect("not poisoned").len(),
        1,
        "the report posted before the drop is still delivered"
    );
}

fn worker_with(connect: Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>) -> Worker {
    return Worker {
        line: monochromatic_desktop_notification::Poster::on_bus(identity(), connect),
        ledger: Some(Ledger::new()),
    };
}

#[test]
fn the_first_failed_post_sets_the_warned_flag_and_a_report_with_nothing_new_does_not() {
    let mut worker = worker_with(Box::new(|| {
        return Err(zbus::Error::Failure("no bus in this test".to_string()));
    }));
    worker.handle(&[]);
    assert!(
        !worker.line.warned(),
        "an empty report posts nothing, so nothing fails"
    );
    worker.handle(&files(&["a.wav"]));
    assert!(
        worker.line.warned(),
        "the first failure is logged as the one warning"
    );
    worker.handle(&files(&["a.wav"]));
    assert!(worker.line.warned(), "the flag stays set");
}

#[test]
fn a_successful_post_leaves_the_warned_flag_clear() {
    let bus = PrivateBus::start();
    let (_service, _calls) = bus.serve_notifications(Duration::ZERO);
    let address = bus.address.clone();
    let mut worker = worker_with(Box::new(move || {
        return crate::dbus_step_bound::connect(
            zbus::connection::Builder::address(address.as_str()),
            Duration::from_secs(3),
        );
    }));
    worker.handle(&files(&["a.wav"]));
    assert!(!worker.line.warned());
    assert!(
        worker.line.connected(),
        "the connection is kept for the next report"
    );
}

#[test]
fn a_failed_post_drops_the_connection_and_the_next_report_connects_again() {
    let first_bus = PrivateBus::start();
    let (_first_service, first_calls) = first_bus.serve_notifications(Duration::ZERO);
    let address = Arc::new(std::sync::Mutex::new(first_bus.address.clone()));
    let attempts = Arc::new(AtomicUsize::new(0));
    let connect_address = Arc::clone(&address);
    let connect_attempts = Arc::clone(&attempts);
    let mut worker = worker_with(Box::new(move || {
        connect_attempts.fetch_add(1, Ordering::SeqCst);
        let current = connect_address
            .lock()
            .expect("the address lock is not poisoned")
            .clone();
        return crate::dbus_step_bound::connect(
            zbus::connection::Builder::address(current.as_str()),
            Duration::from_secs(3),
        );
    }));
    worker.handle(&files(&["first.wav"]));
    assert_eq!(
        first_calls.lock().expect("not poisoned").len(),
        1,
        "the first report reaches the first bus"
    );
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
    drop(first_bus);
    let second_bus = PrivateBus::start();
    let (_second_service, second_calls) = second_bus.serve_notifications(Duration::ZERO);
    *address.lock().expect("the address lock is not poisoned") = second_bus.address.clone();
    worker.handle(&files(&["second.wav"]));
    assert!(
        !worker.line.connected(),
        "the failed post on the dead bus dropped the cached connection"
    );
    worker.handle(&files(&["third.wav"]));
    let bodies: Vec<String> = second_calls
        .lock()
        .expect("not poisoned")
        .iter()
        .map(|call| return call.body.clone())
        .collect();
    assert_eq!(
        bodies,
        vec!["third.wav can't be played.".to_string()],
        "the report after a dead connection reaches the restarted bus"
    );
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        2,
        "the failed post dropped the cached connection so the next report connected again"
    );
}

/// A successful notification belongs to a particular version of a file,
/// even across app restarts.
#[test]
fn unplayable_history_survives_restart_and_releases_a_changed_file() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let directory = crate::identity::config_dir().expect("disposable profile");
    assert!(directory.starts_with(crate::test_scratch::scratch_root()));
    let first = directory.join("first.mp4");
    let second = directory.join("second.mp4");
    std::fs::write(&first, b"bad").expect("write the first file");
    std::fs::write(&second, b"broken").expect("write the second file");
    let launch = || return UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    let before = launch();
    before.report(std::slice::from_ref(&first));
    before.shutdown();
    let restarted = launch();
    restarted.report(&[first.clone(), second.clone(), first.clone()]);
    restarted.shutdown();
    {
        let seen = calls.lock().expect("calls");
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[1].body, "second.mp4 can't be played.");
    }
    std::fs::write(&first, b"replaced but still unreadable").expect("replace the file");
    let after = launch();
    after.report(&[first, second]);
    after.shutdown();
    let seen = calls.lock().expect("calls");
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[2].body, "first.mp4 can't be played.");
}

#[test]
fn a_successful_peak_releases_notice_history_even_when_the_file_is_unchanged() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let path = crate::identity::config_dir()
        .expect("test profile")
        .join("retry.mp4");
    assert!(path.starts_with(crate::test_scratch::scratch_root()));
    std::fs::write(&path, b"unchanged").expect("write the file");
    let launch = || return UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    let before = launch();
    before.report(std::slice::from_ref(&path));
    before.shutdown();
    let recovered = launch();
    recovered.measured(&[(path.clone(), crate::track_measure::TrackMeasure::default())]);
    recovered.report(std::slice::from_ref(&path));
    let good = crate::track_measure::TrackMeasure {
        peak_dbtp: Some(0.0),
        ..crate::track_measure::TrackMeasure::default()
    };
    recovered.measured(&[(path.clone(), good)]);
    recovered.shutdown();
    assert_eq!(calls.lock().expect("calls").len(), 1);
    let later = launch();
    later.report(&[path]);
    later.shutdown();
    assert_eq!(calls.lock().expect("calls").len(), 2);
}

#[test]
fn a_refused_bus_post_is_not_remembered_after_restart() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications_with(Behavior {
        delay: Duration::ZERO,
        refuse_first: 1,
    });
    let root = crate::identity::config_dir().expect("test profile");
    assert!(root.starts_with(crate::test_scratch::scratch_root()));
    let failed = root.join("failed.mp4");
    let delivered = root.join("delivered.mp4");
    std::fs::write(&failed, b"failed").expect("first");
    std::fs::write(&delivered, b"delivered").expect("second");
    let before = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    before.report(std::slice::from_ref(&failed));
    before.report(std::slice::from_ref(&delivered));
    before.shutdown();
    let after = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    after.report(&[failed, delivered]);
    after.shutdown();
    let seen = calls.lock().expect("calls");
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[1].body, "failed.mp4 can't be played.");
    let saved = std::fs::read_to_string(root.join("unplayable-notices.json"))
        .expect("saved notice versions");
    assert!(!saved.contains(".mp4"), "never store the media names");
}

/// A measure before any report in a later run clears the saved entry,
/// so the file is told again when it breaks later.
#[test]
fn a_measure_before_any_report_releases_the_saved_history_entry() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let path = crate::identity::config_dir()
        .expect("test profile")
        .join("healed-before-report.mp4");
    assert!(path.starts_with(crate::test_scratch::scratch_root()));
    std::fs::write(&path, b"broken").expect("write the file");
    let launch = || return UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    let before = launch();
    before.report(std::slice::from_ref(&path));
    before.shutdown();
    assert_eq!(calls.lock().expect("calls").len(), 1);
    let recovered = launch();
    recovered.measured(&[(
        path.clone(),
        crate::track_measure::TrackMeasure {
            peak_dbtp: Some(0.0),
            ..crate::track_measure::TrackMeasure::default()
        },
    )]);
    recovered.shutdown();
    let later = launch();
    later.report(&[path]);
    later.shutdown();
    assert_eq!(
        calls.lock().expect("calls").len(),
        2,
        "the mended file that breaks again is told again"
    );
}

/// A file that was told,
/// then measured with a real peak,
/// is told again when it fails later,
/// by the updates as the engine sends them.
#[test]
fn a_measure_heard_from_the_engine_releases_the_notice_history() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let paths = files(&["Heals Later.flac"]);
    let notifier = UnplayableNotifier::spawn(config_for(&bus, Duration::from_secs(3)));
    notifier.hear(&crate::command::Update::Unplayable(std::sync::Arc::new(
        paths.clone(),
    )));
    let good = crate::track_measure::TrackMeasure {
        peak_dbtp: Some(0.0),
        ..crate::track_measure::TrackMeasure::default()
    };
    notifier.hear(&crate::command::Update::Measures(vec![(
        paths[0].clone(),
        good,
    )]));
    notifier.hear(&crate::command::Update::Unplayable(std::sync::Arc::new(
        paths,
    )));
    notifier.shutdown();
    assert_eq!(
        calls.lock().expect("not poisoned").len(),
        2,
        "the later failure is told again"
    );
}
