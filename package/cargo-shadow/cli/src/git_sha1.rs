//! What:
//! The name Git gives an object,
//! only to check that a stored object has the name it is stored under.
//! Why:
//! Round 6 (fifth review 5a F3):
//! an object file whose contents hash to another name is not the object Git would read
//! (Git checks the signature before it peels),
//! so the reader must check it too or decline.
//! This is an integrity check of data the repository owner wrote,
//! not a defence against a collision attack:
//! a mismatch only
//! makes the reader decline and leave the answer to Git.
//! The digest is the published `sha1` crate the rust catalog names,
//! never a hand-written round function:
//! a catalog crate that removes owned code is the one to use.
//! The header and the body are streamed into one hasher in order,
//! so naming an object never copies its payload.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { createHash } from 'node:crypto';
//! export const objectName = (kind: string, body: Uint8Array): Buffer =>
//!   createHash('sha1').update(`${kind} ${body.length}\0`).update(body).digest();
//! ```

/// What:
/// `use sha1::{Digest, Sha1};` imports the published SHA-1 hasher (`Sha1`,
/// whose sibling here is `sha2::Sha256`)
/// and the `Digest` trait that gives it `new`,
/// `update` and `finalize`.
/// Why:
/// The object name is a digest of two parts,
/// and one hasher takes them one after the other without joining them into a second buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha1::{
    Digest,
    Sha1,
};

/// What:
/// `const DIGEST_BYTES: usize` is the length of a SHA-1 digest,
/// in the unsigned width of an array length (`usize`;
/// the siblings `u32` and `u64` would need a cast to size an array).
/// Why:
/// A Git object name is 20 bytes,
/// and this number sizes the array the caller compares.
const DIGEST_BYTES: usize = 20;

/// What:
/// `pub(crate) fn object_name(kind: &str, body: &[u8]) -> [u8; DIGEST_BYTES]` is the name Git gives an object:
/// the digest of `<kind> <length>\0` followed by the body.
/// `kind` and `body` are borrowed (the caller keeps them);
/// the returned 20-byte array is owned because the caller compares it after this call returns.
/// Why:
/// Comparing it with the name an object is stored under shows that the stored bytes are that object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectName(kind: string, body: Uint8Array): Uint8Array
/// ```
pub(crate) fn object_name(
    kind: &str,
    body: &[u8],
) -> [u8; DIGEST_BYTES] {
    // What: `format!("{kind} {}\0", body.len())` builds Git's header for this object: the kind, a space, the body's
    //       length in decimal, and a NUL byte. `String` (not `&str`) owns the text this call just made.
    // Why: The header is the first part hashed, and the length is what makes the name cover the body's boundaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = `${kind} ${body.length}\0`;
    // ```
    let header: String = format!("{kind} {}\0", body.len());
    // What: `Sha1::new()` starts a fresh SHA-1 hasher in its input state.
    // Why: Each object name starts from the published initial state, never from a shared one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasher = createHash('sha1');
    // ```
    let mut hasher: Sha1 = Sha1::new();
    // What: `hasher.update(header.as_bytes())` feeds the header's UTF-8 bytes to the hasher (`as_bytes` borrows them;
    //       it makes no copy), and the next `update(body)` feeds the payload the same way.
    // Why: Streaming both parts keeps the payload where it already lies instead of copying it into a joined buffer.
    // Gotcha: SHA-1 is computed over the concatenation, so the order of the two calls is part of the object name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hasher.update(header, 'utf8');
    // hasher.update(body);
    // ```
    hasher.update(header.as_bytes());
    hasher.update(body);
    // What: `hasher.finalize()` pads and compresses the stream and hands back the 20-byte output array, and `.into()`
    //       converts that borrowed-length array into the fixed `[u8; DIGEST_BYTES]` the caller compares
    //       (no trailing `;` on `return` means the value goes back to the caller).
    // Why: The caller holds object names as fixed 20-byte arrays, so a mismatch is one `!=` and not a slice copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hasher.digest();
    // ```
    let finished: [u8; DIGEST_BYTES] = hasher.finalize().into();
    return finished;
}

/// The tests of the object names this module computes.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "git_sha1_tests.rs"]
mod git_sha1_tests;
