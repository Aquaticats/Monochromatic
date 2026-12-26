//! What:
//!  The object name Git gives a blob made of some bytes,
//!  under the repository's object format.
//! Why:
//!  A reader that compares bytes against an index entry without asking Git hashes them here,
//!  and every such reader uses this one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const blobName = (data: Uint8Array, format: ObjectFormat) => hash(format, utf8("blob " + data.length + "\\0"), data);
//! ```

/// The object format the repository's configuration selects.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The SHA-1 and SHA-256 the object name is computed with.
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::{
    sha1,
    sha256,
};

/// What:
///  The object name of `data` read as a blob.
/// Why:
///   An entry's object name is the hash of the blob header and the bytes,
/// so comparing with it proves the bytes are the committed ones,
///  and every reader that names bytes without asking Git uses this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = hash(`blob ${data.length}\0`, data); // sha1 or sha256
/// ```
pub(crate) fn blob_name(
    data: &[u8],
    format: ObjectFormat,
) -> Vec<u8> {
    let mut framed: Vec<u8> = format!("blob {}\0", data.len()).into_bytes();
    framed.extend_from_slice(data);
    return match format {
        ObjectFormat::Sha1 => sha1(framed.as_slice()).to_vec(),
        ObjectFormat::Sha256 => sha256(framed.as_slice()).to_vec(),
    };
}
