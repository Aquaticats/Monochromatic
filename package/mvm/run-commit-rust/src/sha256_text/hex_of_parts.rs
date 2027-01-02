//! What:
//!     The lower-case SHA-256 hexadecimal text of one or more texts fed in order as one digest.
//! Why:
//!     Worktree paths and shortened `--name` values are digested with it,
//!     and so are the two template digests of the lock pins
//!     and the compiled-program key.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { createHash } from 'node:crypto';
//! ```

/// What:
///     The `Digest` trait that gives `Sha256` its `new`
///     and `update` methods.
/// Why:
///     Those methods are the trait's;
///     importing it lets the code call them on the hasher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Digest;

/// What:
///     `Sha256` turns any number of bytes into 32 bytes that differ for different input.
/// Why:
///     Every digest here is a sha256 of the texts fed in,
///     in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256')
/// ```
use sha2::Sha256;

/// What:
///     `fn sha256_hex_of_parts(parts: &[&str]) -> String` feeds each text's UTF-8 bytes into one sha256,
///     in order,
///     and answers the 64 lower-case hexadecimal digits of the digest.
/// Why:
///     Node's `createHash('sha256').update(part).digest('hex')` hashes each part's UTF-8 bytes in order,
///     and a caller that needs fewer digits cuts the text itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sha256HexOfParts = (parts: string[]) => {
///   const hash = createHash('sha256');
///   for (const part of parts) hash.update(part);
///   return hash.digest('hex');
/// };
/// ```
pub(crate) fn sha256_hex_of_parts(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part.as_bytes());
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        out.push_str(format!("{byte:02x}").as_str());
    }
    return out;
}
