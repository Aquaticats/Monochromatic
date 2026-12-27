//! What:
//! Reads a containers.conf file named by `CONTAINERS_CONF` or `CONTAINERS_CONF_OVERRIDE` and says whether it
//! cannot be read or sets a key that moves storage or names a remote Podman.
//! Why:
//! `secret-store` sets `CONTAINERS_CONF_OVERRIDE` in every terminal with stand-ins to a file that sets
//! `http_proxy` and `hooks_dir`,
//! which moves no storage;
//! the key names come from Podman 6.2.1's `containers.conf` and `containers-storage.conf` manuals and the
//! `toml` tags of the installed `/usr/bin/podman`.
//! In doubt the answer is that it does move storage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function containersConfMovesStorage(path: string): boolean
//! ```

/// Import the file and I/O traits used to read a file within its size bound.
use std::fs::File;
/// Import the reader trait that takes at most the bound.
use std::io::Read;
/// Import the borrowed path type.
use std::path::Path;

/// Import the reader for TOML and the kinds of value it knows.
/// What:
///     `toml` is the usual library for the format that Podman's settings are written in.
///     `Table` is one table with its keys,
///     and `Value` is what can stand behind a key.
/// Why:
///     Texts of several lines,
///     lists over several lines and quoted keys are all allowed in such a file,
///     and a setting that is read wrongly could let the wrong folder count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml';
/// ```
use toml::{
    Table,
    Value,
};

/// What:
/// `LARGEST_CONTAINERS_CONF_BYTES: u64 = 65_536` is the largest configuration file this reader reads.
/// Why:
/// The stand-in terminal's file is 325 bytes
/// (`package/secret-store/cli/src/installing/texts/containers.txt`)
/// and the installed `/usr/share/containers/containers.conf` is 35_098 bytes on 2026-12-27;
/// a bound of 64 KiB holds both and a person's own settings many times over,
/// and a larger file cannot be read whole so the answer is no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGEST_CONTAINERS_CONF_BYTES = 65_536;
/// ```
const LARGEST_CONTAINERS_CONF_BYTES: u64 = 65_536;

/// What:
/// `ENGINE_STORAGE_KEYS` names the `[engine]` keys from Podman 6.2.1's `containers.conf(5)` that move storage or
/// name a remote Podman.
/// Why:
/// `static_dir`,
/// `tmp_dir`,
/// `volume_path` and `image_copy_tmp_dir` name other storage folders,
/// `remote` and `active_service` choose a remote,
/// `service_destinations` defines remote destinations,
/// and `remote_identity` names the remote's key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENGINE_STORAGE_KEYS = ['static_dir', 'tmp_dir', 'volume_path', 'image_copy_tmp_dir', 'remote', 'active_service', 'service_destinations', 'remote_identity'];
/// ```
const ENGINE_STORAGE_KEYS: [&str; 8] = [
    "static_dir",
    "tmp_dir",
    "volume_path",
    "image_copy_tmp_dir",
    "remote",
    "active_service",
    "service_destinations",
    "remote_identity",
];

/// What:
/// `STORAGE_KEYS` names the `[storage]` keys from Podman 6.2.1's `containers-storage.conf(5)` that move or change
/// storage.
/// Why:
/// They choose the storage driver,
/// the graph root,
/// the image store,
/// the run root,
/// transient mode,
/// the driver priority list or additional stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STORAGE_KEYS = ['driver', 'graphroot', 'rootless_storage_path', 'imagestore', 'runroot', 'transient_store', 'driver_priority', 'additionalimagestores', 'additionallayerstores'];
/// ```
const STORAGE_KEYS: [&str; 9] = [
    "driver",
    "graphroot",
    "rootless_storage_path",
    "imagestore",
    "runroot",
    "transient_store",
    "driver_priority",
    "additionalimagestores",
    "additionallayerstores",
];

/// What:
/// `STORAGE_OPTION_KEYS` names the `[storage.options]` keys that change where images or layers are stored.
/// Why:
/// They name additional image stores,
/// additional layer stores or the mount program the driver runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STORAGE_OPTION_KEYS = ['additionalimagestores', 'additionallayerstores', 'mount_program'];
/// ```
const STORAGE_OPTION_KEYS: [&str; 3] = [
    "additionalimagestores",
    "additionallayerstores",
    "mount_program",
];

/// What:
/// Answers whether a value sets something:
/// `true`,
/// a text,
/// a list or a table that is not empty,
/// and any number.
/// Why:
/// `remote = false` and `imagestore = ""` stand in the file that Podman brings along
/// and change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setsSomething = (value: unknown): boolean => Array.isArray(value) ? value.length > 0 : typeof value === 'object' ? Object.keys(value).length > 0 : Boolean(value);
/// ```
fn sets_something(value: &Value) -> bool {
    // What: `match` looks which kind of value this is, and `*on` takes the `bool` out of its reference.
    // Why: each kind has its own way of being empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kindOf(value)) { case 'boolean': return value; case 'string': return value !== ''; … default: return true; }
    // ```
    return match value {
        Value::Boolean(on) => *on,
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Table(entries) => !entries.is_empty(),
        _ => true,
    };
}

/// What:
/// Answers whether one of these keys sets something in a table.
/// Why:
/// The three groups of keys are looked at in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anySets = (table: Table, keys: string[]): boolean => keys.some((key) => key in table && setsSomething(table[key]));
/// ```
fn any_sets_something(
    table: &Table,
    keys: &[&str],
) -> bool {
    for key in keys {
        if table.get(*key).is_some_and(sets_something) {
            return true;
        }
    }
    return false;
}

/// What:
/// Answers whether the options of the storage name other stores,
/// in `[storage.options]` itself or in a table below it,
/// as `[storage.options.overlay]` is.
/// Why:
/// Podman reads `mount_program` in both places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const optionsMove = (options: Table): boolean => anySets(options, KEYS) || Object.values(options).some((below) => isTable(below) && anySets(below, KEYS));
/// ```
fn storage_options_move(options: &Table) -> bool {
    if any_sets_something(options, &STORAGE_OPTION_KEYS) {
        return true;
    }
    for below in options.values() {
        if let Value::Table(table) = below
            && any_sets_something(table, &STORAGE_OPTION_KEYS)
        {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn read_small(path: &Path) -> Result<String, String>` reads a whole file up to the size bound as UTF-8.
/// Why:
/// A file that is missing,
/// a folder,
/// too large or not UTF-8 cannot be read whole and makes the answer no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSmall(path: string): string { const fd = openSync(path, 'r'); const bytes = readSync(fd, 65_536 + 1); if (bytes.length > 65_536) throw new Error('too large'); return decoder.decode(bytes); }
/// ```
fn read_small(path: &Path) -> Result<String, String> {
    let file: File =
        File::open(path).map_err(|error| return format!("{}: {error}", path.display()))?;
    let mut bytes: Vec<u8> = Vec::new();
    file.take(LARGEST_CONTAINERS_CONF_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| return format!("{}: {error}", path.display()))?;
    if bytes.len() as u64 > LARGEST_CONTAINERS_CONF_BYTES {
        return Err(format!("{} is larger than the bound", path.display()));
    }
    let text: String =
        String::from_utf8(bytes).map_err(|error| return format!("{}: {error}", path.display()))?;
    return Ok(text);
}

/// What:
/// `pub fn containers_conf_moves_storage(path: &Path) -> bool` answers whether the named configuration file
/// cannot be read or sets a key that moves storage or names a remote Podman.
/// Why:
/// `CONTAINERS_CONF` and `CONTAINERS_CONF_OVERRIDE` name the file;
/// a file that cannot be read is answered no to remembering,
/// and a file setting only `http_proxy` or `hooks_dir` is allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function containersConfMovesStorage(path: string): boolean {
///   let settings; try { settings = parse(readSmall(path)); } catch { return true; }
///   return anySets(settings.engine ?? {}, ENGINE_STORAGE_KEYS)
///     || anySets(settings.storage ?? {}, STORAGE_KEYS)
///     || optionsMove(settings.storage?.options ?? {});
/// }
/// ```
pub fn containers_conf_moves_storage(path: &Path) -> bool {
    let Ok(text) = read_small(path) else {
        return true;
    };
    let Ok(settings) = text.parse::<Table>() else {
        return true;
    };
    // What: `and_then(Value::as_table)` goes on only when the key is there and holds a table.
    // Why: a file without `[engine]` or `[storage]` sets nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engine = isTable(settings.engine) ? settings.engine : undefined;
    // ```
    let engine: Option<&Table> = settings.get("engine").and_then(Value::as_table);
    if engine.is_some_and(|table| return any_sets_something(table, &ENGINE_STORAGE_KEYS)) {
        return true;
    }
    let Some(storage) = settings.get("storage").and_then(Value::as_table) else {
        return false;
    };
    if any_sets_something(storage, &STORAGE_KEYS) {
        return true;
    }
    return storage
        .get("options")
        .and_then(Value::as_table)
        .is_some_and(storage_options_move);
}

/// The tests of the configuration file reader.
#[cfg(test)]
#[path = "containers_conf_file_that_moves_storage_tests.rs"]
mod containers_conf_file_that_moves_storage_tests;
