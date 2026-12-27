//! Tests of what the texts of a job view look like on the bus,
//! on a private bus with a stand-in for a job server:
//! Plasma's gets the two texts it reads as markup encoded and the title as it is,
//! any other job server gets all three as they are.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc;
use std::time::Instant;

use futures_util::StreamExt;
use zbus::{
    OwnedObjectPath,
    OwnedVariant,
};

use crate::linux::dbus_step_bound::{
    DBUS_STEP_BOUND,
    connect,
};
use crate::linux::freedesktop::KUISERVER;
use crate::linux::private_bus::PrivateBus;
use crate::linux::progress::ProgressNotification;
use crate::linux::progress_messages::JOB_ERROR_USER;
use crate::linux::recording_job_server::{
    Handed,
    SaysItIs,
    serve_jobs,
};
use crate::time_limits_for_tests::A_HANG;
use crate::what_every_system_shares::notice::AppIdentity;
use crate::what_every_system_shares::progress_view::{
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// A job server that counts how often it is asked who it is and never answers that.
struct CountingJobServer {
    /// The stand-in's connection,
    /// kept so that the name stays taken.
    _connection: zbus::Connection,
    /// The messages the job server was handed.
    handed: mpsc::Receiver<Handed>,
    /// How often `GetServerInformation` arrived.
    asked: Arc<AtomicUsize>,
}

/// Starts a job server on `bus` that counts `GetServerInformation` and never answers it.
fn serve_counting_job_server(bus: &PrivateBus) -> CountingJobServer {
    let connection = connect(
        zbus::connection::Builder::address(bus.address.as_str()).name(KUISERVER),
        A_HANG,
    )
    .expect("the counting job server starts");
    let incoming = zbus::MessageStream::from(&connection);
    let serving = connection.clone();
    let (sender, handed) = mpsc::channel();
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    std::thread::spawn(move || {
        zbus::block_on(async move {
            let mut messages = incoming;
            while let Some(Ok(message)) = messages.next().await {
                let header = message.header();
                let Some(member) = header.member() else {
                    continue;
                };
                match member.as_str() {
                    "GetServerInformation" => {
                        counted.fetch_add(1, Ordering::SeqCst);
                    }
                    "requestView" => {
                        let (desktop_entry, _capabilities, hints): (
                            String,
                            i32,
                            HashMap<String, OwnedVariant>,
                        ) = message.body().deserialize().expect("a requestView body");
                        let hint = |name: &str| {
                            return hints
                                .get(name)
                                .and_then(|value| return String::try_from(value.clone()).ok());
                        };
                        let _ = sender.send(Handed::Requested {
                            desktop_entry,
                            name: hint("application-display-name"),
                            icon: hint("application-icon-name"),
                        });
                        let view = OwnedObjectPath::try_from(
                            "/org/kde/notificationmanager/jobs/JobView_1",
                        )
                        .expect("a valid object path");
                        let _ = serving.reply(&header, &(view,)).await;
                    }
                    "update" => {
                        let properties: HashMap<String, OwnedVariant> =
                            message.body().deserialize().expect("an update body");
                        let text = |name: &str| {
                            return properties
                                .get(name)
                                .and_then(|value| return String::try_from(value.clone()).ok());
                        };
                        let _ = sender.send(Handed::Update {
                            title: text("title"),
                            count: text("infoMessage").expect("an update carries the count"),
                        });
                    }
                    "terminate" => {
                        let (code, reason, _hints): (u32, String, HashMap<String, OwnedVariant>) =
                            message.body().deserialize().expect("a terminate body");
                        let _ = sender.send(Handed::Terminate {
                            code,
                            reason,
                        });
                    }
                    _ => {}
                }
            }
        });
    });
    return CountingJobServer {
        _connection: connection,
        handed,
        asked,
    };
}

/// A title with the characters markup gives a meaning.
const TITLE_WITH: &str = "R&D: <file> is > 1 GiB";
/// A title without them.
const TITLE_WITHOUT: &str = "Copying \"files\"";
/// A count with them,
/// and with a text that already looks encoded.
const COUNT_WITH: &str = "3 of 5: Vec<u8> -> a & b, &lt; stays";
/// `COUNT_WITH` as Plasma has to get it.
const COUNT_ENCODED: &str = "3 of 5: Vec&lt;u8&gt; -&gt; a &amp; b, &amp;lt; stays";
/// A count without them.
const COUNT_WITHOUT: &str = "412 of 1,218 'files'";
/// Why a job failed,
/// with them.
const REASON_WITH: &str = "no <file> & no folder\ncp a > b";
/// `REASON_WITH` as Plasma has to get it.
const REASON_ENCODED: &str = "no &lt;file&gt; &amp; no folder\ncp a &gt; b";
/// Why a job failed,
/// without them.
const REASON_WITHOUT: &str = "The disk is unreadable.\nTry \"another\".";

/// The texts a job view was handed over one job that failed.
#[derive(Debug, PartialEq)]
struct Texts {
    /// The title,
    /// which the first update carries.
    title: String,
    /// The count of the first update and of the second.
    counts: [String; 2],
    /// Why the job failed.
    reason: String,
}

/// The texts as they are expected,
/// with one count for both updates.
fn texts(
    title: &str,
    count: &str,
    reason: &str,
) -> Texts {
    return Texts {
        title: title.to_string(),
        counts: [count.to_string(), count.to_string()],
        reason: reason.to_string(),
    };
}

/// An indicator on the private bus for a job with this title.
fn indicator(
    bus: &PrivateBus,
    title: &str,
) -> ProgressNotification {
    let client = bus.connect(A_HANG).expect("the client connects");
    let look = ProgressLook {
        identity: AppIdentity {
            bundle_identifier: "org.example.app".to_string(),
            windows_app_user_model_id: "Example.App".to_string(),
            icon_file: None,
            desktop_entry: "org.example.app".to_string(),
            app_name: "Example".to_string(),
            app_icon: "example-icon".to_string(),
        },
        title: title.to_string(),
        pause: None,
    };
    return ProgressNotification::on_bus(look, Box::new(move || return Ok(client)), |_signal| {
        return true;
    });
}

/// The view of a running job with this count.
fn view(
    percent: u32,
    count: &str,
) -> ProgressView {
    return ProgressView {
        percent,
        text: count.to_string(),
        paused: false,
    };
}

/// The texts of the job's three messages after its request:
/// the first update,
/// the second and the end.
fn read_texts(handed: &mpsc::Receiver<Handed>) -> Texts {
    let next = || {
        return handed
            .recv_timeout(A_HANG)
            .expect("the job view is handed a message");
    };
    let Handed::Requested {
        ..
    } = next()
    else {
        panic!("the job view is requested before it is handed a text");
    };
    let Handed::Update {
        title: Some(title),
        count: first,
    } = next()
    else {
        panic!("the first message is an update with the title");
    };
    let Handed::Update {
        title: None,
        count: second,
    } = next()
    else {
        panic!("the second message is an update without a title");
    };
    let Handed::Terminate {
        code: JOB_ERROR_USER,
        reason,
    } = next()
    else {
        panic!("the third message ends the job as a failure");
    };
    return Texts {
        title,
        counts: [first, second],
        reason,
    };
}

/// Runs one job that fails against the job server of this bus,
/// and gives the texts its job view was handed.
fn run_a_job(
    bus: &PrivateBus,
    handed: &mpsc::Receiver<Handed>,
    title: &str,
    count: &str,
    reason: &str,
) -> Texts {
    let mut shown = indicator(bus, title);
    shown.open(&view(10, count)).expect("opened");
    shown.update(&view(20, count)).expect("updated");
    shown
        .close(&ProgressEnd::Failed(reason.to_string()))
        .expect("closed");
    return read_texts(handed);
}

/// What the job view of a job server that says `says` is handed.
fn job_of(
    says: SaysItIs,
    title: &str,
    count: &str,
    reason: &str,
) -> Texts {
    let bus = PrivateBus::start();
    // The stand-in lasts as long as its connection is kept.
    let (_server, handed) = serve_jobs(&bus, says);
    return run_a_job(&bus, &handed, title, count, reason);
}

/// Plasma sends the progress of a job that names a desktop entry to that app's taskbar button,
/// in turn with what the app shows there itself.
#[test]
fn a_job_names_the_app_in_its_hints_and_no_desktop_entry() {
    let bus = PrivateBus::start();
    let (_server, handed) = serve_jobs(&bus, SaysItIs::Plasma);
    let mut shown = indicator(&bus, TITLE_WITHOUT);
    shown.open(&view(10, COUNT_WITHOUT)).expect("opened");
    let first = handed
        .recv_timeout(A_HANG)
        .expect("the job view is requested");
    let Handed::Requested {
        desktop_entry,
        name,
        icon,
    } = first
    else {
        panic!("the first message is the request, not {first:?}");
    };
    assert_eq!(desktop_entry, "", "the taskbar button stays the app's own");
    assert_eq!(name.as_deref(), Some("Example"));
    assert_eq!(icon.as_deref(), Some("example-icon"));
}

#[test]
fn plasmas_job_view_gets_a_title_with_markup_characters_as_it_is() {
    let job = job_of(SaysItIs::Plasma, TITLE_WITH, COUNT_WITHOUT, REASON_WITHOUT);
    assert_eq!(job.title, TITLE_WITH);
}

#[test]
fn plasmas_job_view_gets_a_title_without_markup_characters_as_it_is() {
    let job = job_of(SaysItIs::Plasma, TITLE_WITHOUT, COUNT_WITH, REASON_WITH);
    assert_eq!(job.title, TITLE_WITHOUT);
}

#[test]
fn plasmas_job_view_gets_a_count_with_markup_characters_encoded() {
    let job = job_of(SaysItIs::Plasma, TITLE_WITHOUT, COUNT_WITH, REASON_WITHOUT);
    assert_eq!(job.counts, [COUNT_ENCODED, COUNT_ENCODED]);
}

#[test]
fn plasmas_job_view_gets_a_count_without_markup_characters_as_it_is() {
    let job = job_of(SaysItIs::Plasma, TITLE_WITH, COUNT_WITHOUT, REASON_WITH);
    assert_eq!(job.counts, [COUNT_WITHOUT, COUNT_WITHOUT]);
}

#[test]
fn plasmas_job_view_gets_why_a_job_failed_with_markup_characters_encoded() {
    let job = job_of(SaysItIs::Plasma, TITLE_WITHOUT, COUNT_WITHOUT, REASON_WITH);
    assert_eq!(job.reason, REASON_ENCODED);
}

#[test]
fn plasmas_job_view_gets_why_a_job_failed_without_markup_characters_as_it_is() {
    let job = job_of(SaysItIs::Plasma, TITLE_WITH, COUNT_WITH, REASON_WITHOUT);
    assert_eq!(job.reason, REASON_WITHOUT);
}

/// The answer of the notification server says nothing about the job server,
/// which here is another program beside Plasma's notification server.
#[test]
fn a_job_server_that_says_it_is_another_program_gets_every_text_as_it_is() {
    let bus = PrivateBus::start();
    let (_notifications, _calls, _arrivals) = bus.serve_as_plasma(PathBuf::from("unused"));
    let (_server, handed) = serve_jobs(&bus, SaysItIs::AnotherProgram);
    let job = run_a_job(&bus, &handed, TITLE_WITH, COUNT_WITH, REASON_WITH);
    assert_eq!(job, texts(TITLE_WITH, COUNT_WITH, REASON_WITH));
}

#[test]
fn a_job_server_that_serves_no_object_to_ask_gets_every_text_as_it_is() {
    let job = job_of(SaysItIs::NoSuchObject, TITLE_WITH, COUNT_WITH, REASON_WITH);
    assert_eq!(job, texts(TITLE_WITH, COUNT_WITH, REASON_WITH));
}

/// The opening waits one bus step for the answer,
/// and nothing after it asks again.
#[test]
fn a_job_server_that_never_says_who_it_is_gets_every_text_as_it_is_after_one_step() {
    let bus = PrivateBus::start();
    // The counting stand-in is the case where the job server never says who it is.
    let _ = SaysItIs::Nothing;
    let server = serve_counting_job_server(&bus);
    let mut shown = indicator(&bus, TITLE_WITH);
    let opening = Instant::now();
    shown.open(&view(10, COUNT_WITH)).expect("opened");
    let waited = opening.elapsed();
    assert!(waited >= DBUS_STEP_BOUND, "the opening took {waited:?}");
    assert_eq!(
        server.asked.load(Ordering::SeqCst),
        1,
        "the opening asks the job server who it is once"
    );
    shown.update(&view(20, COUNT_WITH)).expect("updated");
    shown
        .close(&ProgressEnd::Failed(REASON_WITH.to_string()))
        .expect("closed");
    assert_eq!(
        server.asked.load(Ordering::SeqCst),
        1,
        "no step after the opening asks who the job server is"
    );
    assert_eq!(
        read_texts(&server.handed),
        texts(TITLE_WITH, COUNT_WITH, REASON_WITH)
    );
}
