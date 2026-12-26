//! Switches the pop-up of a channel off before its first notification:
//! `ShowPopups=false` in `[Services][<name>]` of `plasmanotifyrc`,
//! written once,
//! and KConfig's signal that a running Plasma reads the file again at,
//! Linux only.
//!
//! The entry is written here and not by `kwriteconfig6`.
//! That program saves through Qt's `QSaveFile`,
//! whose `linkat` of an unnamed file waits for OpenZFS to sync
//! (`doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md`):
//! on the computer this was built on,
//! at a load average near 110,
//! such saves into the home folder took 2 to 86 s,
//! and the crate's own write and rename 2 to 6 ms (2026-12-25).
//! It also cannot send the signal:
//! `kwriteconfig6 --notify` lost it in 16 of 120 tries on Plasma 6.8.4.

/// A map from a key to a value.
/// What:
///     `HashMap` is the standard library's map (TypeScript's `Map`).
/// Why:
///     The signal carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`.
/// ```
use std::collections::HashMap;
/// Folders and files.
/// What:
///     `std::fs` is the standard library's file module.
/// Why:
///     The settings are read,
/// and a link is told from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, lstat, realpath, mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// The ways a file operation fails.
/// What:
///     `io` holds `io::Error`,
/// its kinds and `io::Result<T>`.
/// Why:
///     A file that is not there is told from one that cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `NodeJS.ErrnoException`.
/// ```
use std::io;
/// The permission bits of Linux.
/// What:
///     `PermissionsExt` is a trait that adds `mode` to `Permissions`.
/// Why:
///     The person's file keeps the bits it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stat.mode`.
/// ```
use std::os::unix::fs::PermissionsExt;
/// A path.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
/// Why:
///     The settings file may be a link to another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A moment on a clock that never goes back.
/// What:
///     `Instant` is such a moment.
/// Why:
///     The waits end at one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// The connection to the bus.
/// What:
///     `Connection` of the D-Bus client `zbus` is one open line to the bus.
/// Why:
///     The signal is sent on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MessageBus } from 'dbus-next';
/// ```
use zbus::Connection;

/// Imports the folders the settings are read from and written to.
use crate::linux::channel_folders::ChannelFolders;
/// Imports KConfig's lock of the settings file.
use crate::linux::config_lock::ConfigLock;
/// Imports the time bound of a bus step.
use crate::linux::dbus_step_bound::within;
/// Imports the file that appears whole or not at all.
use crate::linux::files_written_whole::Unfinished;

/// What:
///     The name of Plasma's notification settings file,
///     under each config folder.
/// Why:
///     Both the writing and the signal name it.
const SETTINGS: &str = "plasmanotifyrc";

/// What:
///     The key that says whether a name's notifications pop up.
/// Why:
///     It is the one entry this file writes.
const KEY: &str = "ShowPopups";

/// What:
///     Switches the pop-up of the channel `name` off where no entry says anything about it yet,
///     and tells a running Plasma to read the settings again.
///     `zbus::Result<()>` is success without a value,
///     or the failure of a file or of the bus.
///     `name` must be one that `channel_file::usable_name` allows:
///     it stands in a group's name as it is.
/// Why:
///     An entry that is there stands,
///     whoever wrote it:
///     it may be the person's choice.
///     The signal goes out either way,
///     because another program may have written the entry a moment ago and not yet told Plasma.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function switchPopUpOff(connection: MessageBus, folders: ChannelFolders, name: string, deadline: number): Promise<void>
/// ```
pub(super) fn switch_pop_up_off(
    connection: &Connection,
    folders: &ChannelFolders,
    name: &str,
    deadline: Instant,
) -> zbus::Result<()> {
    write_the_entry(folders, name, deadline)?;
    return tell_plasma(connection, name, deadline);
}

/// What:
///     Adds the entry to the person's settings,
///     unless one is there or the system gives a default.
///     `io::Result<()>` is success or a file's failure.
/// Why:
///     The read,
///     the change and the rename happen under KConfig's lock,
///     so no other writer's change is lost,
///     nor this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTheEntry(folders: ChannelFolders, name: string, deadline: number): Promise<void>
/// ```
fn write_the_entry(
    folders: &ChannelFolders,
    name: &str,
    deadline: Instant,
) -> io::Result<()> {
    let persons: PathBuf = folders.config.join(SETTINGS);
    // `?` hands a failure to the caller and otherwise goes on.
    fs::create_dir_all(&folders.config)?;
    // `_lock` is never read; the lock is held until the function ends.
    let _lock = ConfigLock::take(&persons, deadline)?;
    let held: Vec<u8> = content_of(&persons)?;
    // `format!` fills the name into the line that begins the group.
    let group: String = format!("[Services][{name}]");
    if has_the_entry(&held, &group) {
        return Ok(());
    }
    // What:     `for folder in &folders.system_configs` walks the list without taking it.
    //           `match` takes the result of reading apart.
    // Why:      A default of the system is an entry that is there. A system file that cannot be read
    //           gives no default, as it gives KDE none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of folders.systemConfigs) if (hasTheEntry(await readOrEmpty(join(folder, SETTINGS)), group)) return;
    // ```
    for folder in &folders.system_configs {
        match content_of(&folder.join(SETTINGS)) {
            Ok(of_the_system) => {
                if has_the_entry(&of_the_system, &group) {
                    return Ok(());
                }
            }
            Err(error) => {
                tracing::debug!(%error, "a system's notification settings could not be read")
            }
        }
    }
    // What:     `symlink_metadata` describes the path itself and not what a link leads to.
    //           `if` is a value here. `canonicalize` follows every link to the real file.
    // Why:      A rename onto a link would replace the link, as a manager of one's dot files would not want.
    //           A link that leads nowhere fails here and nothing is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = (await lstat(persons)).isSymbolicLink() ? await realpath(persons) : persons;
    // ```
    let linked: bool = matches!(fs::symlink_metadata(&persons), Ok(found) if found.is_symlink());
    let target: PathBuf = if linked {
        fs::canonicalize(&persons)?
    } else {
        persons.clone()
    };
    // What:     The bits of the file that is there, or `0o600` (the owner reads and writes, nobody else),
    //           which is what KConfig gives a new one. `& 0o777` keeps the permission bits alone.
    // Why:      A new file put in the old one's place would otherwise have other bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = (await stat(target).catch(() => ({ mode: 0o600 }))).mode & 0o777;
    // ```
    let mode: u32 = match fs::metadata(&target) {
        Ok(found) => found.permissions().mode() & 0o777,
        Err(_) => 0o600,
    };
    // `true`: the person's settings cannot be made again, so the bytes reach the disk before the rename.
    let unfinished = Unfinished::write(&target, &with_the_entry(&held, &group), mode, true)?;
    unfinished.put_in_place()?;
    tracing::info!(channel = name, "the channel starts without a pop-up");
    return Ok(());
}

/// What:
///     The bytes of the file at `path`,
///     none when there is no such file.
///     `Vec<u8>` is a growable list of bytes.
/// Why:
///     A settings file that is not there yet is an empty one;
///     one that cannot be read must not be taken for empty,
///     or writing would lose what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function contentOf(path: string): Promise<Uint8Array>
/// ```
fn content_of(path: &Path) -> io::Result<Vec<u8>> {
    return match fs::read(path) {
        Ok(held) => Ok(held),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    };
}

/// What:
///     Whether the line `line` begins the group `group`.
///     `&[u8]` borrows bytes:
///     the file is not read as text,
///     so bytes that are no UTF-8 stay as they are.
/// Why:
///     KConfig writes `[$i]` after a group's name when an administrator locked it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const begins = (line: string, group: string) => line.trim() === group || line.trim() === `${group}[$i]`;
/// ```
fn begins_the_group(
    line: &[u8],
    group: &str,
) -> bool {
    // `.trim_ascii()` is `.trim()`, and `.strip_suffix` takes an ending off when it is there.
    let trimmed: &[u8] = line.trim_ascii();
    let unlocked: &[u8] = match trimmed.strip_suffix(b"[$i]") {
        Some(rest) => rest,
        None => trimmed,
    };
    // `.as_bytes()` looks at a text as its bytes.
    return unlocked == group.as_bytes();
}

/// What:
///     Whether `held` says anything under [`KEY`] in `group`.
/// Why:
///     Any line of that key counts,
///     a locked one and one marked deleted included:
///     somebody has said something about this switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasTheEntry(held: string, group: string): boolean
/// ```
fn has_the_entry(
    held: &[u8],
    group: &str,
) -> bool {
    let mut inside: bool = false;
    // What:     `.split(..)` cuts the bytes at each line break; `b'\n'` is that one byte and
    //           `is_a_line_break` says which byte to cut at.
    // Why:      The file is read line by line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of held.split('\n')) {}
    // ```
    for line in held.split(is_a_line_break) {
        let trimmed: &[u8] = line.trim_ascii();
        // `b"["` is that character as bytes; a line that begins with it names a group.
        if trimmed.starts_with(b"[") {
            inside = begins_the_group(trimmed, group);
            continue;
        }
        if !inside {
            continue;
        }
        // What:     The part before `=`, and of that the part before any `[..]` mark.
        //           `.next()` takes the first piece and `.unwrap_or_default()` an empty one for none.
        // Why:      `ShowPopups[$i]=false` and `ShowPopups[$d]` are lines of this key too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = trimmed.split('=')[0].split('[')[0].trim();
        // ```
        let before_the_value: &[u8] = trimmed.split(is_an_equals_sign).next().unwrap_or_default();
        let key: &[u8] = before_the_value
            .split(is_an_opening_bracket)
            .next()
            .unwrap_or_default();
        if key.trim_ascii() == KEY.as_bytes() {
            return true;
        }
    }
    return false;
}

/// Whether a byte ends a line.
/// `&u8` borrows one byte,
/// which is what `split` hands over.
fn is_a_line_break(byte: &u8) -> bool {
    // `*byte` is the byte the borrow points at.
    return *byte == b'\n';
}

/// Whether a byte ends a key.
fn is_an_equals_sign(byte: &u8) -> bool {
    return *byte == b'=';
}

/// Whether a byte begins a mark after a key.
fn is_an_opening_bracket(byte: &u8) -> bool {
    return *byte == b'[';
}

/// What:
///     `held` with the line `ShowPopups=false` in `group`:
///     after the line that begins the group,
///     or as a new group at the end.
/// Why:
///     Every other line of the person's file stays as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withTheEntry(held: Uint8Array, group: string): Uint8Array
/// ```
fn with_the_entry(
    held: &[u8],
    group: &str,
) -> Vec<u8> {
    let entry: String = format!("{KEY}=false\n");
    // `.to_vec()` copies the borrowed bytes into a list this function owns.
    let mut made: Vec<u8> = held.to_vec();
    // How many bytes of the file lie before the line looked at.
    let mut before: usize = 0;
    // `.split_inclusive` keeps each line's break on the line, so the lengths add up to the file's.
    for line in held.split_inclusive(is_a_line_break) {
        before += line.len();
        if !begins_the_group(line, group) {
            continue;
        }
        let mut added: Vec<u8> = Vec::new();
        // A group line that ends the file may have no line break yet.
        if !line.ends_with(b"\n") {
            added.push(b'\n');
        }
        // `.extend_from_slice` appends bytes, and `.splice` puts them in at a place; `before..before` is empty,
        // so nothing is taken out.
        added.extend_from_slice(entry.as_bytes());
        made.splice(before..before, added);
        return made;
    }
    // KConfig separates groups by an empty line.
    if !made.is_empty() {
        if !made.ends_with(b"\n") {
            made.push(b'\n');
        }
        if !made.ends_with(b"\n\n") {
            made.push(b'\n');
        }
    }
    made.extend_from_slice(group.as_bytes());
    made.push(b'\n');
    made.extend_from_slice(entry.as_bytes());
    return made;
}

/// What:
///     Sends KConfig's signal `org.kde.kconfig.notify.ConfigChanged` on the object path of the settings file.
///     Its one argument maps each changed group to its changed keys,
///     the byte `0x1d` separating a group from
///     the groups inside it (`KConfigPrivate::notifyClients` of KConfig 6.33.0).
/// Why:
///     A running Plasma reads the file again only at this signal.
///     The send has written the message to the bus's socket when it returns,
///     so it arrives also when the program ends next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// connection.send(signal('/plasmanotifyrc', 'org.kde.kconfig.notify', 'ConfigChanged', changes));
/// ```
fn tell_plasma(
    connection: &Connection,
    name: &str,
    deadline: Instant,
) -> zbus::Result<()> {
    // What:     `Vec<Vec<u8>>` is a list of byte lists, which is how the signal carries key names.
    //           `HashMap::from([..])` makes a map of pairs, `\u{1d}` is the byte `0x1d` and `.to_vec()`
    //           copies the key's bytes.
    // Why:      This is the form Plasma's watcher reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes = new Map([[`Services\u001d${name}`, [bytes('ShowPopups')]]]);
    // ```
    let changes: HashMap<String, Vec<Vec<u8>>> = HashMap::from([(
        format!("Services\u{1d}{name}"),
        vec![KEY.as_bytes().to_vec()],
    )]);
    // What:     `emit_signal` sends a message nobody answers; `None::<&str>` sends it to whoever listens.
    //           `within` ends the wait after the time left, and `block_on` runs it on this thread.
    // Why:      A bus that takes no bytes must not hold the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.race([connection.send(...), sleep(deadline - performance.now())]);
    // ```
    return zbus::block_on(within(
        deadline.saturating_duration_since(Instant::now()),
        connection.emit_signal(
            None::<&str>,
            "/plasmanotifyrc",
            "org.kde.kconfig.notify",
            "ConfigChanged",
            &(changes,),
        ),
    ));
}
