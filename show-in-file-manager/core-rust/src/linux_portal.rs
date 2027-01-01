//! The desktop portal's OpenDirectory call used inside a Flatpak sandbox.
//!
//! What:
//!     `open_directory_through_portal` asks `org.freedesktop.portal.OpenURI.OpenDirectory`
//!     for `path`'s folder with `path` selected and waits for the request's Response signal.
//! Why:
//!     inside a Flatpak the sandbox cannot call FileManager1 itself;
//!     the portal makes that call on the host with the activation token.

/// Imports the map of options and responses.
use std::collections::HashMap;
/// Imports the file type the portal takes a descriptor from.
use std::fs::File;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports the counter that names each portal request.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Imports the wall clock that makes a handle token less guessable.
use std::time::SystemTime;

/// Imports the stream extension that reads one signal at a time.
use futures_util::StreamExt;
/// Imports the bus connection,
/// its match rule,
/// its message stream and message type.
use zbus::{
    Connection,
    MatchRule,
    Message,
    MessageStream,
};
/// Imports the portal's request path and dictionary value types.
use zbus::{
    OwnedObjectPath,
    OwnedVariant,
    Variant,
};

/// Imports the failure the caller decides the fallback from.
use super::StepFailure;
/// Imports the bound and the bounded bus step.
use super::bus_step::{
    Bound,
    StepError,
    bounded,
    connect,
};

/// The bus name of the desktop portal.
const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";
/// The object path of the desktop portal.
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
/// The interface name of the portal's OpenURI interface.
const OPEN_URI_INTERFACE: &str = "org.freedesktop.portal.OpenURI";
/// The interface name of a portal request object.
const REQUEST_INTERFACE: &str = "org.freedesktop.portal.Request";

/// What:
///     `portal_file_of` opens `path` as the descriptor the portal takes.
/// Why:
///     the portal resolves the descriptor to the host path,
///     and an unreadable file is an error answer rather than a timeout.
fn portal_file_of(path: &Path) -> Result<File, StepFailure> {
    return match File::open(path) {
        Ok(file) => Ok(file),
        Err(error) => Err(StepFailure::Refused(format!("{}: {error}", path.display()))),
    };
}

/// What:
///     `signal_names_request` tells a Response signal of `handle` from any other signal.
/// Why:
///     the match rule receives every portal Response,
///     and only this request's answer decides the call.
fn signal_names_request(
    message: &Message,
    handle: &OwnedObjectPath,
) -> bool {
    let path_matches: bool = match message.header().path() {
        Some(signal_path) => signal_path.as_str() == handle.as_str(),
        None => false,
    };
    return path_matches;
}

/// What:
///     `open_directory_through_portal` asks the desktop portal to open `path`'s folder with `path` selected,
///     and answers `Ok` only when the portal reports success.
/// Why:
///     inside a Flatpak the sandbox cannot call FileManager1 itself;
///     the portal makes that call on the host with the activation token.
pub(super) fn open_directory_through_portal(
    path: &Path,
    activation_token: Option<&str>,
    bus: Option<&str>,
    bound: &Bound,
) -> Result<(), StepFailure> {
    let file: File = portal_file_of(path)?;
    let handle_token: String = next_handle_token();
    let method_timeout = bound.method_timeout();
    let outcome: Result<(), StepError> = bounded(bound, async move {
        let connection: Connection = connect(bus, method_timeout).await?;
        let rule = MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface(REQUEST_INTERFACE)
            .member("Response")
            .build()?;
        let mut responses: MessageStream =
            MessageStream::for_match_rule(rule, &connection, None).await?;
        let mut options: HashMap<&str, Variant<'_>> = HashMap::new();
        options.insert("handle_token", Variant::from(handle_token.as_str()));
        if let Some(token) = activation_token {
            options.insert("activation_token", Variant::from(token));
        }
        let reply = connection
            .call_method(
                Some(PORTAL_NAME),
                PORTAL_PATH,
                Some(OPEN_URI_INTERFACE),
                "OpenDirectory",
                &("", zbus::Fd::from(&file), options),
            )
            .await?;
        let handle: OwnedObjectPath = reply.body().deserialize()?;
        while let Some(received) = responses.next().await {
            let message = received?;
            if !signal_names_request(&message, &handle) {
                continue;
            }
            let (response, _results): (u32, HashMap<String, OwnedVariant>) =
                message.body().deserialize()?;
            if response == 0 {
                return Ok(());
            }
            return Err(zbus::Error::Failure(format!(
                "the portal answered response {response}"
            )));
        }
        return Err(zbus::Error::Failure(
            "the portal's response stream ended without an answer".to_string(),
        ));
    });
    return match outcome {
        Ok(()) => Ok(()),
        Err(error) => Err(error.into_failure(bound)),
    };
}

/// What:
///     `next_handle_token` answers a fresh token for a portal request.
/// Why:
///     the portal's Request documentation asks for a unique,
///     not guessable handle token.
fn next_handle_token() -> String {
    /// What:
    ///     `NEXT` is the counter that keeps two requests' tokens apart.
    /// Why:
    ///     the wall clock alone can give the same reading twice in one process.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let counter: u64 = NEXT.fetch_add(1, Ordering::SeqCst);
    let nanos: u128 = match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_) => 0,
    };
    return format!(
        "monochromatic_show_{}_{}_{}",
        std::process::id(),
        counter,
        nanos
    );
}
