//! Controls for the work of one request,
//! on a private bus with a recording notification service.
//! No test here reaches the person's session bus.

/// Everything in the file under test.
use super::*;
/// The bound the crate puts on a step of its own.
use monochromatic_desktop_notification::linux::dbus_step_bound::DBUS_STEP_BOUND;
/// What:
///     `PrivateBus` is a `dbus-daemon` of the test's own.
/// Why:
///     Nothing is shown on a screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivateBus } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::linux::recording_server::PrivateBus;
/// What:
///     `Arc` is a shared pointer:
///     every holder keeps the value alive.
/// Why:
///     The poster's connect function holds the bus beside the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
use std::sync::Arc;
/// A length of time,
/// for a service that answers at once.
use std::time::Duration;

/// A request with a channel,
/// as the TypeScript package writes one.
const REQUEST: &str = r#"{"appName":"App","appIcon":"","title":"T","body":"B",
    "urgency":"critical","channel":"org.example.kind","stays":true,"sound":"allowed"}"#;

/// A poster maker for a bus of the test's own.
// `impl FnOnce(..)` is "some function of this shape"; `move` lets it keep the shared bus.
fn poster_on(bus: Arc<PrivateBus>) -> impl FnOnce(AppIdentity) -> Poster {
    return move |identity| {
        // `Box::new` puts the connect function where the poster can keep it.
        return Poster::on_bus(
            identity,
            Box::new(move || return bus.connect(DBUS_STEP_BOUND)),
        );
    };
}

/// The notification arrives with its channel,
/// and the answer is `shown`.
// `#[test]` hands the function to the test runner, and a failing `assert_eq!` fails it.
#[test]
fn a_request_is_posted_with_its_channel() {
    // `Arc::new` makes the bus shareable.
    let bus: Arc<PrivateBus> = Arc::new(PrivateBus::start());
    // `_service` keeps the recording service's connection alive; `calls` is its record.
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    // `Arc::clone` hands the connect function its own hold on the bus.
    assert_eq!(post(REQUEST, poster_on(Arc::clone(&bus))), "shown");
    // `.lock()` waits for the service's thread to let go of the list; `.expect` takes it.
    let recorded = calls.lock().expect("the recorded calls lock");
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].summary, "T");
    // `.as_deref()` looks at the text inside the `Option<String>` without taking it.
    assert_eq!(recorded[0].channel.as_deref(), Some("org.example.kind"));
    assert_eq!(recorded[0].urgency, Some(2));
    assert_eq!(recorded[0].expire_timeout, 0);
}

/// A bus without a notification service is a failure in words.
#[test]
fn a_bus_without_a_service_is_a_failure() {
    let bus: Arc<PrivateBus> = Arc::new(PrivateBus::start());
    let answer: String = post(REQUEST, poster_on(Arc::clone(&bus)));
    assert!(answer.starts_with("failed\nno-service\n"), "{answer}");
}

/// A request that cannot be read is answered in words,
/// and no poster is made.
#[test]
fn an_unreadable_request_posts_nothing() {
    // `unreachable!` panics if it is ever run, which fails the test.
    let answer: String = post("{", |_| unreachable!("no poster for an unreadable request"));
    assert!(
        answer.starts_with("failed\nbad-request\nthe request cannot be read: "),
        "{answer}"
    );
}

/// A panic with a fixed text and one with a filled-in text both answer with their words.
#[test]
fn a_panic_becomes_an_answer() {
    // `|| panic!(..)` is a function without arguments that only panics.
    assert_eq!(
        answer_of(|| panic!("fixed words")),
        "failed\npanic\nfixed words"
    );
    let filled: u8 = 7;
    assert_eq!(
        answer_of(move || panic!("words with {filled}")),
        "failed\npanic\nwords with 7"
    );
    // `std::panic::panic_any` panics with a value that is no text.
    assert_eq!(
        answer_of(|| std::panic::panic_any(())),
        "failed\npanic\na panic without words"
    );
    // `String::from` makes an owned copy, for a function that returns.
    assert_eq!(answer_of(|| return String::from("shown")), "shown");
}
