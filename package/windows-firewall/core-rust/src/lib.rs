//! # wfwc-core
//!
//! The engine shared by the `wfwc` CLI and the `wfwc-svc` Windows Service.
//!
//! ## Layering
//!
//! ```text
//!   model.rs      plain data: Rule, Direction, Action, Profiles
//!   identity.rs   how a wfwc rule is recognised among ~500 others
//!   backend.rs    trait FirewallBackend  <- the seam
//!     backend_com*.rs   the real INetFwPolicy2 implementation (unsafe lives here)
//!     backend_fake.rs   in-memory implementation for tests
//! ```
//!
//! Nothing above `backend.rs` knows COM exists,
//! which is what lets the whole
//! reconciler be unit-tested without admin rights or a firewall.
//!
//! ## The one thing to understand before reading further
//!
//! `INetFwRule` has **no unique identifier**.
//! Its `Name` is what PowerShell calls
//! `DisplayName`:
//! mutable,
//! locale-dependent,
//! and explicitly permitted to be
//! duplicated.
//! `INetFwRules::Item` and `Remove` address rules by that name,
//! and `Remove`'s behaviour when several rules match is undocumented.
//!
//! wfwc therefore synthesises identity:
//! it tags every rule it creates with
//! [`GROUP`] and embeds a random 12-hex-character id in the display name.
//! That is only sound because wfwc restricts itself to rules it created — it reads
//! everything,
//! but it never modifies a rule it did not write.

// Deny a few classes of mistake that are easy to make in a crate with a COM
// backend. `unsafe_op_in_unsafe_fn` in particular: without it, the whole body of
// an `unsafe fn` is implicitly an unsafe block, which hides which operation is
// actually the dangerous one.
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(not(windows))]
compile_error!(
    "wfwc manages the Windows Firewall and builds for Windows only; on another system pass --target x86_64-pc-windows-gnu"
);

pub mod audit;
pub mod backend;
pub mod backend_com;
mod backend_com_enum;
mod backend_com_properties;
pub mod backend_fake;
pub mod blocked;
pub mod compose;
pub mod config;
pub mod config_store;
pub mod elevation;
pub mod error;
pub mod event_log;
pub mod event_xml;
pub mod guard;
pub mod history;
pub mod identity;
pub mod ipc;
pub mod journal;
pub mod listeners;
pub mod lock;
pub mod model;
pub mod network;
pub mod own;
pub mod plan;
pub mod policy;
pub mod reach;
pub mod reconcile;
pub mod rule_lookup;
pub mod scan;
pub mod scan_path;
pub mod scan_pe;
pub mod services;
pub mod sweep;
pub mod system_text;
#[cfg(test)]
mod test_folder;

pub use error::{
    Result,
    WfwcError,
};

/// The value wfwc writes into every rule's `Grouping` field.
///
/// Doubles as the cheap first-pass filter when scanning the rule list:
/// on a real
/// machine this string compare rejects ~500 rules before anything has to parse a
/// description.
/// It also gives free grouping in `wf.msc` and makes
/// `Get-NetFirewallRule -Group wfwc` work from PowerShell.
///
/// A literal string is correct here.
/// The `INetFwRule` remarks table claims
/// `Grouping` must be an indirect `@dll,-id` reference,
/// but `put_Grouping`'s own
/// documentation says the indirect form is one option,
/// not a requirement — and
/// it is what `New-NetFirewallRule -Group` writes.
pub const GROUP: &str = "wfwc";

/// The group used by integration tests,
/// so a crashed test run can be cleaned up
/// wholesale and can never be confused with real rules.
pub const TEST_GROUP: &str = "wfwc-itest";
