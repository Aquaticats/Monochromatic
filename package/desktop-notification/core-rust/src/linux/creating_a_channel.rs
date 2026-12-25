//! Creates a channel before the first notification of it,
//! so the desktop has its switches and keeps it in the history,
//! Linux only.

/// The connection to the bus
/// What:
///     `zbus` is the D-Bus client library of this crate;
/// `Connection` is one open line to the bus.
/// Why:
///     The bus is asked who serves notifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MessageBus } from 'dbus-next';
/// ```
use zbus::Connection;

/// Imports the folders and programs a channel depends on.
use crate::linux::channel_folders::ChannelFolders;
/// Imports what the program says about a channel.
use crate::what_every_system_shares::notice::Channel;

/// Creates `channel` where it is missing,
/// before a notification of it is sent.
/// Not written yet:
/// the tests of this file fail.
pub(crate) fn create_channel(
    _connection: &Connection,
    _channel: &Channel,
    _folders: Option<&ChannelFolders>,
) {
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
