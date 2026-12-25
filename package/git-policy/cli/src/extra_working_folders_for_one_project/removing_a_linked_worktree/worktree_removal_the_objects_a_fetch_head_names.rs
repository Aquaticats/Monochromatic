//! What:
//!  The objects the lines of a worktree's `FETCH_HEAD` name,
//!  read the way Git 2.56.1 writes them in `builtin/fetch.c`'s `append_fetch_head`.
//! Why:
//!  A line `FETCH_HEAD` holds names an object that a removal deletes the only name of,
//!  and that is a reason to keep the worktree when the object came from a path on this computer,
//!  because the other place may be gone.
//!  A line fetched from a network remote is no reason for a landed worktree's removal:
//!  fetching it again costs nothing.
//!  A line this build cannot read or understand keeps the worktree as before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = objectsAFetchHeadNames(text, remoteFetchIsNoReason); // throws the reason nothing was proven
//! ```

// What:     `use super::worktree_removal_what_a_record_holds::{as_git_prints_an_object_name, is_an_object_name};`
//           imports the case Git prints an object name in and whether one word has that shape.
// Why:      A `FETCH_HEAD` line's first field is an object name under either hash Git writes, so no second shape
//           reader is written here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asGitPrintsAnObjectName, isAnObjectName } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::{
    as_git_prints_an_object_name,
    is_an_object_name,
};

/// What:
///  Where an address in a `FETCH_HEAD` line names its object:
///  on this computer,
///  over the network,
///  or in a form this build cannot understand.
/// Why:
///  Only the first keeps a landed worktree,
///  because the place it names may be gone;
///  the second does not,
///  because the object can be fetched again;
///  and the third keeps it,
///  because a line that cannot be understood may name anything.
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
    /// which keeps the worktree.
    Unknown,
}

/// What:
///  The object names a `FETCH_HEAD` file holds that count as names dying with a worktree.
/// Why:
///  Git writes every line as `<object name> TAB <marker> TAB <note><address>`,
///  where the marker is empty or `not-for-merge`,
///  and the note ends in ` of ` before the address unless the fetched ref was `HEAD`.
///  A landed worktree ignores a line whose address is a network remote when `remote_fetch_is_no_reason` is true,
///  keeps every line whose address is a path on this computer,
///  and keeps the worktree when a line cannot be understood.
///  The words a refused read answers name only the line's place in the file,
///  never the address,
///  so no password an address holds can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectsAFetchHeadNames(text: Uint8Array, remoteFetchIsNoReason: boolean): string[]; // throws the reason
/// ```
pub(super) fn objects_a_fetch_head_names(
    text: &[u8],
    remote_fetch_is_no_reason: bool,
) -> Result<Vec<String>, String> {
    // What:     `std::str::from_utf8(text)` reads the bytes as text, or answers the byte that is none.
    // Why:      a file that is not text cannot be split into Git's lines at all, so the worktree stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = decoder.decode(text);
    // ```
    let Ok(decoded) = std::str::from_utf8(text) else {
        return Err(String::from(
            "holds bytes that are not text, so nothing proves which commit it holds",
        ));
    };
    let mut names: Vec<String> = Vec::new();
    for (index, line) in decoded.lines().enumerate() {
        let line_number: usize = index + 1;
        // What:     one line's three tabs-separated parts, or the reason it cannot be understood.
        // Why:      every part decides whether the object it names counts or the worktree must stay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = parseFetchHeadLine(line);
        // ```
        let parsed: ParsedFetchHeadLine = parse_fetch_head_line(line, line_number)?;
        if remote_fetch_is_no_reason
            && matches!(parsed.address, AddressKind::NetworkRemote)
        {
            continue;
        }
        names.push(parsed.object);
    }
    // What:     the object names the understood lines hold, in the order the file wrote them.
    // Why:      the caller asks Git whether any of them is named by nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return Ok(names);
}

/// What:
///  One understood `FETCH_HEAD` line:
///  the object name Git wrote for it and where its address points.
/// Why:
///  Both decisions of a line are read once,
///  so the name and the source cannot come from different lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedFetchHeadLine = { object: string; address: AddressKind };
/// ```
struct ParsedFetchHeadLine {
    /// The object the line names,
    /// as Git prints it.
    object: String,
    /// Where the line's address points.
    address: AddressKind,
}

/// What:
///  One line of Git's `FETCH_HEAD` format,
///  or the reason it cannot be understood.
/// Why:
///  Git 2.56.1 writes `<object>TAB<marker>TAB<note><address>` in `builtin/fetch.c`'s `append_fetch_head`,
///  with `<marker>` empty or `not-for-merge`,
///  and a line of any other shape may name a commit this build cannot see,
///  so it keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFetchHeadLine(line: string, lineNumber: number): ParsedFetchHeadLine; // throws
/// ```
fn parse_fetch_head_line(
    line: &str,
    line_number: usize,
) -> Result<ParsedFetchHeadLine, String> {
    // What:     `split_once('\t')` splits at the first tab into the object name and the rest.
    // Why:      the object name is Git's first field, and a line without a tab is no line Git writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [object, afterObject] = splitOnce(line, '\t');
    // ```
    let Some((object, after_object)) = line.split_once('\t') else {
        return Err(unreadable_line(line_number));
    };
    // What:     the marker and the note-and-address are the two remaining fields.
    // Why:      Git always writes a second tab, whether or not a marker stands between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [marker, noteAndAddress] = splitOnce(afterObject, '\t');
    // ```
    let Some((marker, note_and_address)) = after_object.split_once('\t') else {
        return Err(unreadable_line(line_number));
    };
    if !is_an_object_name(object) || object.bytes().all(|byte| return byte == b'0') {
        return Err(unreadable_line(line_number));
    }
    if !marker.is_empty() && marker != "not-for-merge" {
        return Err(unreadable_line(line_number));
    }
    // What:     the address after Git's note, or nothing when the note itself cannot be read.
    // Why:      only the address decides whether the line's object counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressAfterNote(noteAndAddress);
    // ```
    let Some(address) = address_after_note(note_and_address) else {
        return Err(unreadable_line(line_number));
    };
    // What:     the address's kind, or the reason a form this build does not know keeps the worktree.
    // Why:      a network remote is no reason for a landed worktree and a local path is, while an unknown form is not guessed at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = kindOfFetchHeadAddress(address);
    // ```
    let address_kind: AddressKind = kind_of_a_fetch_head_address(address);
    if matches!(address_kind, AddressKind::Unknown) {
        return Err(unreadable_line(line_number));
    }
    // What:     one parsed line, its object in Git's lower-case spelling and its address's kind.
    // Why:      the caller compares the object against Git's own printed names and decides from the kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { object: asGitPrintsAnObjectName(object), address: kind };
    // ```
    return Ok(ParsedFetchHeadLine {
        object: as_git_prints_an_object_name(object),
        address: address_kind,
    });
}

/// What:
///  The sentence fragment a line no build can read says.
/// Why:
///  it names only the line's place in the file,
///  so an address with a password never reaches a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadableLine = (lineNumber: number) => `line ${lineNumber} cannot be understood, so nothing proves which commit it holds`;
/// ```
fn unreadable_line(line_number: usize) -> String {
    return format!(
        "line {line_number} cannot be understood, so nothing proves which commit it holds"
    );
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
    const NOTE_PREFIXES: &[&str] = &[
        "remote-tracking branch '",
        "branch '",
        "tag '",
        "'",
    ];
    for prefix in NOTE_PREFIXES {
        if let Some(after_quote) = note_and_address.strip_prefix(prefix) {
            let Some((_, address)) = after_quote.split_once("' of ") else {
                return None;
            };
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
///  Any other scheme or form is unknown and keeps the worktree.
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
        if bytes[0].is_ascii_alphabetic()
            && matches!(after_colon, Some(b'/') | Some(b'\\'))
        {
            return AddressKind::LocalPath;
        }
    }
    // What:     whether the colon starts `://`, which makes the part before it a URL scheme.
    // Why:      only schemes Git fetches over the network are safe for a landed worktree; another scheme is unknown.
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
            "http" | "https" | "ssh" | "git" | "git+ssh" | "ssh+git" => {
                AddressKind::NetworkRemote
            }
            _ => AddressKind::Unknown,
        };
    }
    // What:     whether the colon starts `::`, which names an external transport helper rather than an scp remote.
    // Why:      an external helper may run a local program, so its address is not understood as a network or local source.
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
