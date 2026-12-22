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
//! which is what lets the whole reconciler be unit-tested without admin rights or a firewall.
//!
//! ## The one thing to understand before reading further
//!
//! `INetFwRule` has **no unique identifier**.
//! Its `Name` is what PowerShell calls `DisplayName`:
//! mutable,
//! locale-dependent,
//! and explicitly permitted to be duplicated.
//! `INetFwRules::Item` and `Remove` address rules by that name,
//! and `Remove`'s behaviour when several rules match is undocumented.
//!
//! wfwc therefore synthesises identity:
//! it tags every rule it creates with [`GROUP`] and embeds a random 12-hex-character id in the display name.
//! That is only sound because wfwc restricts itself to rules it created — it reads everything,
//! and its folder rules and service never modify a rule they did not write.
//! A person may change any rule by naming it in a command.

// Deny a few classes of mistake that are easy to make in a crate with a COM
// backend. `unsafe_op_in_unsafe_fn` in particular: without it, the whole body of
// an `unsafe fn` is implicitly an unsafe block, which hides which operation is
// actually the dangerous one.
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(not(windows))]
compile_error!(
    "wfwc manages the Windows Firewall and builds for Windows only; on another system pass --target x86_64-pc-windows-gnu"
);

/// What:
///     `mod audit;` declares the module in `src/audit.rs`,
///     which covers:
///     Whether Windows records refused connections,
///     and switching that on or off.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as audit from './audit';
/// ```
pub mod audit;
/// What:
///     `mod backend;` declares the module in `src/backend.rs`,
///     which covers:
///     The seam between the engine and the actual Windows Firewall.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as backend from './backend';
/// ```
pub mod backend;
/// What:
///     `mod backend_com;` declares the module in `src/backend_com.rs`,
///     which covers:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as backend_com from './backend_com';
/// ```
pub mod backend_com;
/// What:
///     `mod backend_com_enum;` declares the module in `src/backend_com_enum.rs`,
///     which covers:
///     Enumerating `INetFwRules`.
/// Why:
///     It is kept private to this crate because only the modules here call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./backend_com_enum`
/// ```
mod backend_com_enum;
/// What:
///     `mod backend_com_properties;` declares the module in `src/backend_com_properties.rs`,
///     which covers:
///     Reading and writing every property of one `INetFwRule`.
/// Why:
///     It is kept private to this crate because only the modules here call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./backend_com_properties`
/// ```
mod backend_com_properties;
/// What:
///     `mod backend_fake;` declares the module in `src/backend_fake.rs`,
///     which covers:
///     An in-memory `FirewallBackend` for tests.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as backend_fake from './backend_fake';
/// ```
pub mod backend_fake;
/// What:
///     `mod blocked;` declares the module in `src/blocked.rs`,
///     which covers:
///     Connections Windows refused,
///     read from the security log.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as blocked from './blocked';
/// ```
pub mod blocked;
/// What:
///     `mod compose;` declares the module in `src/compose.rs`,
///     which covers:
///     Turning an intent ("block this program outbound") into a [`NewRule`].
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as compose from './compose';
/// ```
pub mod compose;
/// What:
///     `mod config;` declares the module in `src/config.rs`,
///     which covers:
///     The watch list:
///     what it holds and how it is spelled on disk.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as config from './config';
/// ```
pub mod config;
/// What:
///     `mod config_store;` declares the module in `src/config_store.rs`,
///     which covers:
///     Where the watch list lives,
///     and why its permissions are a security control.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as config_store from './config_store';
/// ```
pub mod config_store;
/// What:
///     `mod elevation;` declares the module in `src/elevation.rs`,
///     which covers:
///     Is this process running elevated?
///     wfwc checks this *before* building a mutation plan rather than discovering it from an `E_ACCESSDENIED` halfway through applying one.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as elevation from './elevation';
/// ```
pub mod elevation;
/// What:
///     `mod error;` declares the module in `src/error.rs`,
///     which covers:
///     One error type for the whole engine.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as error from './error';
/// ```
pub mod error;
/// What:
///     `mod event_log;` declares the module in `src/event_log.rs`,
///     which covers:
///     Asking the Windows event log for events,
///     without Event Viewer.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as event_log from './event_log';
/// ```
pub mod event_log;
/// What:
///     `mod event_xml;` declares the module in `src/event_xml.rs`,
///     which covers:
///     Reading the few fields wfwc needs from one Windows event's XML.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as event_xml from './event_xml';
/// ```
pub mod event_xml;
/// What:
///     `mod guard;` declares the module in `src/guard.rs`,
///     which covers:
///     Guard rails.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as guard from './guard';
/// ```
pub mod guard;
/// What:
///     `mod history;` declares the module in `src/history.rs`,
///     which covers:
///     What changed in the firewall and what the wfwc service reported,
///     without Event Viewer.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as history from './history';
/// ```
pub mod history;
/// What:
///     `mod identity;` declares the module in `src/identity.rs`,
///     which covers:
///     How wfwc recognises its own rules among the ~500 already on a machine.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as identity from './identity';
/// ```
pub mod identity;
/// What:
///     `mod ipc;` declares the module in `src/ipc.rs`,
///     which covers:
///     The CLI ↔ service protocol.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as ipc from './ipc';
/// ```
pub mod ipc;
/// What:
///     `mod journal;` declares the module in `src/journal.rs`,
///     which covers:
///     A record of the changes a person made,
///     so each one can be taken back.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as journal from './journal';
/// ```
pub mod journal;
/// What:
///     `mod listeners;` declares the module in `src/listeners.rs`,
///     which covers:
///     Which program is waiting for connections on each port,
///     without `netstat`.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as listeners from './listeners';
/// ```
pub mod listeners;
/// What:
///     `mod lock;` declares the module in `src/lock.rs`,
///     which covers:
///     A machine-wide lock around firewall mutations.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as lock from './lock';
/// ```
pub mod lock;
/// What:
///     `mod model;` declares the module in `src/model.rs`,
///     which covers:
///     The rule model:
///     plain data,
///     no COM,
///     no I/O.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as model from './model';
/// ```
pub mod model;
/// What:
///     `mod network;` declares the module in `src/network.rs`,
///     which covers:
///     Whether Windows treats each connected network as public or private.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as network from './network';
/// ```
pub mod network;
/// What:
///     `mod own;` declares the module in `src/own.rs`,
///     which covers:
///     Which watch owns a given executable.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as own from './own';
/// ```
pub mod own;
/// What:
///     `mod plan;` declares the module in `src/plan.rs`,
///     which covers:
///     Mutations as data.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as plan from './plan';
/// ```
pub mod plan;
/// What:
///     `mod policy;` declares the module in `src/policy.rs`,
///     which covers:
///     Changing the firewall's default posture,
///     survivably.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as policy from './policy';
/// ```
pub mod policy;
/// What:
///     `mod reach;` declares the module in `src/reach.rs`,
///     which covers:
///     Deciding whether the firewall lets one kind of traffic through,
///     and why.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as reach from './reach';
/// ```
pub mod reach;
/// What:
///     `mod reconcile;` declares the module in `src/reconcile.rs`,
///     which covers:
///     Desired state versus actual state,
///     expressed as a [`Plan`].
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as reconcile from './reconcile';
/// ```
pub mod reconcile;
/// What:
///     `mod rule_lookup;` declares the module in `src/rule_lookup.rs`,
///     which covers:
///     Naming any rule,
///     including ones wfwc did not create,
///     by something a person can type.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as rule_lookup from './rule_lookup';
/// ```
pub mod rule_lookup;
/// What:
///     `mod scan;` declares the module in `src/scan.rs`,
///     which covers:
///     Walking a watched directory tree.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as scan from './scan';
/// ```
pub mod scan;
/// What:
///     `mod scan_path;` declares the module in `src/scan_path.rs`,
///     which covers:
///     Path handling,
///     and specifically the `\\?\` problem.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as scan_path from './scan_path';
/// ```
pub mod scan_path;
/// What:
///     `mod scan_pe;` declares the module in `src/scan_pe.rs`,
///     which covers:
///     Is this file actually a Windows executable?
///     Extension matching alone is not enough,
///     for two reasons: * A `.exe` that is not a PE binary produces a firewall rule that can never match anything.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as scan_pe from './scan_pe';
/// ```
pub mod scan_pe;
/// What:
///     `mod services;` declares the module in `src/services.rs`,
///     which covers:
///     Which Windows services run inside each process.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as services from './services';
/// ```
pub mod services;
/// What:
///     `mod sweep;` declares the module in `src/sweep.rs`,
///     which covers:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as sweep from './sweep';
/// ```
pub mod sweep;
/// What:
///     `mod system_text;` declares the module in `src/system_text.rs`,
///     which covers:
///     Turning what Windows reports into text a person can read.
/// Why:
///     It is public so the CLI,
///     service and library callers can use the engine code in that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as system_text from './system_text';
/// ```
pub mod system_text;
/// What:
///     `mod test_folder;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `lib.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
mod test_folder;

/// What:
///     `use use error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the `use error` module.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job: # wfwc-core The engine shared by the `wfwc` CLI and the `wfwc-svc` Windows Service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from 'use error';
/// ```
pub use error::{
    Result,
    WfwcError,
};

/// The value wfwc writes into every rule's `Grouping` field.
///
/// Doubles as the cheap first-pass filter when scanning the rule list:
/// on a real machine this string compare rejects ~500 rules before anything has to parse a description.
/// It also gives free grouping in `wf.msc` and makes `Get-NetFirewallRule -Group wfwc` work from PowerShell.
///
/// A literal string is correct here.
/// The `INetFwRule` remarks table claims `Grouping` must be an indirect `@dll,-id` reference,
/// but `put_Grouping`'s own documentation says the indirect form is one option,
/// not a requirement — and it is what `New-NetFirewallRule -Group` writes.
pub const GROUP: &str = "wfwc";

/// The group used by integration tests,
/// so a crashed test run can be cleaned up wholesale and can never be confused with real rules.
pub const TEST_GROUP: &str = "wfwc-itest";
