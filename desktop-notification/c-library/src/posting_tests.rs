//! Controls for the work of one request,
//! on a private bus with a recording notification service.
//! No test here reaches the person's session bus.

/// Everything in the file under test.
use super::*;
/// Withdrawing by the number a post answered with.
use crate::kept_notifications::withdraw;
/// Where the crate would create a channel.
use monochromatic_desktop_notification::linux::ChannelFolders;
/// The bound the crate puts on a step of its own.
use monochromatic_desktop_notification::linux::dbus_step_bound::DBUS_STEP_BOUND;
/// How the recording service misbehaves,
/// for one that does not.
use monochromatic_desktop_notification::linux::recording_server::Behavior;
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
///     `PathBuf` is an owned path.
/// Why:
///     The test's own folders are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::path::PathBuf;
/// What:
///     `Arc` is a shared pointer:
///     every holder keeps the value alive.
///     `Weak` points at the same value without keeping it alive.
/// Why:
///     The poster's connect function holds the bus beside the test,
///     and one test ends the bus before the poster.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
use std::sync::{
    Arc,
    Weak,
};
/// A length of time,
/// for a service that answers at once.
use std::time::Duration;

/// A request with a channel,
/// as the TypeScript package writes one.
const REQUEST: &str = r#"{"appName":"App","appIcon":"","title":"T","body":"B",
    "urgency":"critical","channel":{"name":"org.example.kind","title":"Kind","description":"What it is",
    "icon":"","startsWithoutPopUp":true},"stays":true,"sound":"allowed"}"#;

/// A folder of this test process that nothing is meant to make,
/// so that no test of this file looks among the person's files.
fn folder_of_the_test() -> PathBuf {
    // What:     `var_os` reads a variable of the process, and `.expect(..)` takes its value.
    //           `.join(..)` appends to a path, and `format!` fills the process's number into the name.
    // Why:      The private bus keeps its socket under the same folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(process.env.XDG_RUNTIME_DIR!, `posting-test-${process.pid}`);
    // ```
    return PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR"))
        .join(format!("posting-test-{}", std::process::id()));
}

/// Folders of the test's own for the channels of a poster.
fn folders_of_the_test() -> ChannelFolders {
    let folder: PathBuf = folder_of_the_test();
    // `vec![..]` is a list written out.
    return ChannelFolders {
        data: folder.join("data"),
        config: folder.join("config"),
        system_configs: vec![folder.join("system")],
        longest_wait: DBUS_STEP_BOUND,
    };
}

/// A poster maker for a bus of the test's own.
// `impl FnOnce(..)` is "some function of this shape"; `move` lets it keep the shared bus.
fn poster_on(bus: Arc<PrivateBus>) -> impl FnOnce(AppIdentity) -> Poster {
    return move |identity| {
        // `Box::new` puts the connect function where the poster can keep it.
        return Poster::on_bus(
            identity,
            Box::new(move || return bus.connect(DBUS_STEP_BOUND)),
        )
        .with_channel_folders(folders_of_the_test());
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
    // This service is not Plasma, so nothing was made for the channel.
    assert!(!folder_of_the_test().exists());
}

/// The request again,
/// asking to be withdrawable.
fn withdrawable_request() -> String {
    // `.replace` makes a changed copy of the request.
    return REQUEST.replace("\"stays\"", "\"withdrawable\":true,\"stays\"");
}

/// The number in the answer to a withdrawable post.
fn number_in(answer: &str) -> u32 {
    // `.strip_prefix` gives what follows the word, and `.parse` reads it as the number the function returns.
    return answer
        .strip_prefix("shown\n")
        .expect("a shown notification with a number")
        .parse()
        .expect("a whole number");
}

/// A post that asks for it is answered with a number,
/// which withdraws that notification and no other,
/// and only once.
#[test]
fn a_withdrawable_notification_is_withdrawn_once_by_its_number() {
    let bus: Arc<PrivateBus> = Arc::new(PrivateBus::start());
    // `closed` is the record of the notifications the service was asked to take away.
    let (_service, _calls, closed) = bus.serve_recording_closes(Behavior::default(), &["actions"]);
    let first: u32 = number_in(&post(&withdrawable_request(), poster_on(Arc::clone(&bus))));
    let second: u32 = number_in(&post(&withdrawable_request(), poster_on(Arc::clone(&bus))));
    assert_ne!(first, second);
    // Nothing was withdrawn by posting alone.
    assert!(closed.lock().expect("the closed ids lock").is_empty());
    assert_eq!(withdraw(second), "withdrawn");
    // The service numbers its notifications from one, so the second post is its 2.
    assert_eq!(*closed.lock().expect("the closed ids lock"), [2]);
    let again: String = withdraw(second);
    assert!(again.starts_with("failed\nbad-request\n"), "{again}");
    assert_eq!(withdraw(first), "withdrawn");
    assert_eq!(*closed.lock().expect("the closed ids lock"), [2, 1]);
}

/// Withdrawing after the bus is gone is a failure in words.
#[test]
fn withdrawing_after_the_bus_is_gone_is_a_failure() {
    let bus: Arc<PrivateBus> = Arc::new(PrivateBus::start());
    let (_service, _calls, _closed) = bus.serve_recording_closes(Behavior::default(), &["actions"]);
    // What:     `Arc::downgrade` gives a `Weak`, a hold that does not keep the bus alive, and
    //           `.upgrade()` reaches the bus while it is there.
    // Why:      The kept poster holds on to its connect function,
    //           and the bus has to end while the poster is still kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loose = new WeakRef(bus);
    // ```
    let loose: Weak<PrivateBus> = Arc::downgrade(&bus);
    let answer: String = post(&withdrawable_request(), move |identity| {
        return Poster::on_bus(
            identity,
            Box::new(move || return loose.upgrade().expect("the bus").connect(DBUS_STEP_BOUND)),
        )
        .with_channel_folders(folders_of_the_test());
    });
    // The last hold on the bus goes, which ends its daemon.
    drop(bus);
    let withdrawal: String = withdraw(number_in(&answer));
    assert!(withdrawal.starts_with("failed\n"), "{withdrawal}");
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
