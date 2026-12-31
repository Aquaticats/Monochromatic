//! The trash from inside a Flatpak.
//!
//! A sandboxed program sees its own data folder,
//! so the freedesktop.org trash it would fill is not the one the person's file manager shows:
//! a track of the Music folder lands in `.Trash-<user number>` inside that folder.
//! The desktop portal `org.freedesktop.portal.Trash` runs outside the sandbox and moves the file into the person's
//! trash.
//! A file of a folder chosen in the system's dialog it may not take;
//! `flatpak_home_trash.rs` puts that one into the person's trash itself.
//! It only answers "done" or "not done",
//! and has no way back;
//! `flatpak_put_back.rs` is the way back.

/// Imports the set that holds the names the trash had before the move.
/// What:
///     `HashSet` is the standard library's set of unique values.
/// Why:
///     The entry the portal makes is the one whose name was not there before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>()
/// ```
use std::collections::HashSet;
/// Imports the text type of a file name as the system stores it.
/// What:
///     `OsString` owns a name that need not be valid UTF-8;
/// its sibling `String` must be.
/// Why:
///     Trash entry names come from file names,
/// which are bytes on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// Imports the open file type.
/// What:
///     `File` is an open file;
/// it closes when the value goes away.
/// Why:
///     The portal takes an open file,
/// not a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Imports the Unix-only option that sets raw flags on `open`.
/// What:
///     `OpenOptionsExt` adds `custom_flags` to the options of opening a file.
/// Why:
///     A symbolic link must not be followed:
/// the file it points at is not the one the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:fs';
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// Imports the borrowed path type.
/// What:
///     `Path` is a read-only path;
/// its sibling `PathBuf` owns one.
/// Why:
///     The functions only look at the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// `Path` borrows them.
/// Why:
///     The trash folder is built from the environment and kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::PathBuf;
/// Imports the channel that carries the portal's answer back.
/// What:
///     `mpsc` is a queue from one thread to another.
/// Why:
///     The caller waits for the answer for a bounded time only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.race([answer, timeout])
/// ```
use std::sync::mpsc;
/// Imports the length of time.
/// What:
///     `Duration` is a span of time.
/// Why:
///     It names the bound of the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// Imports why a move failed,
/// declared in `lib.rs`.
use crate::MoveFailure;
/// Imports the record of a trashed file,
/// declared in `lib.rs`.
use crate::Trashed;
/// Imports the second way,
/// for a file the portal does not take,
/// this crate's `flatpak_home_trash.rs`.
use crate::flatpak_home_trash;
/// Imports the search for the entry the portal made,
/// this crate's `flatpak_put_back.rs`.
use crate::flatpak_put_back;

/// What:
///     `const` is a value fixed while building;
///     this one is how long the whole exchange with the portal may take.
/// Why:
///     A portal that never answers must not hold the caller for good.
///     25 seconds is the reply timeout of D-Bus's reference library (`DBUS_TIMEOUT_USE_DEFAULT`),
///     which zbus does not set by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PORTAL_BOUND_MS = 25_000;
/// ```
const PORTAL_BOUND: Duration = Duration::from_secs(25);

/// Whether this program runs inside a Flatpak.
/// Flatpak puts the file `/.flatpak-info` into every sandbox it makes,
/// and it is nowhere else.
/// This is the one place that decides it.
pub(crate) fn in_a_flatpak() -> bool {
    // `exists()` asks the system whether something is at the path.
    return Path::new("/.flatpak-info").exists();
}

/// What:
///     The trash folder of the person,
///     as the portal (a program outside the sandbox) sees it.
///     `Option<PathBuf>` is "a path or none".
/// Why:
///     The permission `xdg-data/Trash` shows exactly this folder inside the sandbox,
///     at the same path.
///     Flatpak passes the person's own `XDG_DATA_HOME` on as `HOST_XDG_DATA_HOME`,
///     because inside the sandbox `XDG_DATA_HOME` names the app's private folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data = process.env.HOST_XDG_DATA_HOME ?? join(process.env.HOME, '.local/share');
/// ```
pub(crate) fn persons_trash() -> Option<PathBuf> {
    // `var_os` reads one variable; `Some` holds it when it is set.
    if let Some(data) = std::env::var_os("HOST_XDG_DATA_HOME") {
        return Some(PathBuf::from(data).join("Trash"));
    }
    // `?` ends the function with "none" when `HOME` is not set.
    let home = std::env::var_os("HOME")?;
    // `Some(..)`: here is the folder.
    return Some(PathBuf::from(home).join(".local/share/Trash"));
}

/// Why the file could not be opened for the portal.
fn open_failure(
    path: &Path,
    problem: &std::io::Error,
) -> MoveFailure {
    // `match` picks by the kind of the system's refusal; `|` is "or".
    return match problem.kind() {
        std::io::ErrorKind::NotFound => MoveFailure::Gone,
        std::io::ErrorKind::ReadOnlyFilesystem => MoveFailure::NotAllowed,
        std::io::ErrorKind::PermissionDenied if !folder_takes_changes(path) => {
            MoveFailure::NotAllowed
        }
        // `format!` builds text; `{problem}` puts the error into it.
        _ => MoveFailure::Other(format!(
            "the file could not be opened for writing, which the portal asks for: {problem}"
        )),
    };
}

/// Whether the folder that holds `path` may be changed by this program.
fn folder_takes_changes(path: &Path) -> bool {
    // `let .. else` takes the value out of "a folder or none" and leaves early on "none".
    let Some(folder) = path.parent() else {
        return false;
    };
    // What:     `CString` is text ending in a zero byte, which C functions take. `as_encoded_bytes` lends the
    //           path's bytes. `Ok(..)` is the worked case; a path holding a zero byte fails.
    // Why:      `access` is a C function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.accessSync(folder, fs.constants.W_OK)
    // ```
    let Ok(text) = std::ffi::CString::new(folder.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    // What:     `unsafe` marks a call the compiler cannot check; `as_ptr` hands C the address of the text.
    // Why:      `access` asks the system itself, which knows read-only mounts and access lists.
    //           Sound here: `text` lives past the call and ends in a zero byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in, as above.
    // ```
    return unsafe { libc::access(text.as_ptr(), libc::W_OK) } == 0;
}

/// Calls `TrashFile` on the bus at `bus`,
/// or on the session bus when there is none,
/// and answers its number.
/// `async` and `.await` mean what they mean in TS.
/// `zbus::Result<u32>` is a number or the bus's error.
async fn call_trash_file(
    file: File,
    bus: Option<String>,
) -> zbus::Result<u32> {
    // `&` lends the text. A wrong address is reported by `build`.
    let builder = match bus {
        Some(address) => zbus::connection::Builder::address(address.as_str()),
        None => zbus::connection::Builder::session(),
    };
    // `?` passes a failure up to the caller.
    let connection = builder.build().await?;
    // `Fd::from(&file)` lends the open file to the message; the bus passes it on to the portal.
    // The one-item tuple `(x,)` is the list of the method's arguments.
    let reply = connection
        .call_method(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.portal.Trash"),
            "TrashFile",
            &(zbus::Fd::from(&file),),
        )
        .await?;
    // `::<u32>` says which type to read the reply as.
    return reply.body().deserialize::<u32>();
}

/// What:
///     A record of where the move happens:
///     the bus,
///     the person's trash,
///     the sandbox's own root folder,
///     and how long the portal may take.
///     `Option<String>` is "a text or none".
/// Why:
///     The program uses the real ones;
///     the tests give a bus and folders of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Surroundings = Readonly<{
///   bus?: string; trash?: string; runtime?: string; sandboxRoot: string; bound: number;
/// }>;
/// ```
pub(crate) struct Surroundings {
    /// The session bus's address;
    /// none for the program's own session bus.
    pub(crate) bus: Option<String>,
    /// The person's trash folder.
    pub(crate) trash: Option<PathBuf>,
    /// The person's runtime folder,
    /// in which the document portal shows what it lends;
    /// none when the system names none.
    pub(crate) runtime: Option<PathBuf>,
    /// A folder on the sandbox's own file system,
    /// which a folder of the person's is not on.
    pub(crate) sandbox_root: PathBuf,
    /// How long the whole exchange with the portal may take.
    pub(crate) bound: Duration,
}

/// Methods of the record.
impl Surroundings {
    /// The ones of this program's sandbox.
    pub(crate) fn of_this_sandbox() -> Self {
        return Self {
            bus: None,
            trash: persons_trash(),
            // `var_os` reads one environment variable; `map` makes a path of its text when it is set.
            runtime: std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
            // `PathBuf::from` makes an owned path from fixed text.
            sandbox_root: PathBuf::from("/"),
            bound: PORTAL_BOUND,
        };
    }
}

/// What:
///     Asks the portal on a thread of its own and waits at most `bound`.
///     The answer is a `Result` inside a `Result`:
///     the outer one says whether an answer came,
///     the inner one whether it was a number or a refusal.
/// Why:
///     A portal that said no has left the file alone.
///     One that said nothing may still move it,
///     so nothing else may be tried then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { answered: true; number?: number; refusal?: string } | { answered: false; why: string };
/// ```
fn ask_portal(
    file: File,
    bus: Option<String>,
    bound: Duration,
) -> Result<Result<u32, String>, String> {
    let (sender, receiver) = mpsc::channel();
    // What:     `spawn` starts a thread; `move ||` gives it its own `file`, `bus` and `sender`. `block_on` runs
    //           the async call to its end on that thread.
    // Why:      Neither the connect nor the call may hold the caller past the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void callTrashFile(file, bus).then(send);
    // ```
    std::thread::spawn(move || {
        let answer = zbus::block_on(call_trash_file(file, bus));
        // `is_err`: nobody waits any more, which only the bound does.
        if sender.send(answer).is_err() {
            tracing::warn!("the trash portal answered after the caller stopped waiting");
        }
    });
    // `Ok(..)` / `Err(..)` are the worked and failed case; `to_string` turns an error into text.
    return match receiver.recv_timeout(bound) {
        Ok(Ok(number)) => Ok(Ok(number)),
        Ok(Err(error)) => Ok(Err(error.to_string())),
        Err(error) => Err(format!("the trash portal did not answer: {error}")),
    };
}

/// The second way,
/// after the portal said no (`refusal` is what it said):
/// the file goes into the person's trash from here,
/// if this program can say where it is outside the sandbox.
fn move_without_the_portal(
    path: &Path,
    surroundings: &Surroundings,
    refusal: String,
) -> Result<Trashed, MoveFailure> {
    if !path.exists() {
        return Err(MoveFailure::Gone);
    }
    if !folder_takes_changes(path) {
        return Err(MoveFailure::NotAllowed);
    }
    // What:     `match` takes the path only when the document portal named one; otherwise it asks where the file
    //           really is.
    // Why:      A file the document portal serves says where it really is; any other has the path it has here, or
    //           none that a note could record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = hostPath(path) ?? pathOutside(path, sandboxRoot);
    // ```
    let found = match flatpak_home_trash::host_path(path) {
        Some(named) => Some(named),
        None => flatpak_home_trash::path_outside(path, &surroundings.sandbox_root),
    };
    let Some(host) = found else {
        return Err(MoveFailure::Other(refusal));
    };
    // `as_deref` lends the folder inside "some or none".
    let Some(trash) = surroundings.trash.as_deref() else {
        return Err(MoveFailure::Other(refusal));
    };
    if !flatpak_home_trash::is_the_persons(trash, &surroundings.sandbox_root) {
        tracing::warn!(trash = %trash.display(), "the person's trash is not given to this sandbox");
        return Err(MoveFailure::Other(refusal));
    }
    // `%` and `?` write a value into the log as text and as its debug form.
    tracing::info!(path = %path.display(), %refusal, "putting the file into the person's trash without the portal");
    // `?` passes the failure up.
    let entry = flatpak_home_trash::move_into(trash, path, &host)?;
    return Ok(Trashed::with_an_entry(path.to_path_buf(), entry));
}

/// Moves `path` to the trash:
/// through the portal,
/// or for a file it has answered it did not take,
/// from here.
pub(crate) fn move_to_trash(
    path: &Path,
    surroundings: &Surroundings,
) -> Result<Trashed, MoveFailure> {
    // `symlink_metadata` looks at the path itself and follows no link.
    let facts = match std::fs::symlink_metadata(path) {
        Ok(facts) => facts,
        Err(problem) => return Err(open_failure(path, &problem)),
    };
    // The portal refuses a link, and trashing what it points at would take another file than the one chosen.
    if facts.is_symlink() {
        return Err(MoveFailure::Other(
            "a symbolic link, which the trash portal does not take".to_string(),
        ));
    }
    // What:     `OpenOptions` is a list of wishes for opening; `&` of `open`'s result is taken apart by `match`.
    // Why:      The portal moves only a file its caller may write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await fs.open(path, constants.O_RDWR | constants.O_NOFOLLOW);
    // ```
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path);
    let file = match opened {
        Ok(file) => file,
        Err(problem) => return Err(open_failure(path, &problem)),
    };
    // What:     `lies_below_document_portal` asks whether the path is one the file dialog shared;
    //           `host_path` asks whether the document portal wrote the path outside the sandbox on the file.
    // Why:      Without that note, xdg-desktop-portal 1.18.4 of Ubuntu 24.04 refuses the trash portal for the file
    //           and the second way has no path to record in the person's trash, so neither can take it.
    //           Telling the caller before asking leaves the file untouched and skips the wait for the portal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (liesBelowDocumentPortal(path, surroundings.runtime) && hostPath(path) === undefined)
    //   throw new MoveFailure('chosen-folder');
    // ```
    if flatpak_home_trash::lies_below_document_portal(path, surroundings.runtime.as_deref())
        && flatpak_home_trash::host_path(path).is_none()
    {
        return Err(MoveFailure::ChosenFolder);
    }
    // `as_deref` lends the folder inside "some or none".
    let trash = surroundings.trash.as_deref();
    // `map` changes the value inside "some or none" and keeps "none". The names are read before the move.
    let before: Option<HashSet<OsString>> = trash.and_then(flatpak_put_back::entry_names);
    // `clone` makes an owned copy of the address for the other thread.
    let answer = match ask_portal(file, surroundings.bus.clone(), surroundings.bound) {
        Ok(answer) => answer,
        Err(silence) => return Err(MoveFailure::Other(silence)),
    };
    // `1` is the interface's "trashing succeeded"; every other number is not.
    match answer {
        Ok(1) => {}
        Ok(number) => {
            return move_without_the_portal(
                path,
                surroundings,
                format!("the trash portal answered {number}"),
            );
        }
        Err(why) => return move_without_the_portal(path, surroundings, why),
    }
    // What:     `let (Some(..), Some(..)) = (a, b)` takes both values out, or takes the `else` branch when
    //           either is "none".
    // Why:      Without a trash to read there is no way back, and the message must not offer Undo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = trash && before ? findNewEntry(trash, before, path, facts) : undefined;
    // ```
    let entry = if let (Some(folder), Some(names)) = (trash, before) {
        flatpak_put_back::find_new_entry(folder, &names, path, &facts)
    } else {
        None
    };
    let Some(found) = entry else {
        return Ok(Trashed::without_a_way_back(path.to_path_buf()));
    };
    return Ok(Trashed::with_an_entry(path.to_path_buf(), found));
}

/// Tests with a played portal on a private session bus,
/// in `flatpak_trash_tests.rs`.
#[cfg(test)]
#[path = "flatpak_trash_tests.rs"]
mod tests;
