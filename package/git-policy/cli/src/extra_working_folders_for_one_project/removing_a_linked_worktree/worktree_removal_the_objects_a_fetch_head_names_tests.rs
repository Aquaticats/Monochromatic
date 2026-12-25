//! What:
//!  Controls of which lines of a worktree's `FETCH_HEAD` keep a landed worktree:
//!  a network remote is no reason,
//!  a path on this computer is one,
//!  and a line that cannot be understood keeps it as before.
//! Why:
//!  The line shapes are Git 2.56.1's own from `builtin/fetch.c`'s `append_fetch_head`:
//!  `<object>TAB<marker>TAB<note><address>`,
//!  with the marker empty or `not-for-merge`,
//!  and a line read wrongly either loses a local object or keeps a worktree for ever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(objectsAFetchHeadNames(textOfNetworkLine, true)).toEqual([]);
//! expect(objectsAFetchHeadNames(textOfLocalLine, true)).toEqual([object]);
//! ```

use super::objects_a_fetch_head_names;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_a_record_holds::{
    SHA1_DIGITS,
    SHA256_DIGITS,
};

/// What:
///  One object name of the length Git writes under its first hash,
///  made of a letter no other name here shares.
/// Why:
///  A control compares the name it read with the one the line held,
///  so no name may equal another.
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
///  and a 40-digit reader would drop it.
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
///  A line with an https address is no reason to keep a landed worktree.
/// Why:
///  The commit was fetched from a remote over the network and fetching it again costs nothing.
#[test]
fn one_line_from_https_keeps_no_landed_worktree() {
    let object: String = an_object_name();
    let text: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "https://example.invalid/owner/repo.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(text.as_bytes(), true),
        Ok(Vec::new()),
        "an https fetch is no reason to keep a landed worktree"
    );
}

/// What:
///  A line with an ssh address is no reason to keep a landed worktree.
/// Why:
///  It names the same kind of network remote as https.
#[test]
fn one_line_from_ssh_keeps_no_landed_worktree() {
    let object: String = an_object_name();
    let text: String = fetched_line(
        object.as_str(),
        "not-for-merge",
        "branch 'main' of ",
        "ssh://git@example.invalid/owner/repo.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(text.as_bytes(), true),
        Ok(Vec::new()),
        "an ssh fetch, even not-for-merge, is no reason to keep a landed worktree"
    );
}

/// What:
///  A line with an scp-like address is no reason to keep a landed worktree.
/// Why:
///  Git writes `git@host:path` or its anonymized `host:path` for an scp remote,
///  and both name the network.
#[test]
fn one_line_from_the_scp_form_keeps_no_landed_worktree() {
    let object: String = an_object_name();
    let with_user: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "git@example.invalid:owner/repo.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(with_user.as_bytes(), true),
        Ok(Vec::new()),
        "an scp address with a user is no reason to keep a landed worktree"
    );
    let anonymized: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "example.invalid:owner/repo.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(anonymized.as_bytes(), true),
        Ok(Vec::new()),
        "an anonymized scp address is no reason to keep a landed worktree"
    );
}

/// What:
///  A line whose address is a folder on this computer keeps a landed worktree.
/// Why:
///  The folder it came from may be gone,
///  so the object cannot be fetched again.
#[test]
fn one_line_from_a_folder_keeps_the_landed_worktree() {
    let object: String = an_object_name();
    let folder: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "/a/folder/on/this/computer/remote.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(folder.as_bytes(), true),
        Ok(vec![object.clone()]),
        "a folder's line names an object that only fetching it again from a gone place could restore"
    );
    let in_file_url: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "file:///a/folder/on/this/computer/remote.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(in_file_url.as_bytes(), true),
        Ok(vec![object]),
        "a file:// line is a path on this computer too"
    );
}

/// What:
///  A line from `.` keeps a landed worktree.
/// Why:
///  The working folder on this computer is a path whose other place may be gone.
#[test]
fn one_line_from_a_dot_keeps_the_landed_worktree() {
    let object: String = an_object_name();
    let text: String = fetched_line(object.as_str(), "", "", ".");
    assert_eq!(
        objects_a_fetch_head_names(text.as_bytes(), true),
        Ok(vec![object]),
        "a dot names the folder the fetch ran in"
    );
}

/// What:
///  Several lines together keep a landed worktree when one of them is local,
///  and a SHA-256 name and a not-for-merge marker are read like any other.
/// Why:
///  A file holds every fetched ref,
///  and only the local line should protect its object.
#[test]
fn several_lines_keep_the_landed_worktree_when_one_is_local() {
    let remote_object: String = an_object_name();
    let local_object: String = a_sha256_object_name();
    let text: String = format!(
        "{}{}",
        fetched_line(
            remote_object.as_str(),
            "",
            "branch 'main' of ",
            "https://example.invalid/owner/repo.git"
        ),
        fetched_line(
            local_object.as_str(),
            "not-for-merge",
            "branch 'local' of ",
            "."
        )
    );
    assert_eq!(
        objects_a_fetch_head_names(text.as_bytes(), true),
        Ok(vec![local_object]),
        "only the local line's SHA-256 object counts for a landed worktree"
    );
}

/// What:
///  A line that cannot be read or understood keeps the worktree as before,
///  and a password in its address never reaches the reason.
/// Why:
///  An unreadable line may name anything,
///  and a refusal's words are shown to a person or logged.
#[test]
fn an_unreadable_line_keeps_the_landed_worktree() {
    let object: String = an_object_name();
    let userinfo: String = format!("{}:{}", "user", "secret-password");
    let password_network: String = format!(
        "{object}\t\tbranch 'main' of https://{userinfo}@example.invalid/repo.git\n"
    );
    assert_eq!(
        objects_a_fetch_head_names(password_network.as_bytes(), true),
        Ok(Vec::new()),
        "a network address with a password is read as a network address"
    );
    let cases: Vec<String> = vec![
        String::from("not a line Git wrote\n"),
        format!("{object}\tnot-a-marker\tbranch 'main' of https://example.invalid/repo.git\n"),
        format!("short\t\tbranch 'main' of https://example.invalid/repo.git\n"),
        format!("{object}\t\tbranch 'main' of\n"),
        format!(
            "{object}\tnot-a-marker\tbranch 'main' of https://{userinfo}@example.invalid/repo.git\n"
        ),
        format!("{object}\t\tbranch 'main' of ext::sh -c secret-password\n"),
    ];
    for text in cases {
        let refused: Result<Vec<String>, String> =
            objects_a_fetch_head_names(text.as_bytes(), true);
        let reason: String = refused.expect_err("an unreadable line keeps the worktree");
        assert!(
            !reason.contains("secret-password"),
            "the reason names no address and no password: {reason}"
        );
    }
}

/// What:
///  An ordinary removal still counts a network fetched line,
///  and a local path with a colon after its slash is read as local.
/// Why:
///  The owner's rule protects every worktree a person removes by hand,
///  and only Git's URL rule decides which colon makes a remote.
#[test]
fn an_ordinary_removal_still_counts_a_network_line_and_a_slashed_colon_is_local() {
    let object: String = an_object_name();
    let network: String = fetched_line(
        object.as_str(),
        "",
        "branch 'main' of ",
        "https://example.invalid/owner/repo.git",
    );
    assert_eq!(
        objects_a_fetch_head_names(network.as_bytes(), false),
        Ok(vec![object.clone()]),
        "without the landed exception the fetched object is still a name dying with the worktree"
    );
    let local_with_colon: String = fetched_line(object.as_str(), "", "", "./folder:with-a-colon");
    assert_eq!(
        objects_a_fetch_head_names(local_with_colon.as_bytes(), true),
        Ok(vec![object]),
        "a slash before the colon makes it a path on this computer"
    );
}
