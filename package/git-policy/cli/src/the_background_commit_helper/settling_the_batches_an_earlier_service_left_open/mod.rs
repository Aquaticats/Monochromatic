//! Finishes,
//! when the service starts and when a person asks,
//! the batches an earlier release's commit service accepted and did not save,
//! and says for each of them whether this instance finished it,
//! dropped it or held it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_server_land_group_the_batches_left_open.rs`:
//!   the batches an earlier service left open,
//!   settled before this one lands.
//! - `earlier_service_journal_adopted.rs`:
//!   the batches the commit service of an earlier release left open,
//!   finished by the service of this release when none runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // settling_the_batches_an_earlier_service_left_open/index.ts: one `export * from './file'` per module below.
//! ```
/// The batches the commit service of an earlier release left open,
/// finished by the service of this release when none runs.
pub mod earlier_service_journal_adopted;

/// Lands one group of queued requests as a batch and answers each client.
/// The batches an earlier service left open,
/// settled before this one lands.
pub mod service_server_land_group_the_batches_left_open;
