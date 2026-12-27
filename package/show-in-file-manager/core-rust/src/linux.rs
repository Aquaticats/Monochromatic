//! Linux:
//! the file manager's own selection call,
//! or the portal inside a Flatpak,
//! and the folder alone where neither answers.
//!
//! Outside a Flatpak the crate calls `org.freedesktop.FileManager1.ShowItems` on the session bus.
//! Inside one the sandbox may not call that name,
//! so it asks `org.freedesktop.portal.OpenURI.OpenDirectory` with the file's descriptor and
//! the activation token;
//! xdg-desktop-portal calls the host's `FileManager1.ShowItems` with the host path and falls
//! back to opening the folder when that service is absent.
//! Where the call fails
//! or is missing,
//! `xdg-open` opens the folder as it did before,
//! and the answer says only the folder was opened.
//! A call that times out opens nothing more and answers that the file manager did not answer.

/// Imports the map of options and responses.
/// What:
///     `HashMap` is an unordered map from keys to values.
/// Why:
///     the portal's options and each Response signal's results are variant dictionaries.
use std::collections::HashMap;
/// Imports the file type.
/// What:
///     `File` is an open file;
///     it closes when the value is dropped.
/// Why:
///     the portal takes an open descriptor to the file whose folder it is to show.
use std::fs::File;
/// Imports the borrowed path type.
/// What:
///     `Path` is a borrowed file path.
/// Why:
///     the caller lends the file's path.
use std::path::Path;
/// Imports the process types of the folder opener and the channel its waiter answers on.
use std::process::{
    Child,
    Command,
};
/// Imports the shared owner of the folder opener.
/// What:
///     `Arc` counts owners of one value across threads.
/// Why:
///     the test's stand-in and the production call both keep a folder opener.
use std::sync::Arc;
/// Imports the channel that receives an opener's exit status.
use std::sync::mpsc;
/// Imports the process id and counter that name a portal request.
/// What:
///     `AtomicU64` is a whole number two threads change without taking turns.
/// Why:
///     every portal request needs its own handle token.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Imports the length of time.
/// What:
///     `Duration` is a span of time.
/// Why:
///     every bus step is bounded.
use std::time::Duration;
/// Imports the clock that makes a token less guessable.
/// What:
///     `SystemTime` is the system's wall clock.
/// Why:
///     the portal asks for a unique,
/// not guessable handle token.
use std::time::SystemTime;

/// Imports the stream extension that reads one signal at a time.
use futures_util::StreamExt;
/// Imports the bus connection,
/// its builder and its stream type.
use zbus::{
    Connection,
    MatchRule,
    MessageStream,
};
/// Imports the portal's and the request's object path and dictionary value types.
use zbus::{
    OwnedObjectPath,
    OwnedVariant,
    Variant,
};
/// Imports the shared runtime that bounds every bus step.
use zruntime::SharedRuntime;

/// Imports the answer types.
use crate::{
    Answer,
    ShowError,
    Shown,
};

/// The longest one bus step may take.
/// Why:
///     a bus that stops answering must not hold the worker thread longer,
///     and starting a file manager from a slow drive takes longer than the player's other bus steps' three seconds.
///     Twenty-five seconds is D-Bus's own default call timeout (the D-Bus specification's message timeout).
///     When it runs out nothing else opens and the answer says the file manager did not answer.
pub const STEP_BOUND: Duration = Duration::from_secs(25);

/// How long `xdg-open` may stay in the foreground before the folder counts as opened.
/// Why:
///     some desktops' `xdg-open` stays in the foreground until the opened folder's window closes.
///     Written by Claude:
/// two seconds,
/// no workload measurement;
///     on desktops whose `xdg-open` returns it exits in milliseconds,
///     and the bound only spares the person a message that waits for a foreground opener.
const XDG_OPEN_FOREGROUND_BOUND: Duration = Duration::from_secs(2);

/// The bus name of the freedesktop file manager interface.
const FILE_MANAGER_NAME: &str = "org.freedesktop.FileManager1";
/// The object path of the freedesktop file manager interface.
const FILE_MANAGER_PATH: &str = "/org/freedesktop/FileManager1";
/// The interface name of the freedesktop file manager.
const FILE_MANAGER_INTERFACE: &str = "org.freedesktop.FileManager1";
/// The bus name of the desktop portal.
const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";
/// The object path of the desktop portal.
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
/// The interface name of the portal's OpenURI interface.
const OPEN_URI_INTERFACE: &str = "org.freedesktop.portal.OpenURI";
/// The interface name of a portal request object.
const REQUEST_INTERFACE: &str = "org.freedesktop.portal.Request";

/// What:
///     `Surroundings` is where one call reaches the session:
///     the bus address,
///     whether this program runs inside a Flatpak,
///     how a folder is opened alone,
///     and the bound on each bus step.
/// Why:
///     the program uses the real ones;
///     the tests give a private bus and a recording stand-in.
pub(crate) struct Surroundings {
    /// The session bus address,
    /// or `None` for the program's own session bus.
    pub(crate) bus: Option<String>,
    /// Whether the Flatpak sandbox hides `org.freedesktop.FileManager1`.
    pub(crate) in_flatpak: bool,
    /// Opens a folder with no file selected,
    /// giving the activation token to the folder opener.
    pub(crate) open_folder: Arc<dyn Fn(&Path, Option<&str>) -> Result<(), String> + Send + Sync>,
    /// The longest one bus step may take.
    pub(crate) bound: Duration,
}

/// The real surroundings of this program.
impl Surroundings {
    /// What:
    ///     `of_this_session` builds the surroundings the program uses.
    /// Why:
    ///     only `/.flatpak-info` says whether a Flatpak sandbox is around this program.
    pub(crate) fn of_this_session() -> Self {
        return Self {
            bus: None,
            in_flatpak: Path::new("/.flatpak-info").exists(),
            open_folder: Arc::new(open_with_xdg_open),
            bound: STEP_BOUND,
        };
    }
}

/// Opens a folder with `xdg-open`,
/// as the player did before,
/// and checks its exit status.
fn open_with_xdg_open(
    folder: &Path,
    activation_token: Option<&str>,
) -> Result<(), String> {
    return open_with_program("xdg-open", folder, activation_token);
}

/// What:
///     `open_with_program` starts `program` on `folder` with the activation token as
///     `XDG_ACTIVATION_TOKEN`,
///     waits for it to end,
///     and answers from its exit status.
/// Why:
///     an opener that stays in the foreground on some desktops is answered as opened after
///     `XDG_OPEN_FOREGROUND_BOUND`,
///     and its waiting thread goes on waiting only to clear the dead process away.
fn open_with_program(
    program: &str,
    folder: &Path,
    activation_token: Option<&str>,
) -> Result<(), String> {
    let mut command: Command = Command::new(program);
    command.arg(folder);
    if let Some(token) = activation_token {
        command.env("XDG_ACTIVATION_TOKEN", token);
    }
    let child: Child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return Err(format!("{program}: {error}")),
    };
    return wait_for_open_program(child, program, XDG_OPEN_FOREGROUND_BOUND);
}

/// What:
///     `wait_for_open_program` waits up to `bound` for `child` to end,
///     answers from its exit status,
///     and leaves the process to a thread that goes on waiting when it still runs.
/// Why:
///     every started program must be waited for,
///     and a failed opener must not count as opened.
fn wait_for_open_program(
    child: Child,
    program: &str,
    bound: Duration,
) -> Result<(), String> {
    let (exit_tx, exit_rx) = mpsc::channel();
    let waiter = std::thread::Builder::new()
        .name(format!("{program}-wait"))
        .spawn(move || {
            let mut opener = child;
            let _ = exit_tx.send(opener.wait());
        });
    if let Err(error) = waiter {
        return Err(format!("{program}: no thread could wait for it: {error}"));
    }
    return match exit_rx.recv_timeout(bound) {
        Ok(Ok(status)) => {
            if status.success() {
                Ok(())
            } else {
                Err(format!("{program} exited with {status}"))
            }
        }
        Ok(Err(error)) => Err(format!("{program}: {error}")),
        Err(mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err(format!("{program}: its waiter ended without a status"))
        }
    };
}

/// Why one selection call did not open the file selected.
enum StepFailure {
    /// The time ran out before the file manager answered;
    /// nothing else may open.
    NoAnswer(String),
    /// The bus or the service answered with an error;
    /// the folder alone may still open.
    Refused(String),
}

/// What:
///     `show` opens `path`'s folder with `path` selected where the system lets it.
/// Why:
///     the public call runs this on its worker thread.
pub(crate) fn show(
    path: &Path,
    activation_token: Option<&str>,
) -> Answer {
    let surroundings = Surroundings::of_this_session();
    return show_in_surroundings(path, activation_token, &surroundings);
}

/// What:
///     `show_in_surroundings` is `show` with the session and folder opener named.
/// Why:
///     the tests play FileManager1 and the portal on a private bus and must not start a file manager.
pub(crate) fn show_in_surroundings(
    path: &Path,
    activation_token: Option<&str>,
    surroundings: &Surroundings,
) -> Answer {
    let Some(parent) = path.parent() else {
        return Err(ShowError::NoFolder(path.to_path_buf()));
    };
    let failure: Option<StepFailure> = if surroundings.in_flatpak {
        open_directory_through_portal(path, activation_token, surroundings).err()
    } else {
        announce_selected_item(path, activation_token, surroundings).err()
    };
    match failure {
        None => return Ok(Shown::Selected),
        Some(StepFailure::NoAnswer(detail)) => return Err(ShowError::NoAnswer(detail)),
        Some(StepFailure::Refused(reason)) => {
            tracing::debug!(%reason, "the selection call failed; opening the folder instead");
        }
    }
    return match (surroundings.open_folder)(parent, activation_token) {
        Ok(()) => Ok(Shown::FolderOpened),
        Err(detail) => Err(ShowError::CouldNotStart(detail)),
    };
}

/// What:
///     `announce_selected_item` calls `org.freedesktop.FileManager1.ShowItems`
///     with the file as a `file:` address and the activation token as its startup id.
/// Why:
///     this is the usual selection call of Linux file managers outside the sandbox.
fn announce_selected_item(
    path: &Path,
    activation_token: Option<&str>,
    surroundings: &Surroundings,
) -> Result<(), StepFailure> {
    let address: String = file_address_of(path);
    let startup_id: &str = activation_token.unwrap_or("");
    let bus: Option<&str> = surroundings.bus.as_deref();
    let bound: Duration = surroundings.bound;
    return bounded(bound, async move {
        let connection: Connection = connect(bus, bound).await?;
        connection
            .call_method(
                Some(FILE_MANAGER_NAME),
                FILE_MANAGER_PATH,
                Some(FILE_MANAGER_INTERFACE),
                "ShowItems",
                &(vec![address], startup_id),
            )
            .await?;
        return Ok(());
    })
    .map_err(|error| return error.into_failure(bound));
}

/// What:
///     `open_directory_through_portal` asks the desktop portal to open `path`'s folder
///     with `path` selected,
///     and answers `Ok` only when the portal reports success.
/// Why:
///     inside a Flatpak the sandbox cannot call FileManager1 itself;
///     the portal makes that call on the host with the activation token.
fn open_directory_through_portal(
    path: &Path,
    activation_token: Option<&str>,
    surroundings: &Surroundings,
) -> Result<(), StepFailure> {
    let file: File = File::open(path)
        .map_err(|error| return StepFailure::Refused(format!("{}: {error}", path.display())))?;
    let bus: Option<&str> = surroundings.bus.as_deref();
    let bound: Duration = surroundings.bound;
    let handle_token: String = next_handle_token();
    return bounded(bound, async move {
        let connection: Connection = connect(bus, bound).await?;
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
            let path_matches: bool = message
                .header()
                .path()
                .is_some_and(|signal_path| return signal_path.as_str() == handle.as_str());
            if !path_matches {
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
    })
    .map_err(|error| return error.into_failure(bound));
}

/// Why one bounded bus step failed.
enum StepError {
    /// The bound ran out before the step or the file manager answered.
    TimedOut,
    /// The bus or the service answered with an error.
    Bus(zbus::Error),
}

impl StepError {
    /// What:
    ///     `into_failure` words the step's failure for the caller that decides on the fallback.
    /// Why:
    ///     a timeout opens nothing more while an error answer falls back to the folder alone.
    fn into_failure(
        self,
        bound: Duration,
    ) -> StepFailure {
        return match self {
            Self::TimedOut => StepFailure::NoAnswer(format!("within {bound:?}")),
            Self::Bus(error) => StepFailure::Refused(error.to_string()),
        };
    }
}

/// What:
///     `classify_bus_error` tells a timeout the bus reported itself from an error answer.
/// Why:
///     zbus reports its own method timeout as an `InputOutput` error of kind `TimedOut`,
///     and that answer must not open a second window either.
fn classify_bus_error(error: zbus::Error) -> StepError {
    let timed_out: bool = match &error {
        zbus::Error::InputOutput(inner) => inner.kind() == std::io::ErrorKind::TimedOut,
        _ => false,
    };
    if timed_out {
        return StepError::TimedOut;
    }
    return StepError::Bus(error);
}

/// What:
///     `bounded` runs `work` to its end or drops it after `bound`.
/// Why:
///     zbus 6 has no blocking API;
///     `zbus::block_on` runs the runtime whose timer bounds every step on this worker thread.
fn bounded<T>(
    bound: Duration,
    work: impl std::future::Future<Output = zbus::Result<T>>,
) -> Result<T, StepError> {
    return zbus::block_on(async {
        let runtime = SharedRuntime::current()
            .map_err(|error| return StepError::Bus(error.into()))?;
        return match runtime.timeout(bound, work).await {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(error)) => Err(classify_bus_error(error)),
            Err(timed_out) => {
                tracing::debug!(?bound, ?timed_out, "a D-Bus step ran out of time");
                Err(StepError::TimedOut)
            }
        };
    });
}

/// Connects to the bus address or to the program's session bus with a bounded build.
async fn connect(
    bus: Option<&str>,
    bound: Duration,
) -> zbus::Result<Connection> {
    let builder = match bus {
        Some(address) => zbus::connection::Builder::address(address),
        None => zbus::connection::Builder::session(),
    };
    return builder.method_timeout(bound).build().await;
}

/// What:
///     `next_handle_token` answers a fresh token for a portal request.
/// Why:
///     the portal's Request documentation asks for a unique,
///     not guessable handle token.
fn next_handle_token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let counter: u64 = NEXT.fetch_add(1, Ordering::SeqCst);
    let nanos: u128 = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    return format!(
        "monochromatic_show_{}_{}_{}",
        std::process::id(),
        counter,
        nanos
    );
}

/// What:
///     `file_address_of` writes `path` as a `file://` address with every byte outside the unreserved
///     URI characters and `/` percent-escaped.
/// Why:
///     file managers read a `file:` address as UTF-8 text;
///     escaping arbitrary bytes keeps spaces,
///     commas,
///     `#`,
///     `%`,
///     quotes and non-ASCII letters exact.
pub(crate) fn file_address_of(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out: Vec<u8> = b"file://".to_vec();
    for byte in path.as_os_str().as_bytes() {
        let plain: bool =
            byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'.' | b'_' | b'~' | b'/');
        if plain {
            out.push(*byte);
            continue;
        }
        out.push(b'%');
        out.push(HEX[usize::from(*byte >> 4)]);
        out.push(HEX[usize::from(*byte & 0x0f)]);
    }
    return String::from_utf8(out).expect("a file address holds only ASCII bytes");
}

/// Tests of Linux selection,
/// portal,
/// fallback and speed,
/// with a private bus and stand-ins,
/// in the sidecar file `linux_tests.rs`.
#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
