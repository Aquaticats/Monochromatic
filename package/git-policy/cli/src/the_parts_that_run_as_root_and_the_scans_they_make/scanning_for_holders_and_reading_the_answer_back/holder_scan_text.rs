//! What:
//!  The text one holder scan's result is written as:
//!  a version line,
//!  the dataset's GUID,
//!  the scan's own nonce,
//!  the source,
//!  the reader's own namespace and its mounts,
//!  one line per holder namespace,
//!  every incomplete read,
//!  and the time,
//!  plus the bound that text is read back within.
//! Why:
//!  A later step carries this answer from the root handler to the account's
//!  wrapper,
//!  so the result is written once as data and read by exactly one grammar
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//! results and ordering",
//!  whose receipts are written the same way).
//!  The GUID and the nonce travel in the file,
//!  never in its name,
//!  so a reader compares them with the request it made and refuses a stale or
//!  foreign answer.
//!  A path is escaped the way the kernel's own mount table escapes it
//!  (`\040` for a space and so on),
//!  and a control character is escaped too,
//!  and so is a character that moves or splits a line,
//!  and every other character,
//!  a letter outside ASCII among them,
//!  is written as itself.
//!  That is how the line about a program that is not this install writes a path as well
//!  (issue 6807),
//!  so the two files spell one path alike,
//!  and a mount point an account names carries no terminal escape sequence or line break,
//!  into the text a later step prints.
//!  A failure's sentence is written with every byte outside printable ASCII
//!  escaped,
//!  so one reason is one line.
//!  A path that is not UTF-8 is carried lossily,
//!  which can only make a mount point compare unequal to a slot and so report
//!  one holder more than another spelling would.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = scan.text(); // 'v1\nkind clone-holder-scan\ndataset 42\n…'
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
    HolderScan,
    MAXIMUM_DETAIL_LINES,
    MAXIMUM_MOUNT_NAMESPACES,
    MAXIMUM_MOUNTS_PER_NAMESPACE,
    MAXIMUM_REFUSED_LINKS_LISTED,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::NONCE_HEX_DIGITS;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// The result's format version,
/// which every reader checks first.
pub const RESULT_VERSION: &str = "v1";

/// The version line's key,
/// which is the version itself and carries no value.
pub const VERSION_KEY: &str = "v1";

/// The result's kind,
/// which tells it from a receipt or a readiness record.
pub const RESULT_KIND: &str = "clone-holder-scan";

/// The word a field with nothing in it carries.
pub const ABSENT_WORD: &str = "none";

/// The keys before the findings,
/// in the order the file holds them.
pub const RESULT_KEYS: &[&str] = &[
    "kind",
    "dataset",
    "nonce",
    "source",
    "own-namespace",
    "namespaces-scanned",
    "own-mounts",
    "holder-namespaces",
    "incomplete-reads",
];

/// The key of the result's last line.
pub const TIME_KEY: &str = "time";

/// The key of one mount of the reader's own namespace.
pub const OWN_MOUNT_KEY: &str = "own-mount";

/// The key of one mount of a holder namespace.
pub const HOLDER_KEY: &str = "holder";

/// The key of one read the scan could not complete.
pub const INCOMPLETE_KEY: &str = "incomplete";

/// The digits a `u64` mount count takes,
/// which is `u64::MAX`'s own width.
pub const MAXIMUM_DECIMAL_DIGITS: usize = 20;

/// The bound one namespace identity is written within.
/// Why:
///  The kernel writes a mount namespace as `mnt:[<inode>]`,
///  and the bound leaves room for a number wider than any inode it holds.
pub const MAXIMUM_NAMESPACE_BYTES: usize = 32;

/// The bound one path is written within,
/// which is the kernel's `PATH_MAX` without its terminator.
pub const MAXIMUM_PATH_BYTES: usize = 4095;

/// The bound one dataset name is written within,
/// which is OpenZFS's own dataset-name bound.
pub const MAXIMUM_SOURCE_BYTES: usize = 255;

/// The bound one time is written within:
/// the date,
/// the second,
/// nine fraction digits and the offset.
pub const MAXIMUM_TIME_BYTES: usize = 35;

/// The bound one incomplete read's own sentence is written within,
/// which is the scan's own reason bound and its cut marker.
pub const MAXIMUM_REASON_BYTES: usize = 320;

/// The bound one cause's word is written within.
pub const MAXIMUM_KIND_BYTES: usize = 32;

/// How many bytes a key,
/// its separator and the longest value on its line take.
const fn line_bytes(
    key: &str,
    bound: usize,
) -> usize {
    return key.len() + 1 + bound;
}

/// The most bytes one mount's three fields take.
const fn mount_bytes() -> usize {
    return MAXIMUM_DECIMAL_DIGITS + 1 + MAXIMUM_PATH_BYTES + 1 + MAXIMUM_PATH_BYTES;
}

/// The most bytes one holder line takes:
/// its key,
/// the namespace,
/// the task and as many mounts as one namespace's line may carry.
const fn held_line_bytes() -> usize {
    return line_bytes(
        HOLDER_KEY,
        MAXIMUM_NAMESPACE_BYTES
            + 1
            + MAXIMUM_PATH_BYTES
            + MAXIMUM_MOUNTS_PER_NAMESPACE * (1 + mount_bytes()),
    );
}

/// The most bytes one own-mount line takes.
const fn own_mount_line_bytes() -> usize {
    return line_bytes(OWN_MOUNT_KEY, mount_bytes());
}

/// The most bytes one incomplete read's line takes.
const fn incomplete_line_bytes() -> usize {
    return line_bytes(
        INCOMPLETE_KEY,
        MAXIMUM_KIND_BYTES
            + 1
            + MAXIMUM_NAMESPACE_BYTES
            + 1
            + MAXIMUM_PATH_BYTES
            + 1
            + MAXIMUM_REASON_BYTES,
    );
}

/// The header's own bytes:
/// the version line and every key of `RESULT_KEYS` and the time.
const fn header_bytes() -> usize {
    return RESULT_VERSION.len()
        + 1
        + line_bytes(RESULT_KEYS[0], RESULT_KIND.len())
        + line_bytes(RESULT_KEYS[1], MAXIMUM_DECIMAL_DIGITS)
        + line_bytes(RESULT_KEYS[2], NONCE_HEX_DIGITS)
        + line_bytes(RESULT_KEYS[3], MAXIMUM_SOURCE_BYTES)
        + line_bytes(RESULT_KEYS[4], MAXIMUM_NAMESPACE_BYTES)
        + line_bytes(RESULT_KEYS[5], MAXIMUM_DECIMAL_DIGITS)
        + line_bytes(RESULT_KEYS[6], MAXIMUM_DECIMAL_DIGITS)
        + line_bytes(RESULT_KEYS[7], MAXIMUM_DECIMAL_DIGITS)
        + line_bytes(RESULT_KEYS[8], MAXIMUM_DECIMAL_DIGITS)
        + line_bytes(TIME_KEY, MAXIMUM_TIME_BYTES)
        + RESULT_KEYS.len()
        + 1;
}

/// What:
///  The largest result a reader accepts,
///  derived from the scan's own bounds and the bound of every field the writer
///  fills.
/// Why:
///   A file bound typed in beside the scan's own limits can fall below what the
///  scan writes,
///  and then a result the writer wrote is one the reader refuses.
///  Derived this way every result the writer builds fits,
///  and a control proves a result round-trips.
///  The refused links' lines are a term of their own,
///  because their bound is their own,
///  and the one line that bound adds is the +1 beside it.
pub const MAXIMUM_RESULT_BYTES: usize = header_bytes()
    + MAXIMUM_DETAIL_LINES * held_line_bytes()
    + (MAXIMUM_DETAIL_LINES + MAXIMUM_MOUNT_NAMESPACES + 2) * incomplete_line_bytes()
    + (MAXIMUM_REFUSED_LINKS_LISTED + 1) * incomplete_line_bytes()
    + 2 * own_mount_line_bytes();

/// What:
///  One path as a field with no spaces or control characters in it,
///  escaped the way the kernel's own mount table escapes one.
///  Every other character,
///  a letter outside ASCII among them,
///  is written as itself.
/// Why:
///   One mount point is one field,
///  so a line's fields can be split on a space,
///  and a reader that wants the path back decodes it exactly as it decodes
///  `mountinfo`'s.
///  A control character is escaped too,
///  and a character that moves or splits the line,
///  because an account names its own mount points and a terminal reads what is
///  printed at it:
///  an escape sequence on the mode's output is the account's,
///  not the
///  handler's,
///  and never reaches the writer.
///  Every other character outside ASCII is written as itself,
///  which is how the line about a program that is not this install writes it
///  (issue 6807).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const field = escapePath('/a b'); // '/a\\040b'
/// ```
pub fn escape_path(path: &Path) -> String {
    return escape_field(path.as_os_str().as_bytes());
}

/// One namespace identity or dataset name as one field.
pub fn escape_text(text: &str) -> String {
    return escape_field(text.as_bytes());
}

/// One path as text,
/// decoded exactly as a mount table's field is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = unescapePath('/a\\040b'); // '/a b'
/// ```
pub fn unescape_path(text: &str) -> PathBuf {
    return PathBuf::from(OsStr::from_bytes(
        crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::unmangle_octal(text.as_bytes()).as_slice(),
    ));
}

/// One dataset name or namespace as text,
/// decoded exactly as a mount table's field is.
pub fn unescape_text(text: &str) -> String {
    return String::from_utf8_lossy(
        crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::unmangle_octal(text.as_bytes()).as_slice(),
    )
    .into_owned();
}

/// What:
///  Whether one character moves or splits the line,
///  while showing nothing of its own:
///  a direction override,
///  one of the marks and isolates that go with it,
///  and a Unicode line or paragraph separator.
/// Why:
///  A field is a name the account chose,
///  and this text is one a person reads on a terminal.
///  Such a character would reverse the order of the rest of the line,
///  or start a line inside it.
///  Every other character outside ASCII is an ordinary one and is written as itself,
///  so the escape refuses only what would rewrite the line.
///  It stands in this file,
///  beside the field it escapes,
///  and not in the service's line,
///  which keeps the same list.
///  This file is the spelling's home,
///  which `SPEC.md` names where the scan's result and its reader are described.
///  The two files are that one spelling's two writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actsOnALine = (c: string): boolean => /[\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069\u2028\u2029]/.test(c);
/// ```
fn acts_on_the_line(character: char) -> bool {
    return matches!(
        character,
        // A line or a paragraph separator: it starts a line this route did not write.
        '\u{2028}' | '\u{2029}'
            // An embedding, an override or an isolate, and the mark that ends one:
            // it reverses the order the text after it is shown in.
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
            // The marks that write a direction and show no character of their own.
            | '\u{061c}' | '\u{200e}' | '\u{200f}'
    );
}

/// What:
///  One byte string as one field a line can carry:
///  a space as `\040`,
///  a backslash as `\134`,
///  a control character and a character that moves or splits the line as the
///  three octal digits of each byte it is written with,
///  and every other character as itself,
///  a letter outside ASCII among them.
/// Why:
///  A field is one name in one line,
///  so a reader splits a line on a space and decodes each field as `mountinfo`'s,
///  and a name may not end its field or its line.
///  A name that is not UTF-8 is carried lossily,
///  with each byte that forms no character replaced,
///  because a line holds characters and this route writes one field per name
///  (issue 6901,
///  and the same rule as the service's line,
///  issue 6807).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const field = (bytes: Uint8Array) => [...new TextDecoder().decode(bytes)].map((c) => c === ' ' ? '\\040' : c === '\\' ? '\\134' : isControl(c) || actsOnALine(c) ? [...Buffer.from(c, 'utf8')].map((b) => '\\' + b.toString(8).padStart(3, '0')).join('') : c).join('');
/// ```
fn escape_field(bytes: &[u8]) -> String {
    // What: the field's bytes as text, with the bytes that are not UTF-8 replaced rather than refused.
    // Why:  a line holds characters, and a name this route cannot read as text is still a name a person may
    //       recognize by its readable part,
    //       and the module doc states that loss as this spelling's limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(bytes); // invalid sequences become U+FFFD
    // ```
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    // What: the field being built, with room for the text as it stands.
    // Why:  every character a line cannot carry is replaced here, so a caller can put the field on one line,
    //       and every other character travels whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let escaped = '';
    // ```
    let mut escaped: String = String::with_capacity(text.len());
    // What: one character of the field.
    // Why:  each is judged alone, because one space or one escape character anywhere in the name is the hazard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { /* judge it below */ }
    // ```
    for character in text.chars() {
        match character {
            // A space ends the field a reader splits on, so it is written as its octal escape.
            ' ' => escaped.push_str("\\040"),
            // A backslash would read as the start of an escape, so it is written as one too.
            '\\' => escaped.push_str("\\134"),
            // What: every control character, the terminal's escape among them, and every character that moves
            //       or splits the line, as the three octal digits of each byte it is written with.
            // Why:  such a character would end the line, drive the terminal that shows it, or put the rest of the
            //       text in a place this route did not write it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // isControl(c) || actsOnALine(c) ? bytesOf(c).map((b) => '\\' + b.toString(8).padStart(3, '0')).join('') : c
            // ```
            control if control.is_control() || acts_on_the_line(control) => {
                for byte in control.to_string().as_bytes() {
                    escaped.push_str(format!("\\{byte:03o}").as_str());
                }
            }
            // What: a character of the name itself, a letter outside ASCII among them, as that character.
            // Why:  written as its bytes read as characters it would name another path,
            //       and a person copying or recognizing the name needs the character the folder is named with.
            other => escaped.push(other),
        }
    }
    return escaped;
}

/// One failure's sentence as the last field of its line.
/// Why:
///  A reason is the last field,
///  so a space in it is harmless,
///  while a newline or a control byte would end or corrupt the line;
///  every byte outside printable ASCII is written as its hexadecimal escape.
fn printable_reason(reason: &str) -> String {
    let mut shown: String = String::with_capacity(reason.len());
    for byte in reason.bytes() {
        if byte.is_ascii_graphic() || byte == b' ' {
            shown.push(char::from(byte));
            continue;
        }
        shown.push_str(format!("\\x{byte:02x}").as_str());
    }
    return shown;
}

/// One mount's three fields,
/// which every line that names a mount ends with.
fn mount_fields(
    mount: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount
) -> String {
    return format!(
        "{} {} {}",
        mount.mount_id,
        escape_path(mount.root.as_path()),
        escape_path(mount.mount_point.as_path())
    );
}

/// One namespace's mounts as one line:
/// the namespace,
/// the thread its table came from and the mount's own three fields for each
/// mount it holds.
/// Why:
///  One namespace is one holder however many mounts of the clone it holds,
///  so one line per namespace keeps the count on the line above it the number
///  of lines that follow,
///  and the mount fields are three per mount with no spaces in them.
fn namespace_line(
    holder: &NamespaceHolder,
    key: &str,
) -> String {
    let namespace: String = escape_text(holder.namespace());
    let task: String = escape_path(holder.task.as_path());
    let mut line: String = format!("{key} {namespace} {task}");
    for mount in &holder.mounts {
        line.push(' ');
        line.push_str(mount_fields(mount).as_str());
    }
    return line;
}

/// One incomplete read as the result's line.
fn incomplete_line(read: &IncompleteRead) -> String {
    let kind: &str = read.kind();
    let namespace: String = read
        .namespace()
        .map_or(String::from(ABSENT_WORD), escape_text);
    let task: String = match read.task() {
        Some(path) => escape_path(path),
        None => String::from(ABSENT_WORD),
    };
    return match read {
        IncompleteRead::Listing {
            proc_root,
            reason,
        } => {
            format!(
                "{INCOMPLETE_KEY} {kind} {} {}",
                escape_path(proc_root.as_path()),
                printable_reason(reason.as_str())
            )
        }
        IncompleteRead::NamespaceLinkUnreadable {
            thread,
            reason,
        } => {
            format!(
                "{INCOMPLETE_KEY} {kind} {} {}",
                escape_path(thread.as_path()),
                printable_reason(reason.as_str())
            )
        }
        IncompleteRead::RefusedLinksPastTheBound {
            counted,
            bound,
        } => format!("{INCOMPLETE_KEY} {kind} {counted} {bound}"),
        IncompleteRead::TaskEnded {
            reason,
            ..
        }
        | IncompleteRead::TableUnreadable {
            reason,
            ..
        } => {
            format!(
                "{INCOMPLETE_KEY} {kind} {namespace} {task} {}",
                printable_reason(reason.as_str())
            )
        }
        IncompleteRead::NoLiveMember {
            tasks_tried,
            reason,
            ..
        } => format!(
            "{INCOMPLETE_KEY} {kind} {namespace} {tasks_tried} {}",
            printable_reason(reason.as_str())
        ),
        IncompleteRead::NoTaskAtTheNamespaceRoot {
            ..
        } => format!("{INCOMPLETE_KEY} {kind} {namespace}"),
        IncompleteRead::NamespacesPastTheBound {
            bound,
        }
        | IncompleteRead::DetailsPastTheBound {
            bound,
        } => format!("{INCOMPLETE_KEY} {kind} {bound}"),
        IncompleteRead::MountsPastTheBound {
            bound,
            ..
        } => format!("{INCOMPLETE_KEY} {kind} {namespace} {bound}"),
    };
}

/// What:
///  Whether a time is one this result carries.
/// Why:
///  The reader checks the time rather than trusting it,
///  so a hand-written or foreign file is refused at that line.
pub fn is_a_result_time(text: &str) -> bool {
    return text.len() <= MAXIMUM_TIME_BYTES && instant_of_iso(text).is_some();
}

impl HolderScan {
    /// The file's whole text,
    /// its final newline included.
    pub fn text(&self) -> String {
        let own_namespace: String = self
            .own_namespace
            .as_deref()
            .map_or(String::from(ABSENT_WORD), escape_text);
        let mut lines: Vec<String> = vec![
            String::from(VERSION_KEY),
            format!("kind {RESULT_KIND}"),
            format!("dataset {}", self.dataset.file_name()),
            format!("nonce {}", self.nonce.as_str()),
            format!("source {}", escape_text(self.source.as_str())),
            format!("own-namespace {own_namespace}"),
            format!("namespaces-scanned {}", self.namespaces_scanned),
            format!("own-mounts {}", self.own_mounts.len()),
        ];
        for mount in &self.own_mounts {
            lines.push(format!("{OWN_MOUNT_KEY} {}", mount_fields(mount)));
        }
        lines.push(format!("holder-namespaces {}", self.holders.len()));
        for holder in &self.holders {
            lines.push(namespace_line(holder, HOLDER_KEY));
        }
        lines.push(format!("incomplete-reads {}", self.incomplete.len()));
        for read in &self.incomplete {
            lines.push(incomplete_line(read));
        }
        lines.push(format!("{TIME_KEY} {}", self.time));
        return format!("{}\n", lines.join("\n"));
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "holder_scan_text_tests.rs"]
mod tests;
