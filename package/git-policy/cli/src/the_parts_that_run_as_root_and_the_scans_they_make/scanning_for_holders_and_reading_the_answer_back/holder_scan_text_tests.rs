//! What:
//!  Controls of the result's text:
//!  a mount point with a space in it stays one field,
//!  a failure's sentence with a line break in it stays one line,
//!  the reader's own namespace with nothing in it is the absent word,
//!  and every result the scan writes fits the bound its reader checks first.
//! Why:
//!  A path with a space is a folder a person may make,
//!  and a reason is the kernel's own sentence,
//!  so the text has to carry both without letting either end a field.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(escapePath('/a b')).toBe('/a\\040b');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use super::super::holder_scan::HolderScan;
use super::super::holder_scan_parse::parse_holder_scan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use super::{
    ABSENT_WORD,
    MAXIMUM_RESULT_BYTES,
    RESULT_KIND,
    RESULT_VERSION,
    TIME_KEY,
    escape_path,
    is_a_result_time,
    unescape_path,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// The time every fixture result carries.
const TIME: &str = "2026-11-22T16:00:00-05:00";

/// One result with one namespace holding the dataset,
/// which each control here extends.
fn one_scan() -> HolderScan {
    return HolderScan {
        dataset: DatasetGuid::parse("42").expect("the fixture GUID is canonical"),
        source: String::from("zpcachyos/nosnap/clones/one"),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff")
            .expect("the fixture nonce is one"),
        own_namespace: Some(String::from("mnt:[7]")),
        namespaces_scanned: 2,
        own_mounts: Vec::new(),
        holders: vec![NamespaceHolder {
            namespace: String::from("mnt:[9]"),
            task: PathBuf::from("/proc/21"),
            mounts: vec![HeldMount {
                mount_id: 42,
                root: PathBuf::from("/"),
                mount_point: PathBuf::from("/srv/holder"),
            }],
        }],
        incomplete: Vec::new(),
        time: String::from(TIME),
    };
}

/// One path with every byte a line cannot carry written as its escape,
/// and read back exactly.
#[test]
fn a_path_with_a_space_in_it_stays_one_field() {
    let awkward: PathBuf = PathBuf::from(control_home("user", "two words/back\\slash"));
    let escaped: String = escape_path(awkward.as_path());
    assert_eq!(
        escaped,
        format!("{}\\040words/back\\134slash", control_home("user", "two"))
    );
    assert!(!escaped.contains(' '));
    assert_eq!(unescape_path(escaped.as_str()), awkward);
}

/// A reason with a line break and a control byte stays one line,
/// and the result holds one incomplete line for it.
#[test]
fn a_reason_with_a_line_break_stays_one_line() {
    let mut scan: HolderScan = one_scan();
    scan.incomplete.push(IncompleteRead::TableUnreadable {
        namespace: String::from("mnt:[9]"),
        task: PathBuf::from("/proc/21"),
        reason: String::from("Permission denied\nsecond line\twith a tab"),
    });
    let text: String = scan.text();
    assert!(text.contains("\\x0a"), "{text}");
    assert!(text.contains("\\x09"), "{text}");
    assert_eq!(
        text.lines()
            .filter(|line| return line.starts_with("incomplete "))
            .count(),
        1
    );
}

/// The absent word carries a namespace the reader could not name,
/// and the time is checked as a time.
#[test]
fn an_unknown_namespace_is_the_absent_word_and_the_time_is_checked() {
    let mut scan: HolderScan = one_scan();
    scan.own_namespace = None;
    let text: String = scan.text();
    assert!(
        text.contains(format!("own-namespace {ABSENT_WORD}").as_str()),
        "{text}"
    );
    assert!(is_a_result_time(scan.time.as_str()));
    assert!(!is_a_result_time("yesterday"));
}

/// Every result a scan can write fits the bound its reader checks first,
/// and its first and last lines are the version and the time.
#[test]
fn a_result_fits_the_bound_its_reader_checks() {
    let scan: HolderScan = one_scan();
    let text: String = scan.text();
    assert!(
        text.len() <= MAXIMUM_RESULT_BYTES,
        "{} > {MAXIMUM_RESULT_BYTES}",
        text.len()
    );
    assert_eq!(text.lines().next(), Some(RESULT_VERSION));
    assert!(text.contains(format!("kind {RESULT_KIND}").as_str()));
    assert!(
        text.trim_end()
            .ends_with(format!("{TIME_KEY} {TIME}").as_str()),
        "{text}"
    );
}

/// What:
///  One scan whose only holder keeps the clone at `mount_point`,
///  and the text it writes.
/// Why:
///  Each control below differs from the others in one path,
///  so the scan's other fields are the same in every one of them,
///  and the text each reads back can only differ through that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = scanWithOneMountAt(mountPoint).text();
/// ```
fn text_of_a_scan_holding_the_clone_at(mount_point: &Path) -> String {
    let mut scan: HolderScan = one_scan();
    scan.holders[0].mounts[0].mount_point = mount_point.to_path_buf();
    return scan.text();
}

/// A mount point with a character outside ASCII is written as that character,
/// and the scan's own reader gives the very path back:
/// the one spelling the line about a program that is not this install writes
/// since issue 6807,
/// so a person copies the path and a reader of either line decodes it alike.
#[test]
fn a_mount_point_with_a_character_outside_ascii_is_written_as_that_character() {
    // The letters the folder is named with, one of two bytes and two of three.
    let awkward: PathBuf = PathBuf::from("/srv/caf\u{e9}/\u{65e5}\u{672c}");
    let text: String = text_of_a_scan_holding_the_clone_at(awkward.as_path());
    assert!(
        text.contains("/srv/caf\u{e9}/\u{65e5}\u{672c}"),
        "the path lands with the characters the folder is named with: {text}"
    );
    let read: HolderScan =
        parse_holder_scan(text.as_str()).expect("the text this route wrote reads back");
    assert_eq!(read.holders[0].mounts[0].mount_point, awkward);
}

/// A mount point with a control character outside ASCII,
/// and with a line separator,
/// keeps one field and one line:
/// each is written as the three octal digits of each byte it is written with,
/// and the reader gives the same path back.
#[test]
fn a_mount_point_with_a_character_that_moves_the_line_is_written_escaped() {
    // A next-line control from the C1 block and a Unicode line separator:
    // neither has a printable form a person may copy, and one starts a line in a renderer that reads it.
    let awkward: PathBuf = PathBuf::from("/srv/one\u{85}two\u{2028}three");
    let text: String = text_of_a_scan_holding_the_clone_at(awkward.as_path());
    assert!(text.contains("\\302\\205"), "{text}");
    assert!(text.contains("\\342\\200\\250"), "{text}");
    assert!(
        !text.contains('\u{85}') && !text.contains('\u{2028}'),
        "no such character reaches the line: {text:?}"
    );
    let read: HolderScan =
        parse_holder_scan(text.as_str()).expect("the text this route wrote reads back");
    assert_eq!(read.holders[0].mounts[0].mount_point, awkward);
}

/// What:
///  A mount point whose bytes are not text is carried as the replacement character,
///  one for the bytes that do not form a character,
///  so the field stays one field and the line stays one line,
///  and the reader gives back the path as that lossy spelling,
///  rather than a byte the writer invented.
/// Why:
///  This is the one seam where the text crosses a syntax boundary,
///  with bytes a grammar cannot carry:
///  a byte that is not UTF-8 must not split a field or forge a line,
///  and must not come back as something it was not,
///  and the module doc states the loss as the limit of this spelling.
#[test]
fn a_mount_point_that_is_not_text_is_carried_as_the_replacement_character() {
    // One byte no UTF-8 sequence holds, a space and a line break after it.
    let awkward: PathBuf = PathBuf::from(OsStr::from_bytes(b"/srv/one\xff two\nwords"));
    let text: String = text_of_a_scan_holding_the_clone_at(awkward.as_path());
    let holder_line: &str = text
        .lines()
        .find(|line| return line.starts_with("holder "))
        .expect("one holder line is written");
    // The key, the namespace and the task, then one mount's three fields: the path's own space and line break are escapes, so they open no field here.
    assert_eq!(
        holder_line.split(' ').count(),
        3 + 3,
        "the space of the path is escaped, so it separates no field: {holder_line}"
    );
    assert!(holder_line.contains('\u{fffd}'), "{holder_line}");
    let lossy: PathBuf = PathBuf::from(OsStr::from_bytes(b"/srv/one\xef\xbf\xbd two\nwords"));
    let read: HolderScan =
        parse_holder_scan(text.as_str()).expect("the text this route wrote reads back");
    assert_eq!(read.holders[0].mounts[0].mount_point, lossy);
}

/// A tab and a newline in a mount point are escaped,
/// and an escape sequence is too,
/// so an account's own name for a folder cannot forge a line or reach a terminal.
#[test]
fn a_tab_a_newline_and_an_escape_sequence_are_escaped() {
    let awkward: PathBuf = PathBuf::from("/srv/tab\there/new\nline/esc\u{1b}[2Jforged");
    let escaped: String = escape_path(awkward.as_path());
    assert!(escaped.contains("\\011"), "{escaped}");
    assert!(escaped.contains("\\012"), "{escaped}");
    assert!(escaped.contains("\\033"), "{escaped}");
    assert!(
        !escaped.contains('\t') && !escaped.contains('\n') && !escaped.contains('\u{1b}'),
        "{escaped}"
    );
    assert_eq!(unescape_path(escaped.as_str()), awkward);
}
