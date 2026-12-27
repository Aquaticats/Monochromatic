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
/// `fn without_comment(line: &str) -> &str` is a line cut before its `#` comment outside quoted strings.
/// Why:
/// A `#` inside a quoted path or list is part of the value,
/// while everything after a bare `#` is a comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutComment(line: string): string { /* scan chars, track quotes and escapes, cut at unquoted # */ }
/// ```
fn without_comment(line: &str) -> &str {
    let mut in_basic: bool = false;
    let mut in_literal: bool = false;
    let mut escaped: bool = false;
    for (at, character) in line.char_indices() {
        if in_basic {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_basic = false;
            }
            continue;
        }
        if in_literal {
            if character == '\'' {
                in_literal = false;
            }
            continue;
        }
        if character == '"' {
            in_basic = true;
        } else if character == '\'' {
            in_literal = true;
        } else if character == '#' {
            return &line[..at];
        }
    }
    return line;
}

/// What:
/// `fn section_of_header(line: &str) -> Option<String>` reads a TOML table header as dotted section names.
/// Why:
/// The same key name means different things in `[containers]`,
/// `[engine]` and `[storage]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sectionOfHeader(line: string): string | undefined { if (!line.startsWith('[')) return undefined; return line.replace(/^\[+/, '').replace(/\]+$/, '').split('.').map(s => s.trim().replace(/^["']|["']$/g, '')).join('.'); }
/// ```
fn section_of_header(line: &str) -> Option<String> {
    if !line.starts_with('[') {
        return None;
    }
    let inside: &str = line.trim_start_matches('[').trim_end_matches(']').trim();
    let mut parts: Vec<String> = Vec::new();
    for part in inside.split('.') {
        let cleaned: &str = part.trim().trim_matches(['"', '\'']);
        parts.push(cleaned.to_string());
    }
    return Some(parts.join("."));
}

/// What:
/// `fn unquoted(value: &str) -> &str` is a TOML value without its surrounding quotes.
/// Why:
/// `""` is an empty string that moves nothing,
/// while `"/elsewhere"` names a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unquoted = (value: string): string => value.length >= 2 && value[0] === value[value.length - 1] && (value[0] === '"' || value[0] === "'") ? value.slice(1, -1) : value;
/// ```
fn unquoted(value: &str) -> &str {
    let bytes: &[u8] = value.as_bytes();
    if bytes.len() >= 2 && bytes[0] == bytes[bytes.len() - 1] {
        let quote: u8 = bytes[0];
        if quote == b'"' || quote == b'\'' {
            return &value[1..value.len() - 1];
        }
    }
    return value;
}

/// What:
/// `fn setting_moves(key: &str, value: &str) -> bool` says whether one key's value moves storage or names a
/// remote.
/// Why:
/// `remote = false`,
/// `transient_store = false`,
/// an empty path and an empty list move nothing;
/// every other value of these keys does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingMoves(key: string, value: string): boolean { const v = unquoted(value.trim()); if (key === 'remote' || key === 'transient_store') return v.toLowerCase() === 'true'; const compact = value.replace(/\s/g, ''); if (compact === '' || compact === '[]' || compact === '{}') return false; return v !== ''; }
/// ```
fn setting_moves(
    key: &str,
    value: &str,
) -> bool {
    let trimmed: &str = value.trim();
    let plain: &str = unquoted(trimmed);
    if key == "remote" || key == "transient_store" {
        return plain.eq_ignore_ascii_case("true");
    }
    let compact: String = trimmed
        .chars()
        .filter(|character| return !character.is_whitespace())
        .collect();
    if compact.is_empty() || compact == "[]" || compact == "{}" {
        return false;
    }
    return !plain.is_empty();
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
///   let text; try { text = readSmall(path); } catch { return true; }
///   let section = '';
///   for (const raw of text.split('\n')) {
///     const line = withoutComment(raw).trim(); if (!line) continue;
///     const header = sectionOfHeader(line); if (header !== undefined) { if (header.startsWith('engine.service_destinations')) return true; section = header; continue; }
///     const at = line.indexOf('='); if (at < 0) continue;
///     const key = line.slice(0, at).trim().replace(/^["']|["']$/g, ''); const value = line.slice(at + 1).trim();
///     if (section === 'engine' && ENGINE_STORAGE_KEYS.includes(key) && settingMoves(key, value)) return true;
///     if (section === 'storage' && STORAGE_KEYS.includes(key) && settingMoves(key, value)) return true;
///     if (section.startsWith('storage.options') && STORAGE_OPTION_KEYS.includes(key) && settingMoves(key, value)) return true;
///   }
///   return false;
/// }
/// ```
pub fn containers_conf_moves_storage(path: &Path) -> bool {
    let Ok(text) = read_small(path) else {
        return true;
    };
    let mut section: String = String::new();
    for raw in text.lines() {
        let line: &str = without_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = section_of_header(line) {
            if header.starts_with("engine.service_destinations") {
                return true;
            }
            section = header;
            continue;
        }
        let Some((key_part, value_part)) = line.split_once('=') else {
            continue;
        };
        let key: &str = key_part.trim().trim_matches(['"', '\'']);
        let value: &str = value_part.trim();
        if section == "engine" && ENGINE_STORAGE_KEYS.contains(&key) && setting_moves(key, value) {
            return true;
        }
        if section == "storage" && STORAGE_KEYS.contains(&key) && setting_moves(key, value) {
            return true;
        }
        if section.starts_with("storage.options")
            && STORAGE_OPTION_KEYS.contains(&key)
            && setting_moves(key, value)
        {
            return true;
        }
    }
    return false;
}

/// The tests of the configuration file reader.
#[cfg(test)]
#[path = "containers_conf_file_that_moves_storage_tests.rs"]
mod containers_conf_file_that_moves_storage_tests;
