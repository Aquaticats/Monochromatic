//! What:
//!  A worktree's `FETCH_HEAD` bytes with the lines proven to come from a network remote taken out,
//!  when a landed removal asks for that.
//! Why:
//!  A line fetched from a network remote is no reason for a landed worktree's removal:
//!  fetching that commit again costs nothing.
//!  Every other byte,
//!  including a line whose shape or address is unknown and bytes that are not text,
//!  stays and reaches the same object-name question as before,
//!  so no unreadable line can refuse a removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const filtered = fetchHeadWithoutNetworkRemotes(text, remoteFetchIsNoReason);
//! ```

// What:     `use super::worktree_removal_what_a_record_holds::is_an_object_name;`
//           imports whether one word has the shape of a Git object name.
// Why:      A `FETCH_HEAD` line's first field is an object name under either hash Git writes,
//           and an unknown shape is not proven to be a network line.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isAnObjectName } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::is_an_object_name;

/// What:
///  Where an address in a `FETCH_HEAD` line names its object:
///  on this computer,
///  over the network,
///  or in a form this build cannot understand.
/// Why:
///  Only the network remote is a line a landed removal drops;
///  every other kind stays for the object-name question,
///  because a line that cannot be understood proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddressKind = 'local-path' | 'network-remote' | 'unknown';
/// ```
enum AddressKind {
    /// A path on this computer:
    /// `.`,
    /// a folder,
    /// an absolute path or `file://`.
    LocalPath,
    /// A remote Git reaches over the network:
    /// `https://`,
    /// `ssh://`,
    /// `git://` or the scp form.
    NetworkRemote,
    /// A form this build does not understand,
    /// which stays.
    Unknown,
}

/// What:
///  The bytes of `FETCH_HEAD` with its proven network-remote lines removed when the flag is set.
/// Why:
///  With the flag off a fetch from any place counts as before;
///  with the flag on only a line Git wrote and this build proves came from a network remote is dropped.
///  Everything else is copied byte for byte,
///  including unknown lines and bytes that are not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fetchHeadWithoutNetworkRemotes(text: Uint8Array, remoteFetchIsNoReason: boolean): Uint8Array {
///   if (!remoteFetchIsNoReason) return text;
///   return lines(text).filter((line) => !isProvenNetworkRemoteLine(line)).join();
/// }
/// ```
pub(super) fn fetch_head_without_network_remotes(
    text: &[u8],
    remote_fetch_is_no_reason: bool,
) -> Vec<u8> {
    if !remote_fetch_is_no_reason {
        return text.to_vec();
    }
    let mut kept: Vec<u8> = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|byte| return *byte == b'\n') {
        if line_is_a_proven_network_remote(line) {
            continue;
        }
        kept.extend_from_slice(line);
    }
    return kept;
}

/// What:
///  Whether one byte line is a `FETCH_HEAD` line proven to come from a network remote.
/// Why:
///  A line that is not text,
///  is not Git's shape,
///  or has an unknown address proves nothing and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineIsAProvenNetworkRemote(line: Uint8Array): boolean {
///   const text = decodeOrUndefined(line); return text === undefined ? false : parse(text) === 'network-remote';
/// }
/// ```
fn line_is_a_proven_network_remote(line: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(line) else {
        return false;
    };
    let without_line_end: &str = text.strip_suffix('\n').unwrap_or(text);
    let without_carriage_return: &str = without_line_end
        .strip_suffix('\r')
        .unwrap_or(without_line_end);
    return matches!(
        parse_fetch_head_line(without_carriage_return),
        Some(AddressKind::NetworkRemote)
    );
}

/// What:
///  One line of Git's `FETCH_HEAD` format's address kind,
///  or nothing when the line is not in a shape Git writes.
/// Why:
///  Git 2.56.1 writes `<object>TAB<marker>TAB<note><address>` in `builtin/fetch.c`'s `append_fetch_head`,
///  with `<marker>` empty or `not-for-merge`,
///  and a line of any other shape is not proven to be a network remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFetchHeadLine(line: string): AddressKind | undefined; // undefined when not Git's shape
/// ```
fn parse_fetch_head_line(line: &str) -> Option<AddressKind> {
    // What:     `split_once('\t')` splits at the first tab into the object name and the rest.
    // Why:      the object name is Git's first field, and a line without a tab is no line Git writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [object, afterObject] = splitOnce(line, '\t');
    // ```
    let (object, after_object) = line.split_once('\t')?;
    // What:     the marker and the note-and-address are the two remaining fields.
    // Why:      Git always writes a second tab, whether or not a marker stands between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [marker, noteAndAddress] = splitOnce(afterObject, '\t');
    // ```
    let (marker, note_and_address) = after_object.split_once('\t')?;
    if !is_an_object_name(object) || object.bytes().all(|byte| return byte == b'0') {
        return None;
    }
    if !marker.is_empty() && marker != "not-for-merge" {
        return None;
    }
    // What:     the address after Git's note, or nothing when the note itself cannot be read.
    // Why:      only the address can prove the line came from a network remote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressAfterNote(noteAndAddress);
    // ```
    let address: &str = address_after_note(note_and_address)?;
    // What:     the address's kind.
    // Why:      only a proven network remote lets a landed removal drop the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kindOfFetchHeadAddress(address);
    // ```
    return Some(kind_of_a_fetch_head_address(address));
}

/// What:
///  The address part of a `FETCH_HEAD` line's note-and-address field,
///  or nothing when the note is not in a shape Git writes.
/// Why:
///  Git writes `branch '<name>' of <address>`,
///  `tag '<name>' of <address>`,
///  `remote-tracking branch '<name>' of <address>` or `'<name>' of <address>`,
///  and for a fetched `HEAD` it writes the address alone after the second tab.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressAfterNote(text: string): string | undefined {
///   for (const prefix of ["remote-tracking branch '", "branch '", "tag '", "'"]) {
///     if (text.startsWith(prefix)) return text.slice(prefix.length).split("' of ")[1];
///   }
///   return text === '' ? undefined : text;
/// }
/// ```
fn address_after_note(note_and_address: &str) -> Option<&str> {
    const NOTE_PREFIXES: &[&str] = &["remote-tracking branch '", "branch '", "tag '", "'"];
    for prefix in NOTE_PREFIXES {
        if let Some(after_quote) = note_and_address.strip_prefix(prefix) {
            let (_, address) = after_quote.split_once("' of ")?;
            if address.is_empty() {
                return None;
            }
            return Some(address);
        }
    }
    if note_and_address.is_empty() {
        return None;
    }
    return Some(note_and_address);
}

/// What:
///  Where a `FETCH_HEAD` line's address points,
///  following the URL rules Git 2.56.1 keeps in `url.c` and `remote.c`.
/// Why:
///  `file://`,
///  a path without a colon,
///  and a path whose slash comes before its colon name something on this computer.
///  A scheme Git fetches over the network names something fetching can bring again.
///  The scp-like form has its colon before any slash,
///  and Git's `transport_anonymize_url` strips its user name,
///  so both `git@host:path` and `host:path` are read as that form.
///  Any other scheme or form is unknown and not proven network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOfFetchHeadAddress(address: string): AddressKind { ... }
/// ```
fn kind_of_a_fetch_head_address(address: &str) -> AddressKind {
    if address.starts_with("file://") {
        return AddressKind::LocalPath;
    }
    // What:     where the address's first colon and first slash stand.
    // Why:      their order tells a URL or scp-like remote from a local path that holds a colon after a slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const colon = address.indexOf(':'); const slash = address.indexOf('/');
    // ```
    let colon: Option<usize> = address.find(':');
    let slash: Option<usize> = address.find('/');
    let Some(colon_at) = colon else {
        return AddressKind::LocalPath;
    };
    let colon_before_slash: bool = match slash {
        Some(slash_at) => colon_at < slash_at,
        None => true,
    };
    if !colon_before_slash {
        return AddressKind::LocalPath;
    }
    // What:     a one-letter drive name before a slash is a Windows local path, which Git's `has_dos_drive_prefix` reads.
    // Why:      it has a colon before its slash but names this computer, not a remote host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (colonAt === 1 && /^[A-Za-z][\/\\]/.test(address)) return 'local-path';
    // ```
    if colon_at == 1 {
        let bytes: &[u8] = address.as_bytes();
        let after_colon: Option<u8> = bytes.get(2).copied();
        if bytes[0].is_ascii_alphabetic() && matches!(after_colon, Some(b'/') | Some(b'\\')) {
            return AddressKind::LocalPath;
        }
    }
    // What:     whether the colon starts `://`, which makes the part before it a URL scheme.
    // Why:      only schemes Git fetches over the network are proven network remotes; another scheme is unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (address.slice(colonAt).startsWith('://')) { ... }
    // ```
    if address[colon_at..].starts_with("://") {
        // What:     the scheme in small letters, so the match ignores the case Git ignores.
        // Why:      Git's URL parsing treats `HTTPS://` as `https://`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scheme = address.slice(0, colonAt).toLowerCase();
        // ```
        let scheme: String = address[..colon_at].to_ascii_lowercase();
        return match scheme.as_str() {
            "http" | "https" | "ssh" | "git" | "git+ssh" | "ssh+git" => AddressKind::NetworkRemote,
            _ => AddressKind::Unknown,
        };
    }
    // What:     whether the colon starts `::`, which names an external transport helper rather than an scp remote.
    // Why:      an external helper may run a local program, so its address is not proven network.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (address.slice(colonAt).startsWith('::')) return 'unknown';
    // ```
    if address[colon_at..].starts_with("::") {
        return AddressKind::Unknown;
    }
    return AddressKind::NetworkRemote;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_the_objects_a_fetch_head_names_tests.rs"]
mod tests;
