//! Tests of what the body of a notification looks like on the bus,
//! on a private bus with a recording notification service:
//! a server that reads markup gets the text encoded,
//! another one gets it as it is.

use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::linux::dbus_step_bound::METHOD_TIMEOUT;
use crate::linux::poster::Poster;
use crate::linux::progress::ProgressNotification;
use crate::linux::recording_server::{
    Behavior,
    Calls,
    PrivateBus,
};
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Button,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};
use crate::what_every_system_shares::press::on_press;
use crate::what_every_system_shares::progress_view::{
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// A server that reads markup in the body and draws buttons,
/// as Plasma lists it.
const READS_MARKUP: &[&str] = &["actions", "body", "body-markup"];

/// A server that draws buttons and shows the body as it gets it.
const SHOWS_TEXT: &[&str] = &["actions", "body"];

/// A text as a caller writes it,
/// with each character markup gives a meaning,
/// quotes,
/// line breaks,
/// texts that already look encoded,
/// and texts that look like the end of a markup document.
const GIVEN: &str = "cp <file> \"a\" 'b' > log && echo done\nVec<Vec<u8>> &amp; &lt;x&gt; &#65; &\n\n</html> ]]> <![CDATA[ <a href=\"x\">";

/// `GIVEN` as a server that reads markup has to get it:
/// only `&`,
/// `<` and `>` are written as entities,
/// so quotes and line breaks arrive unchanged.
const ENCODED: &str = "cp &lt;file&gt; \"a\" 'b' &gt; log &amp;&amp; echo done\nVec&lt;Vec&lt;u8&gt;&gt; &amp;amp; &amp;lt;x&amp;gt; &amp;#65; &amp;\n\n&lt;/html&gt; ]]&gt; &lt;![CDATA[ &lt;a href=\"x\"&gt;";

/// A title with the same characters;
/// the specification allows markup in the body only.
const TITLE: &str = "R&D: <file> is > 1 GiB";

/// The app of these tests.
fn identity() -> AppIdentity {
    return AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: "org.example.app".to_string(),
        windows_app_user_model_id: "Example.App".to_string(),
        icon_file: None,
        desktop_entry: "org.example.app".to_string(),
        app_name: "Example".to_string(),
        app_icon: "example-icon".to_string(),
    };
}

/// A poster on the private bus,
/// whose every step on the bus ends within `bound`.
fn poster(
    bus: &PrivateBus,
    bound: Duration,
) -> Poster {
    let address = bus.address.clone();
    return Poster::on_bus(
        identity(),
        Box::new(move || {
            return crate::linux::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                bound,
            );
        }),
    );
}

/// A notification with this body and these buttons.
fn notice(
    body: &str,
    buttons: Vec<Button>,
) -> Notice {
    return Notice {
        title: TITLE.to_string(),
        body: body.to_string(),
        urgency: Urgency::Normal,
        channel: None,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons,
        after_press: AfterPress::Goes,
    };
}

/// The bodies the service was given,
/// in order.
fn bodies(calls: &Calls) -> Vec<String> {
    return calls
        .lock()
        .expect("not poisoned")
        .iter()
        .map(|call| return call.body.clone())
        .collect();
}

#[test]
fn a_server_that_reads_markup_gets_the_body_encoded_and_the_title_as_it_is() {
    let bus = PrivateBus::start();
    let (_service, calls, _questions) =
        bus.serve_counting_questions(Behavior::default(), Some(READS_MARKUP));
    poster(&bus, METHOD_TIMEOUT)
        .post(&notice(GIVEN, Vec::new()), None)
        .expect("posted");
    assert_eq!(bodies(&calls), vec![ENCODED]);
    assert_eq!(calls.lock().expect("not poisoned")[0].summary, TITLE);
}

#[test]
fn a_server_that_does_not_read_markup_gets_the_body_as_it_is() {
    let bus = PrivateBus::start();
    let (_service, calls, _questions) =
        bus.serve_counting_questions(Behavior::default(), Some(SHOWS_TEXT));
    poster(&bus, METHOD_TIMEOUT)
        .post(&notice(GIVEN, Vec::new()), None)
        .expect("posted");
    assert_eq!(bodies(&calls), vec![GIVEN]);
    assert_eq!(calls.lock().expect("not poisoned")[0].summary, TITLE);
}

/// XML holds no control character but the tab and the line breaks,
/// and Plasma 6.8.4 cuts a body off at the first one it cannot read.
#[test]
fn characters_that_markup_cannot_hold_are_left_out() {
    let bus = PrivateBus::start();
    let (_service, calls, _questions) =
        bus.serve_counting_questions(Behavior::default(), Some(READS_MARKUP));
    let body = "\u{1b}[31mred\u{1b}[0m bell\u{7} form\u{c} \u{fffe}\u{ffff}end\ttab\r\nnext é🎵";
    poster(&bus, METHOD_TIMEOUT)
        .post(&notice(body, Vec::new()), None)
        .expect("posted");
    assert_eq!(
        bodies(&calls),
        vec!["[31mred[0m bell form end\ttab\r\nnext é🎵"]
    );
}

/// A body that reads the same either way is sent without a question to the server.
#[test]
fn a_body_without_markup_characters_asks_the_server_nothing() {
    let bus = PrivateBus::start();
    let (_service, calls, questions) =
        bus.serve_counting_questions(Behavior::default(), Some(READS_MARKUP));
    poster(&bus, METHOD_TIMEOUT)
        .post(
            &notice("A text.\nIts second line, \"quoted\".", Vec::new()),
            None,
        )
        .expect("posted");
    assert_eq!(
        bodies(&calls),
        vec!["A text.\nIts second line, \"quoted\"."]
    );
    assert_eq!(questions.load(Ordering::SeqCst), 0);
}

/// Buttons and the body both need the answer,
/// for every notification;
/// a connection that was dropped after a failure is asked anew.
#[test]
fn the_server_is_asked_once_for_each_connection() {
    let bus = PrivateBus::start();
    let refuses_the_first = Behavior {
        delay: Duration::ZERO,
        refuse_first: 1,
    };
    let (_service, calls, questions) =
        bus.serve_counting_questions(refuses_the_first, Some(READS_MARKUP));
    let mut line = poster(&bus, METHOD_TIMEOUT);
    let button = Button {
        key: "open".to_string(),
        label: "Open".to_string(),
    };
    let with_button = notice("<file>", vec![button]);
    let pressed = || return Some(on_press(|_key: &str| {}));
    assert!(line.post(&with_button, pressed()).is_err());
    assert_eq!(questions.load(Ordering::SeqCst), 1);
    line.post(&with_button, pressed())
        .expect("posted on a new connection");
    let mut shown = line.post(&with_button, pressed()).expect("posted");
    line.replace(&mut shown, &notice("a & b", Vec::new()))
        .expect("replaced");
    assert_eq!(questions.load(Ordering::SeqCst), 2);
    assert_eq!(
        bodies(&calls),
        vec!["&lt;file&gt;", "&lt;file&gt;", "a &amp; b"]
    );
    assert_eq!(
        calls.lock().expect("not poisoned")[0].actions,
        vec!["open", "Open"]
    );
}

/// A server that never answers the question is taken to read no markup:
/// it gets the text,
/// and it is not waited for again.
#[test]
fn a_server_that_does_not_answer_the_question_still_gets_the_text() {
    let bus = PrivateBus::start();
    let (_service, calls, questions) = bus.serve_counting_questions(Behavior::default(), None);
    let mut line = poster(&bus, Duration::from_secs(1));
    line.post(&notice("<file>", Vec::new()), None)
        .expect("posted");
    line.post(&notice("a & b", Vec::new()), None)
        .expect("posted");
    assert_eq!(bodies(&calls), vec!["<file>", "a & b"]);
    assert_eq!(questions.load(Ordering::SeqCst), 1);
}

/// Without a job server the progress is a notification,
/// and a failed job says why in one more:
/// all of them go over one connection.
#[test]
fn a_progress_notification_and_its_failure_are_encoded_for_a_server_that_reads_markup() {
    let bus = PrivateBus::start();
    let (_service, calls, questions) =
        bus.serve_counting_questions(Behavior::default(), Some(READS_MARKUP));
    let client = bus.connect(METHOD_TIMEOUT).expect("the client connects");
    let look = ProgressLook {
        identity: identity(),
        title: TITLE.to_string(),
        pause: None,
    };
    let view = |percent: u32, text: &str| {
        return ProgressView {
            percent,
            text: text.to_string(),
            paused: false,
        };
    };
    let mut indicator =
        ProgressNotification::on_bus(look, Box::new(move || return Ok(client)), |_signal| {
            return true;
        });
    indicator
        .open(&view(10, "copying <a> & <b>"))
        .expect("opened");
    indicator
        .update(&view(20, "copying c -> d"))
        .expect("updated");
    indicator
        .close(&ProgressEnd::Failed("no <file> & no folder".to_string()))
        .expect("closed");
    assert_eq!(
        bodies(&calls),
        vec![
            "copying &lt;a&gt; &amp; &lt;b&gt;",
            "copying c -&gt; d",
            "no &lt;file&gt; &amp; no folder",
        ]
    );
    let titles: Vec<String> = calls
        .lock()
        .expect("not poisoned")
        .iter()
        .map(|call| return call.summary.clone())
        .collect();
    assert_eq!(titles, vec![TITLE, TITLE, TITLE]);
    assert_eq!(questions.load(Ordering::SeqCst), 1);
}
