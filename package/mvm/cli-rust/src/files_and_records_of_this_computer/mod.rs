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
//! - `os_random_bytes.rs`:
//!   Fills sixteen bytes from the operating system's random source for request ids and launch markers.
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
//!   Reads and removes the provider record today's wrapper removes after a confirmed destroy.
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
/// Reads the kept machine-types list a backend keeps on disk for a day:
/// the file named by the digest...
pub(crate) mod kept_machine_types_file;
/// Fills sixteen bytes from the operating system's random source for request ids and launch markers.
pub(crate) mod os_random_bytes;
/// Reads a provider's dated price-list copy from disk:
/// the file's shape,
/// its read date and whether t...
pub(crate) mod price_list_file;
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
