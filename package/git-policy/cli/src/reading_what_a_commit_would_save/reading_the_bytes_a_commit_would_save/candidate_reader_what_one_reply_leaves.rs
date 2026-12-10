//! What:
//!  What one reply to a request for one object leaves behind:
//!  its bytes,
//!  remembered under the object's name,
//!  or the failure its own header and content carry.
//! Why:
//!  A read of one object and a read-ahead of many read the same kind of reply,
//!  so the words a missing object,
//!  a too-large object and an object that is not a blob are reported with
//!  are built in one place and cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reader.keepReply(object, reply): remember the bytes, or build the failure they carry.
//! ```

/// Import the start of the message for an object Git does not have,
///  which the commit path recognizes by that same start.
use super::one_long_lived_cat_file_process::OBJECT_MISSING_PREFIX;
/// Import the reader value whose remembered blobs a reply fills.
use super::one_long_lived_cat_file_process::ObjectReader;
/// Import the reply shape a window and a single read both hand in,
///  and the object kinds a reply can name.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_a_cat_file_batch_reply::{
    BatchReply,
    ObjectKind,
};
/// Import the layer's failure type and its closed list of causes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::{
    CandidateError,
    CandidateFailure,
};
/// Import the validated object name that reply answers,
///  from the file that defines it rather than from the reader's own import.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::ObjectId;
/// What:
///  `Rc<T>` is a shared,
///  read-only handle to one heap value,
///  counted so the value
///       lives until its last handle is gone (siblings:
///  `Box<T>`,
///  a single owner,
///  and
///       `Arc<T>`,
///  the thread-safe form).
/// Why:
///   A blob answered here is held by the reader and by its caller;
///  copying large files for
///       each holder would double their memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Every object reference in TS already behaves like this.
/// ```
use std::rc::Rc;

/// What:
///  `impl ObjectReader { ... }` attaches the reading of one reply
///  to the reader value whose table of remembered blobs the reply fills.
/// Why:
///  The one place these three failures are built must see the reader's own table,
///  so a read of one object and a read-ahead of many cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ObjectReader.prototype.keepReply = function (object, reply) { ... };
/// ```
impl ObjectReader {
    /// What:
    ///  What one reply to a request for `object` leaves behind:
    ///  its bytes,
    ///  remembered under its name,
    ///  or the failure its own header and content carry.
    /// Why:
    ///  A read of one object and a read-ahead of many read the same kind of reply,
    ///  so the words a missing object,
    ///  a too-large object and an object that is not a blob are reported with
    ///       are built in one place and cannot drift apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const keepReply = (object, reply) => { if (reply.kind === 'missing') return err(missing(object)); if (reply.kind === 'too-large') return err(tooLarge(object, reply.size)); if (reply.kind !== 'blob') return err(notABlob(object)); blobs.set(object, reply.bytes); return reply.bytes; };
    /// ```
    pub(super) fn keep_reply(
        &mut self,
        object: &ObjectId,
        reply: BatchReply,
    ) -> Result<Rc<[u8]>, CandidateError> {
        // What: `match` on the reply; `{ kind, bytes, .. }` binds two fields and ignores the rest.
        // Why:  Only a blob is file content; a missing or differently typed object is a failure the caller must not
        //       read as empty content.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reply.kind === 'missing') throw ...; if (reply.type !== 'blob') throw ...;
        // ```
        match reply {
            BatchReply::Missing => {
                return Err(CandidateError::new(
                    CandidateFailure::ObjectMissing,
                    format!(
                        "{OBJECT_MISSING_PREFIX}{}. \
                         Run `git fsck` to check the object store.",
                        object.as_str()
                    )
                    .as_str(),
                ));
            }
            BatchReply::TooLarge {
                size,
                ..
            } => {
                // A check that reads no whole object reports the skip and goes on; the reply was consumed, so the
                // next request is answered normally.
                return Err(CandidateError::new(
                    CandidateFailure::ObjectTooLarge,
                    format!(
                        "monochromatic-git-policy-cli did not read the whole of object {} because the check reads at most {} bytes at a time and it declares {} bytes. \
                         No candidate content was read from it. If it is text a check should read, split it; the commit goes on and reports the check it skipped.",
                        object.as_str(),
                        crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_a_cat_file_batch_reply::CONTENT_CEILING,
                        size
                    )
                    .as_str(),
                ));
            }
            BatchReply::Found {
                kind,
                bytes,
                ..
            } => {
                if kind != ObjectKind::Blob {
                    return Err(CandidateError::new(
                        CandidateFailure::ObjectKindUnexpected,
                        format!(
                            "monochromatic-git-policy-cli could not read candidate content: object {} is not a blob.",
                            object.as_str()
                        )
                        .as_str(),
                    ));
                }
                // `Rc::from(bytes)` moves the owned bytes into shared storage.
                let shared: Rc<[u8]> = Rc::from(bytes);
                // `.clone()` copies the name so the table owns its key.
                self.blobs.insert(object.clone(), Rc::clone(&shared));
                return Ok(shared);
            }
        }
    }
}
