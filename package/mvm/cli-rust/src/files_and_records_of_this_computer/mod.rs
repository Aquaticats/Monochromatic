//! What:
//!     Holds this computer's files,
//!     clock,
//!     cache folders,
//!     kept records,
//!     hosts file and random bytes.
//! Why:
//!     Every layer reads the clock,
//!     paths or records the same way.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `clock_and_cache_folders.rs`:
//!   Reads the wall clock and finds this account's mvm cache and price-list folders.
//! - `hosts_file_reading.rs`:
//!   Reads the hosts file that names the computers mvm reaches over SSH,
//!   parses JSON with comments,
//! - `machine_name_rule.rs`:
//!   Words today's `validateGcloudName` refusal for one machine name.
//! - `os_random_bytes.rs`:
//!   Fills sixteen bytes from the operating system's random source for request ids and launch markers.
//! - `provider_record.rs`:
//!   Holds one provider record with every field today's program writes,
//!   reads a parsed JSON value into it and writes its text in today's key order.
//! - `iso_with_offset.rs`:
//!   Formats a moment as ISO 8601 with the local offset for a record's `createdAt`.
//! - `reading_provider_records.rs`:
//!   Reads the provider records in the folder mvm keeps for this account,
//!   decides whether a record's o...
//! - `spot_machine_log.rs`:
//!   Reads the spot-machine log files today's TypeScript program writes:
//!   their folder and override,
//! - `kept_machine_types_file.rs`:
//!   Reads the kept machine-types list a backend keeps on disk for a day:
//!   the file named by the digest...
//! - `price_list_file.rs`:
//!   Reads a provider's dated price-list copy from disk:
//!   the file's shape,
//!   its read date and whether t...
//! - `provider_record_removal.rs`:
//!   Reads and removes the provider record today's wrapper removes after a confirmed destroy,
//!   and removes one machine's leftover temporary files.
//! - `writing_provider_records.rs`:
//!   Writes and completes the provider record of a run's machine atomically.
//! - `reading_provider_records_for_a_listing.rs`:
//!   Reads the provider records and pending sweep lines a listing needs and answers
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // files_and_records_of_this_computer/index.ts: one export per file in this folder.
//! ```

/// Reads the wall clock and finds this account's mvm cache and price-list folders.
pub(crate) mod clock_and_cache_folders;
/// Reads the hosts file that names the computers mvm reaches over SSH,
/// parses JSON with comments,
pub(crate) mod hosts_file_reading;
/// Formats a moment as ISO 8601 with the local offset for a record's `createdAt`.
#[expect(
    dead_code,
    reason = "used by the run-commit piece in Rust, which comes later"
)]
pub(crate) mod iso_with_offset;
/// Reads the kept machine-types list a backend keeps on disk for a day:
/// the file named by the digest...
pub(crate) mod kept_machine_types_file;
/// Words today's `validateGcloudName` refusal for one machine name.
pub(crate) mod machine_name_rule;
/// Fills sixteen bytes from the operating system's random source for request ids and launch markers.
pub(crate) mod os_random_bytes;
/// Reads a provider's dated price-list copy from disk:
/// the file's shape,
/// its read date and whether t...
pub(crate) mod price_list_file;
/// Holds one provider record with every field today's program writes,
/// reads a parsed JSON value into it and writes its text in today's key order.
pub(crate) mod provider_record;
/// Reads and removes the provider record today's wrapper removes after a confirmed destroy.
pub(crate) mod provider_record_removal;
/// Reads the provider records in the folder mvm keeps for this account,
/// decides whether a record's o...
pub(crate) mod reading_provider_records;
/// Reads the provider records and pending sweep lines a listing needs and answers
pub(crate) mod reading_provider_records_for_a_listing;
/// Reads the spot-machine log files today's TypeScript program writes:
/// their folder and override,
pub(crate) mod spot_machine_log;
/// Writes and completes the provider record of a run's machine atomically.
#[expect(
    dead_code,
    reason = "called by the run-commit piece in Rust, which comes later"
)]
pub(crate) mod writing_provider_records;
