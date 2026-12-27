//! A stand-in for a job server on a private bus,
//! for tests only:
//! it owns the job server's name,
//! grants one job view,
//! hands the test who asked for it and the texts of each `update` and `terminate`,
//! and answers,
//! or does not,
//! who it is.

/// Imports the map type a job view's properties arrive in.
use std::collections::HashMap;
/// Imports the channel that carries the texts to the test.
use std::sync::mpsc;
/// Imports the shared counter and its ordering for questions about who the server is.
use std::sync::{
    Arc,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// Imports the stream extension that reads messages one at a time.
use futures_util::StreamExt;
/// Imports the connection,
/// message,
/// stream,
/// object path and variant types of the D-Bus client.
use zbus::{
    Connection,
    Message,
    MessageStream,
    OwnedObjectPath,
    OwnedVariant,
};

/// Imports the bounded connect.
use crate::linux::dbus_step_bound::{
    DBUS_STEP_BOUND,
    connect,
};
/// Imports the job server's bus name.
use crate::linux::freedesktop::KUISERVER;
/// Imports the private bus the stand-in is served on.
use crate::linux::private_bus::PrivateBus;
/// Imports what a service says of itself,
/// as Plasma or as another program.
use crate::linux::recording_desktop::server_information;

/// What the stand-in does when it is asked who it is.
#[derive(Clone, Copy, Debug)]
pub(super) enum SaysItIs {
    /// It answers Plasma's name and vendor.
    Plasma,
    /// It answers another program's.
    AnotherProgram,
    /// It answers with an error,
    /// as a program that serves no object there.
    NoSuchObject,
    /// It never answers.
    Nothing,
}

/// One message the test is handed:
/// the request for the job view,
/// or one that carried texts to it.
#[derive(Debug)]
pub(super) enum Handed {
    /// A `requestView`.
    Requested {
        /// The desktop entry the job names.
        desktop_entry: String,
        /// The `application-display-name` hint.
        name: Option<String>,
        /// The `application-icon-name` hint.
        icon: Option<String>,
    },
    /// An `update`.
    Update {
        /// The `title` property,
        /// when the update carried one.
        title: Option<String>,
        /// The `infoMessage` property.
        count: String,
    },
    /// A `terminate`.
    Terminate {
        /// The error code.
        code: u32,
        /// The error message.
        reason: String,
    },
}

/// Starts the stand-in on `bus`.
/// The test keeps the connection for as long as it needs the stand-in,
/// and receives what the job view was handed,
/// in the order it arrived,
/// and how often the server was asked who it is.
pub(super) fn serve_jobs(
    bus: &PrivateBus,
    says: SaysItIs,
) -> (Connection, mpsc::Receiver<Handed>, Arc<AtomicUsize>) {
    let connection = connect(
        zbus::connection::Builder::address(bus.address.as_str()).name(KUISERVER),
        DBUS_STEP_BOUND,
    )
    .expect("the stand-in job server starts");
    // Made before the thread starts: a call that arrives before an iterator exists is never delivered to it.
    let incoming = MessageStream::from(&connection);
    let serving = connection.clone();
    let (sender, receiver) = mpsc::channel();
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    std::thread::spawn(move || {
        zbus::block_on(answer_calls(serving, incoming, says, sender, counted));
    });
    return (connection, receiver, asked);
}

/// Answers calls until the bus goes away.
async fn answer_calls(
    connection: Connection,
    mut incoming: MessageStream,
    says: SaysItIs,
    sender: mpsc::Sender<Handed>,
    asked: Arc<AtomicUsize>,
) {
    while let Some(received) = incoming.next().await {
        let Ok(message) = received else {
            return;
        };
        if let Err(error) = answer(&connection, &message, says, &sender, &asked).await {
            tracing::debug!(%error, "the stand-in job server stopped");
            return;
        }
    }
    tracing::debug!("the stand-in job server stopped reading its connection");
}

/// Answers one message,
/// when it is a call the stand-in takes;
/// counts every question about who the server is.
async fn answer(
    connection: &Connection,
    message: &Message,
    says: SaysItIs,
    sender: &mpsc::Sender<Handed>,
    asked: &AtomicUsize,
) -> zbus::Result<()> {
    let header = message.header();
    let Some(member) = header.member() else {
        return Ok(());
    };
    match member.as_str() {
        "requestView" => {
            let (desktop_entry, _capabilities, hints): (
                String,
                i32,
                HashMap<String, OwnedVariant>,
            ) = message.body().deserialize()?;
            let hint = |name: &str| {
                return hints
                    .get(name)
                    .and_then(|value| return String::try_from(value.clone()).ok());
            };
            let requested = Handed::Requested {
                desktop_entry,
                name: hint("application-display-name"),
                icon: hint("application-icon-name"),
            };
            if sender.send(requested).is_err() {
                tracing::debug!("no test takes the request");
            }
            let view = OwnedObjectPath::try_from("/org/kde/notificationmanager/jobs/JobView_1")
                .expect("a valid object path");
            return connection.reply(&header, &(view,)).await;
        }
        "update" => {
            let properties: HashMap<String, OwnedVariant> = message.body().deserialize()?;
            let text = |name: &str| {
                return properties
                    .get(name)
                    .and_then(|value| return String::try_from(value.clone()).ok());
            };
            let update = Handed::Update {
                title: text("title"),
                count: text("infoMessage").expect("an update carries the count"),
            };
            // A test that stopped listening loses nothing.
            if sender.send(update).is_err() {
                tracing::debug!("no test takes the update");
            }
        }
        "terminate" => {
            let (code, reason, _hints): (u32, String, HashMap<String, OwnedVariant>) =
                message.body().deserialize()?;
            if sender
                .send(Handed::Terminate {
                    code,
                    reason,
                })
                .is_err()
            {
                tracing::debug!("no test takes the end");
            }
        }
        "GetServerInformation" => {
            asked.fetch_add(1, Ordering::SeqCst);
            match says {
                SaysItIs::Plasma => {
                    return connection.reply(&header, &server_information(true)).await;
                }
                SaysItIs::AnotherProgram => {
                    return connection.reply(&header, &server_information(false)).await;
                }
                SaysItIs::NoSuchObject => {
                    return connection
                        .reply_error(
                            &header,
                            "org.freedesktop.DBus.Error.UnknownObject",
                            &("no such object",),
                        )
                        .await;
                }
                SaysItIs::Nothing => {}
            }
        }
        _ => {}
    }
    return Ok(());
}
