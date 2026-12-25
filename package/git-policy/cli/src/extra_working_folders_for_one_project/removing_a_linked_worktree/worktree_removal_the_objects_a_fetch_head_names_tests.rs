//! What:
//!  Controls of the `FETCH_HEAD` filter:
//!  a line proven to come from a network remote is removed only when the flag is set,
//!  a local path keeps its line,
//!  and unknown or unreadable bytes pass on unchanged.
//! Why:
//!  The line shapes are Git 2.56.1's own from `builtin/fetch.c`'s `append_fetch_head`:
//!  `<object>TAB<marker>TAB<note><address>`,
//!  with the marker empty or `not-for-merge`.
//!  A filter that drops a local line loses an object only a gone folder could restore,
//!  and one that errors on an unknown line refuses removals forever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(fetchHeadWithoutNetworkRemotes(networkLine, true)).toEqual(empty);
//! expect(fetchHeadWithoutNetworkRemotes(localLine, true)).toEqual(localLine);
//! ```

use super::fetch_head_without_network_remotes;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_a_record_holds::{
    SHA1_DIGITS,
    SHA256_DIGITS,
};

/// What:
///  One object name of the length Git writes under its first hash.
/// Why:
///  A control compares kept bytes with the line it wrote,
///  and no name may equal another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anObjectName = () => 'a'.repeat(SHA1_DIGITS);
/// ```
fn an_object_name() -> String {
    return String::from("a").repeat(SHA1_DIGITS);
}

/// What:
///  One object name of the length Git writes under its SHA-256 hash.
/// Why:
///  Git writes a 64-digit name in a SHA-256 repository,
///  and a 40-digit reader would misread its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aSha256ObjectName = () => 'b'.repeat(SHA256_DIGITS);
/// ```
fn a_sha256_object_name() -> String {
    return String::from("b").repeat(SHA256_DIGITS);
}

/// What:
///  One line in the shape Git 2.56.1's `append_fetch_head` writes.
/// Why:
///  Every control here is about one field of that shape,
///  so the shape is built in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (object, marker, note, address) => `${object}\t${marker}\t${note}${address}\n`;
/// ```
fn fetched_line(
    object: &str,
    marker: &str,
    note: &str,
    address: &str,
) -> String {
    return format!("{object}\t{marker}\t{note}{address}\n");
}

/// What:
///  The filter's bytes,
///  compared with the text written as bytes.
/// Why:
///  A kept line is handed on byte for byte,
///  and a removed line leaves no newline behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filtered = (text, flag) => fetchHeadWithoutNetworkRemotes(bytes(text), flag);
/// ```
fn filtered(
    text: &str,
    remote_fetch_is_no_reason: bool,
) -> Vec<u8> {
    return fetch_head_without_network_remotes(text.as_bytes(), remote_fetch_is_no_reason);
}

/// What:
///  A line proven to come from an https network remote is removed when the flag is set.
/// Why:
///  Fetching that commit again costs nothing,
///  and the address carries no password here.
#[test]
fn one_line_from_https_is_removed_when_the_flag_is_set() {
    let object: String = an_object_name();
    let line: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "https://example.invalid/owner/repo.git",
    );
    assert_eq!(
        filtered(line.as_str(), true),
        Vec::<u8>::new(),
        "an https fetched line is filtered out for a landed worktree"
    );
}

/// What:
///  ssh and scp forms are removed when the flag is set,
///  including a `not-for-merge` marker and a SHA-256 object name.
/// Why:
///  All name the network,
///  so none is a reason to keep a landed worktree.
#[test]
fn ssh_scp_and_not_for_merge_network_lines_are_removed() {
    let object: String = a_sha256_object_name();
    let ssh: String = fetched_line(
        object.as_str(),
        "not-for-merge",
        "branch 'main' of ",
        "ssh://git@example.invalid/owner/repo.git",
    );
    assert_eq!(filtered(ssh.as_str(), true), Vec::<u8>::new());
    let scp_with_user: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "git@example.invalid:owner/repo.git",
    );
    assert_eq!(filtered(scp_with_user.as_str(), true), Vec::<u8>::new());
    let anonymized_scp: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "example.invalid:owner/repo.git",
    );
    assert_eq!(filtered(anonymized_scp.as_str(), true), Vec::<u8>::new());
}

/// What:
///  A network address carrying a password is still a proven network line and is removed.
/// Why:
///  The user-info part is no reason to keep the line,
///  and the filter has no wording that could show it.
#[test]
fn a_network_address_with_a_password_is_removed() {
    let object: String = an_object_name();
    let userinfo: String = format!("{}:{}", "user", "secret-password");
    let line: String =
        format!("{object}\t\tbranch 'main' of https://{userinfo}@example.invalid/repo.git\n");
    assert_eq!(filtered(line.as_str(), true), Vec::<u8>::new());
}

/// What:
///  Lines from folders,
///  `.`,
///  `file://` and a path with a later colon stay byte for byte.
/// Why:
///  Those places are on this computer and may be gone,
///  so the lines stay for the object-name question.
#[test]
fn local_paths_stay_byte_for_byte() {
    let object: String = an_object_name();
    let cases: Vec<String> = vec![
        fetched_line(
            object.as_str(),
            "",
            "branch 'main' of ",
            "/a/folder/on/this/computer/remote.git",
        ),
        fetched_line(
            object.as_str(),
            "",
            "branch 'main' of ",
            "file:///a/folder/on/this/computer/remote.git",
        ),
        fetched_line(object.as_str(), "", "", "."),
        fetched_line(object.as_str(), "", "", "./folder:with-a-colon"),
        fetched_line(object.as_str(), "", "", "C:/a/folder/of/this/computer"),
    ];
    for text in cases {
        assert_eq!(
            filtered(text.as_str(), true),
            text.as_bytes(),
            "a local path line stays"
        );
    }
}

/// What:
///  Several lines together keep only the local line's bytes when the flag is set.
/// Why:
///  A file holds every fetched ref,
///  and only its local line should still protect its object.
#[test]
fn several_lines_keep_only_the_local_line() {
    let remote_object: String = an_object_name();
    let local_object: String = a_sha256_object_name();
    let remote: String = fetched_line(
        remote_object.as_str(),
        "",
        "branch 'main' of ",
        "https://example.invalid/owner/repo.git",
    );
    let local: String = fetched_line(
        local_object.as_str(),
        "not-for-merge",
        "branch 'local' of ",
        ".",
    );
    let text: String = format!("{remote}{local}");
    assert_eq!(
        filtered(text.as_str(), true),
        local.as_bytes(),
        "only the local line's bytes remain"
    );
}

/// What:
///  With the flag off even an https line passes through untouched.
/// Why:
///  An ordinary typed removal still counts every fetched line as today.
#[test]
fn with_the_flag_off_every_line_passes_through() {
    let object: String = an_object_name();
    let network: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "https://example.invalid/owner/repo.git",
    );
    let unknown: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "ext::sh -c helper",
    );
    let text: String = format!("{network}{unknown}");
    assert_eq!(
        filtered(text.as_str(), false),
        text.as_bytes(),
        "with the flag off every byte is handed on untouched"
    );
}

/// What:
///  Unknown addresses and lines that are not Git's shape stay byte for byte when the flag is set.
/// Why:
///  None is proven to come from a network remote,
///  so each keeps its object name for the question that follows.
#[test]
fn unknown_and_unreadable_lines_stay() {
    let object: String = an_object_name();
    let cases: Vec<String> = vec![
        fetched_line(
            object.as_str(),
            "",
            "branch 'main' of ",
            "ext::sh -c helper",
        ),
        fetched_line(
            object.as_str(),
            "",
            "branch 'main' of ",
            "codecommit::us-east-1://repo",
        ),
        fetched_line(
            object.as_str(),
            "",
            "branch 'main' of ",
            "rsync://example.invalid/repo.git",
        ),
        fetched_line(
            object.as_str(),
            "",
            "branch 'main' of ",
            "helper::somewhere",
        ),
        String::from("not a line Git wrote\n"),
        format!("{object}\tnot-a-marker\tbranch 'main' of https://example.invalid/repo.git\n"),
        format!("short\t\tbranch 'main' of https://example.invalid/repo.git\n"),
        format!("{object}\t\tbranch 'main' of\n"),
    ];
    for text in cases {
        assert_eq!(
            filtered(text.as_str(), true),
            text.as_bytes(),
            "a line not proven network stays: {text:?}"
        );
    }
}

/// What:
///  Bytes that are not text are handed on byte for byte.
/// Why:
///  A line that is not text proves nothing,
///  so the filter neither drops nor refuses it.
#[test]
fn bytes_that_are_not_text_stay() {
    let not_text: &[u8] = b"\xff\xfe not text\n";
    assert_eq!(
        fetch_head_without_network_remotes(not_text, true),
        not_text,
        "bytes that are not text stay"
    );
    let object: String = an_object_name();
    let network: String =
        format!("{object}\t\tbranch 'main' of https://example.invalid/owner/repo.git\n");
    let mixed: Vec<u8> = [network.as_bytes(), not_text].concat();
    assert_eq!(
        fetch_head_without_network_remotes(mixed.as_slice(), true),
        not_text,
        "the network line is removed and the bytes that are not text stay"
    );
}
