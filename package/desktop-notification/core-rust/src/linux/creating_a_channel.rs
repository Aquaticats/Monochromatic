//! Creates a channel before the first notification of it,
//! so the desktop has its switches and keeps its notifications in the history,
//! Linux only.
//!
//! What is written,
//! in this order,
//! and only on a desktop whose notification server is Plasma:
//!
//! 1. The channel's file `knotifications6/<name>.notifyrc` in the person's data folder,
//!    beside its place,
//!    when it is missing or holds something else.
//! 2. When the file was missing and the channel starts without a pop-up:
//!    the switch in `plasmanotifyrc`,
//!    and the signal that makes a running Plasma read it.
//! 3. The file is renamed into its place.
//!
//! The file in its place is therefore the mark that the channel exists with its switch,
//! and a later post writes no switch again:
//! what the person chose afterwards stands.
//! A step that fails leaves no file,
//! so the next post tries again.
//! The order also keeps a switch from standing without a file,
//! which would hide the notification from the history too,
//! as far as the writing of the file can be found out before the switch.

/// The ways a file operation fails.
/// What:
///     `ErrorKind` names the kind of a file's failure.
/// Why:
///     A file that is not there is told from one that cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io::ErrorKind;
/// A moment on a clock that never goes back.
/// What:
///     `Instant` is such a moment.
/// Why:
///     Every wait of one channel's creation ends at the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// The notification server's stand-in.
/// What:
///     `Proxy` of the D-Bus client `zbus` is the client's stand-in for one object on the bus.
/// Why:
///     The server is asked who it is,
/// and the proxy's connection carries the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ProxyObject } from 'dbus-next';
/// ```
use zbus::Proxy;

/// Imports a channel's name and what its file holds.
use crate::linux::channel_file::{
    channel_file,
    contents,
    usable_name,
};
/// Imports the folders a channel depends on.
use crate::linux::channel_folders::ChannelFolders;
/// Imports the file that appears whole or not at all.
use crate::linux::files_written_whole::Unfinished;
/// Imports the switch of the quiet start.
use crate::linux::switching_a_pop_up_off::switch_pop_up_off;
/// Imports what the server of one connection said of itself.
use crate::linux::what_the_server_can_do::ServerAnswer;
/// Imports what the program says about a channel.
use crate::what_every_system_shares::notice::Channel;

/// What:
///     Creates `channel` where it is missing or changed,
///     before a notification of it is sent.
///     `&mut ServerAnswer` lends what was learnt of this connection's server,
///     for adding to.
///     `Option<&ChannelFolders>` is "folders or nothing".
/// Why:
///     Nothing here may stop the notification,
///     so it answers nothing:
///     a failure is logged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function createChannel(proxy: ProxyObject, server: ServerAnswer, channel: Channel, folders?: ChannelFolders): Promise<void>
/// ```
pub(super) fn create_channel(
    proxy: &Proxy<'_>,
    server: &mut ServerAnswer,
    channel: &Channel,
    known_folders: Option<&ChannelFolders>,
) {
    if !usable_name(&channel.name) {
        // `?channel.name` writes the name with its odd characters escaped.
        tracing::warn!(
            channel = ?channel.name,
            "this is no channel name (ASCII letters, digits, '.', '-' and '_', beginning with a letter or a digit); \
             the notification is posted without a channel"
        );
        return;
    }
    // `let Some(folders) = .. else` takes the folders or leaves.
    let Some(folders) = known_folders else {
        tracing::debug!(channel = %channel.name, "no home folder; the channel is not created");
        return;
    };
    // `if let Err(error) = ..` runs the block for a failure.
    if let Err(error) = create(proxy, server, channel, folders) {
        tracing::warn!(
            %error,
            channel = %channel.name,
            "the notification's channel could not be created; the notification is posted all the same"
        );
    }
}

/// What:
///     The creation itself.
///     `zbus::Result<()>` is success without a value,
///     or the failure of a file or of the bus,
///     which `?` hands on at once.
/// Why:
///     One place logs every failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function create(proxy: ProxyObject, server: ServerAnswer, channel: Channel, folders: ChannelFolders): Promise<void>
/// ```
fn create(
    proxy: &Proxy<'_>,
    server: &mut ServerAnswer,
    channel: &Channel,
    folders: &ChannelFolders,
) -> zbus::Result<()> {
    let file = channel_file(&folders.data, &channel.name);
    let wanted: String = contents(channel);
    // What:     `match` looks at what reading gave: the bytes (`Ok`), "no such file" or another failure.
    //           `found if ..` fits only when the bytes are the wanted ones.
    // Why:      A channel that is there as wanted costs this one read and nothing on the bus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found; try { found = await readFile(file); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    // if (found?.equals(wanted)) return;
    // ```
    let missing: bool = match std::fs::read(&file) {
        Ok(found) if found == wanted.as_bytes() => return Ok(()),
        Ok(_) => false,
        Err(error) if error.kind() == ErrorKind::NotFound => true,
        // `.into()` turns the file's error into the kind this function returns.
        Err(error) => return Err(error.into()),
    };
    // `+` of a moment and a span is a later moment.
    let deadline: Instant = Instant::now() + folders.longest_wait;
    // Only Plasma reads these files; on another desktop nothing is written.
    if !server.is_plasma(proxy, deadline) {
        return Ok(());
    }
    // Written beside its place first: a folder that takes no file has to be found before the switch is
    // written. No `fdatasync`: a file that a power loss emptied differs from the wanted one and is written
    // again.
    let unfinished = Unfinished::write(&file, wanted.as_bytes(), 0o644, false)?;
    // `&&` is "and".
    if missing && channel.starts_without_pop_up {
        switch_pop_up_off(proxy.connection(), folders, &channel.name, deadline)?;
    }
    unfinished.put_in_place()?;
    tracing::info!(channel = %channel.name, missing, "the notification's channel was written");
    return Ok(());
}

/// What the tests of a channel's creation share.
#[cfg(test)]
#[path = "a_person_and_a_desktop_for_channel_tests.rs"]
pub(crate) mod of_a_test;
/// Tests of a channel's creation against a private bus with a stand-in for Plasma.
#[cfg(test)]
#[path = "creating_a_channel_tests.rs"]
mod tests;
/// Tests of what is refused,
/// fails and hangs.
#[cfg(test)]
#[path = "creating_a_channel_refusal_tests.rs"]
mod refusal_tests;
