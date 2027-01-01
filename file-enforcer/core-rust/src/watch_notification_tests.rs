//! What:
//!  Tests for the notification `watch_notification` builds and for what becomes of one that cannot be shown.
//! Why:
//!  The words,
//!  the channel and the urgency are what a person meets,
//!  and a desktop that fails or is late must only be reported.
//!  Every test posts through a stand-in of its own,
//!  so none reaches a desktop.
//!  The call on a session bus is read by `package/file-enforcer/cli/tests/binary/watch.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('watch notification', () => { it('posts on its own channel', () => { ... }); });
//! ```

/// What:
///  `use super::*` brings in everything the module under test has,
///  its private names and its imports included.
/// Why:
///  The tests check the private helpers directly beside the module that calls them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as watchNotification from './watchNotification';
/// ```
use super::*;
/// Import the list that collects output lines.
/// What:
///     `CollectingSink` is this crate's `EventSink` that only keeps what it is given.
/// Why:
///     A test reads the warnings from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CollectingSink } from './event';
/// ```
use crate::event::CollectingSink;
/// Import the lock around a value.
/// What:
///     `Mutex<T>` lets one thread at a time use a value (TypeScript has one thread and needs none).
/// Why:
///     The stand-in runs on the posting thread and the test reads what it kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An ordinary array.
/// ```
use std::sync::Mutex;
/// Import a length of time.
/// What:
///     `Duration` is a span of time with its unit built in.
/// Why:
///     The late stand-in waits one and a test waits no longer than another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;
/// Import a point in time.
/// What:
///     `Instant` is a reading of a clock that only goes forward.
/// Why:
///     A test measures how long a call took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///  What the keeping stand-in was given.
///  `static` is one value for the whole test program.
///  `Mutex<Vec<Notice>>` is a list behind a lock.
/// Why:
///  A plain function has nowhere else to keep it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT: Notice[] = [];
/// ```
static KEPT: Mutex<Vec<Notice>> = Mutex::new(Vec::new());

/// How long the late stand-in takes to answer.
const LATE_ANSWER: Duration = Duration::from_secs(2);

/// How long a test looks for a warning before it gives up.
const LONGEST_LOOK: Duration = Duration::from_secs(10);

/// What:
///  A stand-in that keeps a copy of the notification and takes it.
///  `.lock()` waits for the list,
///  `.expect(..)` stops the test if an earlier holder panicked,
///  and `.clone()` copies the borrowed notification so it can be kept.
/// Why:
///  A test reads what the watcher would have sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keep: Post = (notice) => { KEPT.push(structuredClone(notice)); };
/// ```
fn keep(notice: &Notice) -> Result<(), NotificationError> {
    KEPT.lock().expect("the kept list").push(notice.clone());
    // `Ok(())` says it was done.
    return Ok(());
}

/// What:
///  A stand-in for a desktop where nobody serves notifications.
///  `Err(..)` is the failure side of `Result`.
/// Why:
///  The watcher has to report it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refuse: Post = () => { throw new NoService('nobody is there'); };
/// ```
fn refuse(_notice: &Notice) -> Result<(), NotificationError> {
    // `.to_string()` makes an owned copy of the words.
    return Err(NotificationError::NoService("nobody is there".to_string()));
}

/// What:
///  A stand-in for a server that answers late.
///  `sleep` stops this thread only.
/// Why:
///  The watcher must not wait for it where it is not asked to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerLate: Post = async () => { await sleep(2000); };
/// ```
fn answer_late(_notice: &Notice) -> Result<(), NotificationError> {
    std::thread::sleep(LATE_ANSWER);
    // Success, late.
    return Ok(());
}

/// What:
///  A stand-in with a defect of its own:
///  `panic!` crashes the thread it runs on.
/// Why:
///  A crashed posting thread must be reported and must not stop the watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crash: Post = () => { throw new Error('a defect'); };
/// ```
fn crash(_notice: &Notice) -> Result<(), NotificationError> {
    panic!("a stand-in that crashes on purpose");
}

/// The words,
/// the channel,
/// the urgency and the stay of the notification,
/// which pops up as it did before it had a channel.
#[test]
fn a_hand_edit_is_announced_on_its_own_channel_with_the_words_sent_until_now() {
    let mut notifier = WatchNotifier::posting_through(keep);
    let mut sink = CollectingSink::default();
    notifier.notify_edited("CLAUDE.md");
    notifier.finish(&mut sink);
    assert_eq!(
        *KEPT.lock().expect("the kept list"),
        vec![Notice {
            title: "file-enforcer: write protected".to_string(),
            body: "\"CLAUDE.md\" was modified externally and has been reverted.".to_string(),
            urgency: Urgency::Normal,
            channel: Some(Channel {
                name: "monochromatic-generated-file-put-back".to_string(),
                title: "Generated file put back".to_string(),
                description: "A hand edit of a generated file was undone".to_string(),
                icon: String::new(),
                starts_without_pop_up: false,
            }),
            sound: Sound::Allowed,
            lifetime: Lifetime::GoesByItself,
            buttons: Vec::new(),
            after_press: AfterPress::Goes,
        }]
    );
    assert!(sink.events.is_empty(), "{:?}", sink.events);
}

/// A failure is one warning that names the file and the reason,
/// found by the look that waits for nothing.
#[test]
fn a_notification_that_cannot_be_shown_becomes_one_warning_with_the_file_and_the_reason() {
    let mut notifier = WatchNotifier::posting_through(refuse);
    let mut sink = CollectingSink::default();
    notifier.notify_edited("AGENTS.md");
    let started = Instant::now();
    while sink.events.is_empty() && started.elapsed() < LONGEST_LOOK {
        notifier.report_finished(&mut sink);
        std::thread::sleep(Duration::from_millis(5));
    }
    notifier.finish(&mut sink);
    assert_eq!(sink.events.len(), 1, "{:?}", sink.events);
    let warning = &sink.events[0];
    assert_eq!(warning.event_type, "warning");
    assert_eq!(warning.code, "notification-not-shown");
    assert_eq!(warning.fields["path"], "AGENTS.md");
    assert!(
        warning
            .message
            .contains("no notification service: nobody is there"),
        "{}",
        warning.message
    );
}

/// Neither starting a notification nor looking for failures waits for a server that answers late;
/// collecting it does.
#[test]
fn a_late_answer_holds_up_neither_the_start_nor_the_look_for_failures() {
    let mut notifier = WatchNotifier::posting_through(answer_late);
    let mut sink = CollectingSink::default();
    let started = Instant::now();
    notifier.notify_edited("CLAUDE.md");
    notifier.report_finished(&mut sink);
    let returned_after = started.elapsed();
    assert!(returned_after < LATE_ANSWER, "{returned_after:?}");
    assert_eq!(notifier.pending.len(), 1, "it is still on its way");
    notifier.finish(&mut sink);
    assert!(started.elapsed() >= LATE_ANSWER, "finishing waits for it");
    assert!(sink.events.is_empty(), "{:?}", sink.events);
}

/// A posting thread that crashes is a warning like any other failure.
#[test]
fn a_posting_thread_that_crashes_is_reported() {
    let mut notifier = WatchNotifier::posting_through(crash);
    let mut sink = CollectingSink::default();
    notifier.notify_edited("CLAUDE.md");
    notifier.finish(&mut sink);
    assert_eq!(sink.events.len(), 1, "{:?}", sink.events);
    assert!(
        sink.events[0]
            .message
            .contains("the thread posting it stopped"),
        "{}",
        sink.events[0].message
    );
}
