//! Reads,
//! parses and writes the record that says the snapshot a ZFS clone was made from is still to be destroyed,
//! with the bounds,
//! the refusals and the lines a person reads about it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `origin_cleanup_refusal.rs`:
//!   why bytes are not a record,
//!   and the sentence a person reads.
//! - `origin_cleanup_words.rs`:
//!   the header line,
//!   the fifteen keys,
//!   the two states,
//!   the four reasons and the folder's name.
//! - `origin_cleanup_bounds.rs`:
//!   the record's 9,217 bytes and each field's widest value.
//! - `origin_cleanup_record.rs`:
//!   the record as a value,
//!   its two state constructors and its bytes.
//! - `origin_cleanup_lines.rs`:
//!   the lines it prints and when a block speaks.
//! - `origin_cleanup_parse_hexadecimal.rs`:
//!   the path hexadecimal decoder.
//!
//! - `origin_cleanup_parse_the_record.rs`:
//!   the record built from the held keys.
//!
//! - `origin_cleanup_parse.rs`:
//!   reading those bytes back.
//! - `origin_cleanup_reading.rs`:
//!   the folder,
//!   the name grammar,
//!   the listing and the owner-and-mode read.
//! - `origin_cleanup_acquisition.rs`:
//!   one listed record read after its command ran,
//!   its file identity and the absence a retired entry answers.
//! - `origin_cleanup_publication.rs`:
//!   the folder's creation,
//!   one write and one removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = OriginCleanupRecord.owed({ origin, clone, slotPath, startedAt });
//! folder.publish(record);
//! const outcome = attemptTheCleanup({ record, reads, device, attemptedAt });
//! ```
pub mod origin_cleanup_bounds;

pub mod origin_cleanup_lines;

mod origin_cleanup_parse_hexadecimal;

mod origin_cleanup_parse_the_record;

pub mod origin_cleanup_parse;

pub(crate) mod origin_cleanup_acquisition;

pub mod origin_cleanup_publication;

pub mod origin_cleanup_reading;

pub mod origin_cleanup_record;

pub mod origin_cleanup_refusal;

pub mod origin_cleanup_words;

/// The healthy record every control of this folder starts from.
/// Never part of the release executable.
#[cfg(test)]
#[path = "origin_cleanup_fixtures_tests.rs"]
pub(crate) mod origin_cleanup_fixtures;

pub use origin_cleanup_lines::{
    line_of_a_block,
    line_of_a_destruction,
    line_of_a_refusal,
    the_reason_changed,
};

pub use origin_cleanup_publication::CleanupFolder;

pub use origin_cleanup_reading::{
    CleanupListing,
    an_existing_cleanup_record,
    check_the_private_file,
    check_the_private_folder,
    common_directory_owner,
    is_a_record_name,
    list_the_origin_cleanups,
    origin_cleanups_folder,
    read_the_cleanup_record,
};

pub use origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};

pub use origin_cleanup_refusal::{
    CleanupRefusal,
    CleanupRefusalCause,
};

pub use origin_cleanup_words::{
    BlockReason,
    CleanupState,
    ORIGIN_CLEANUP_HEADER,
    ORIGIN_CLEANUP_KEYS_IN_ORDER,
    ORIGIN_CLEANUPS_FOLDER,
    ORIGIN_SNAPSHOT_PREFIX,
};
