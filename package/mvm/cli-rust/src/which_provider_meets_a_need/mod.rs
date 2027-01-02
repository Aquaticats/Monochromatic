//! What:
//!     Says,
//!     without reading any file or starting any program,
//!     which providers meet a need,
//!     a disk size,
//!     a kind of machine and a kind
//!     of rental,
//!     in today's sentences and today's provider order.
//! Why:
//!     Beam,
//!     Google Cloud and Podman creates already hold pieces of these
//!     answers in their own folders;
//!     the rest stands here beside them,
//!     in one
//!     table no provider folder has to import another provider folder for.
//!     This folder knows every provider,
//!     so it sits in the library beside
//!     `command_line`,
//!     and the binary reaches it through the library crate.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `machine_kind.rs`:
//!   The needs a job may declare and the machine kind they ask for.
//! - `provider_offers.rs`:
//!   The one table of what each provider lacks,
//!   cannot size and sells.
//! - `memory_for_a_rented_machine.rs`:
//!   The memory a rented machine gets for its processors.
//! - `which_providers_meet_a_need.rs`:
//!   The providers a need leaves out,
//!   and the refusal for one provider.
//! - `disk_size_providers.rs`:
//!   The providers a chosen disk size leaves out.
//! - `rental_kind.rs`:
//!   The rental kind asked for,
//!   what each place sells and its refusals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // backend/which-providers-meet-a-need.ts, disk-size-providers.ts,
//! // machine-kind.ts, rental-kind.ts, memory-for-a-rented-machine.ts
//! ```

/// The providers a chosen disk size leaves out.
pub mod disk_size_providers;
/// The needs a job may declare and the machine kind they ask for.
pub mod machine_kind;
/// The memory a rented machine gets for its processors.
pub mod memory_for_a_rented_machine;
/// The one table of what each provider lacks,
/// cannot size and sells.
pub mod provider_offers;
/// The rental kind asked for,
/// what each place sells and its refusals.
pub mod rental_kind;
/// The providers a need leaves out,
/// and the refusal for one provider.
pub mod which_providers_meet_a_need;
