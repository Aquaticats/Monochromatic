//! What:
//! Tests of the object names this crate computes:
//! Git's published names for the empty objects,
//! bodies placed around a hash block's edge,
//! a payload of many blocks,
//! and Git itself as the oracle.
//! Why:
//! A wrong name would decline objects Git accepts,
//! or worse,
//! confirm objects it rejects,
//! and streaming a payload through one hasher must give the same name as hashing it whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('objectName', () => { it('matches the name git gives', ...) })
//! ```

use std::io::Write;
use std::process::{
    Command,
    Stdio,
};

use crate::git_sha1::object_name;

/// What:
/// `fn hex(name: &[u8]) -> String` writes a name as the 40 hexadecimal digits Git prints
/// (`String` because the text is built here and printed by the assertion).
/// Why:
/// Git prints object names in hex,
/// so comparing text keeps one form between the constant,
/// Git's output and the code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hex = (name: Uint8Array): string => Buffer.from(name).toString('hex');
/// ```
fn hex(name: &[u8]) -> String {
    return name
        .iter()
        .map(|byte| {
            return format!("{byte:02x}");
        })
        .collect();
}

/// What:
/// `fn name_git_gives(kind: &str, body: &[u8]) -> String` asks the installed Git for the name of these bytes as an
/// object of that kind,
/// by writing them to `git hash-object` on its standard input.
/// Why:
/// Git is the oracle for an object's name,
/// so the test compares with what Git computes instead of with another copy of the same arithmetic.
/// The capture beside the empty-object constants below is the same command run by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameGitGives = (kind: string, body: Uint8Array): string =>
///   execFileSync('git', ['hash-object', '-t', kind, '--literally', '--stdin'], { input: body }).toString().trim();
/// ```
fn name_git_gives(
    kind: &str,
    body: &[u8],
) -> String {
    // Ask Git through PATH just as a user does. Hashing stdin needs no checkout.
    let root = crate::test_scratch::scratch();
    let mut git = Command::new("git")
        .current_dir(root.path())
        .args(["hash-object", "-t", kind, "--literally", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("git");
    git.stdin
        .take()
        .expect("stdin")
        .write_all(body)
        .expect("write");
    let output = git.wait_with_output().expect("git ends");

    assert!(output.status.success(), "Git could not name a {kind}");
    return String::from_utf8_lossy(&output.stdout).trim().to_string();
}

/// Git's name for an empty blob,
/// captured from `printf '' | git hash-object -t blob --stdin`.
const EMPTY_BLOB_NAME: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// Git's name for an empty tree,
/// captured from `git hash-object -t tree /dev/null`.
const EMPTY_TREE_NAME: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

#[test]
fn an_empty_blob_has_the_published_git_name() {
    assert_eq!(hex(&object_name("blob", b"")), EMPTY_BLOB_NAME);
    assert_eq!(name_git_gives("blob", b""), EMPTY_BLOB_NAME);
}

#[test]
fn an_empty_tree_has_the_published_git_name() {
    assert_eq!(hex(&object_name("tree", b"")), EMPTY_TREE_NAME);
    assert_eq!(name_git_gives("tree", b""), EMPTY_TREE_NAME);
}

#[test]
fn the_kind_and_the_body_length_are_inside_the_name() {
    let body: &[u8] = b"x";
    assert_eq!(
        hex(&object_name("blob", body)),
        name_git_gives("blob", body)
    );
    assert_ne!(object_name("blob", body), object_name("tree", body));
    assert_ne!(object_name("blob", body), object_name("blob", b"xy"));
}

/// Bodies placed so that a commit header plus the body ends exactly at,
/// one byte before,
/// and one byte after a 64-byte hash block,
/// and again across two blocks.
/// The header `commit <length>\0` is ten bytes for a one- or two-digit length,
/// so a 54-byte body ends the stream exactly at the first block's edge and a 118-byte body at the second's.
#[test]
fn bodies_around_a_hash_block_boundary_match_git() {
    for body_bytes in [0, 1, 53, 54, 55, 63, 64, 65, 117, 118, 119] {
        let body: Vec<u8> = vec![b'x'; body_bytes];
        assert_eq!(
            hex(&object_name("commit", &body)),
            name_git_gives("commit", &body),
            "{body_bytes}"
        );
    }
}

#[test]
fn a_payload_of_many_blocks_matches_git() {
    let body: Vec<u8> = (0..4096_u32)
        .map(|number| {
            return u8::try_from(number % 251).unwrap_or(0);
        })
        .collect();
    assert_eq!(
        hex(&object_name("commit", &body)),
        name_git_gives("commit", &body)
    );
}

/// Git is the oracle for the name of a commit body.
#[test]
fn an_object_name_is_the_name_git_gives() {
    let body: &[u8] = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nauthor A <a@b> 1 +0000\ncommitter A <a@b> 1 +0000\n\nmessage\n";
    assert_eq!(
        hex(&object_name("commit", body)),
        name_git_gives("commit", body)
    );
}
