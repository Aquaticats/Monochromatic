//! Gathers once every fact of this machine that the ZFS route's doctor checks read,
//! the account and its groups with the grants the kernel answers on the route's two datasets,
//! and prints the route's own section:
//! one line per check in the checks' order,
//! each answered from that one gather.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_delegation_read.rs`:
//!   the account's effective delegation over the two datasets.
//! - `the_names_in_the_clone_record_folder.rs`:
//!   the slots the account's records name and any refused listings.
//! - `the_owed_destruction_notes.rs`:
//!   the owed destructions doctor lists from the plan folder.
//! - `the_missing_slots_with_nothing_left.rs`:
//!   the recorded slots whose folder is gone with no clone,
//!   snapshot,
//!   registration,
//!   mount or clone record left.
//! - `the_managed_worktrees_read.rs`:
//!   per-clone evidence and ordinary Git registrations.
//! - `the_machine_route_facts_checks.rs`:
//!   whether the clone inventory is complete and empty,
//!   and the check one report belongs to.
//! - `the_machines_route_facts.rs`:
//!   one value of every fact above,
//!   the checks a failed read leaves unproven,
//!   and the one entry a report calls.
//! - `the_lines_of_the_route_section.rs`:
//!   the lines both forms of the section are built from.
//! - `the_short_route_section.rs`:
//!   the same facts with only what needs a person in full.
//! - `the_route_section.rs`:
//!   the `doctor` section the checks print from that one value,
//!   one line per check,
//!   and observations about binding files and ordinary registrations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gathered = gatherTheMachineRouteFacts(); // { route, unread } | { why }
//! const report = routeChecks(gathered.route);
//! const section = theMachinesRouteSection(); // what `doctor` prints
//! ```
/// The account's effective delegation.
mod the_delegation_read;
/// Per-clone checks and ordinary Git registrations.
mod the_managed_worktrees_read;
/// The recorded slots whose folder is gone with nothing else left.
mod the_missing_slots_with_nothing_left;
/// Account-owned record names,
/// without interpreting their contents.
mod the_names_in_the_clone_record_folder;
/// Owed destructions listed from the plan folder.
mod the_owed_destruction_notes;

/// The small readings of the machine route facts.
mod the_machine_route_facts_checks;

/// Every fact of this machine the checks read,
/// gathered once from the live system.
pub mod the_machines_route_facts;

/// What both forms of the section are built from.
mod the_lines_of_the_route_section;

/// The `doctor` section the checks print from one gather.
pub(crate) mod the_route_section;

/// The same section with what needs nobody counted instead of printed.
mod the_short_route_section;

/// This machine's route facts,
/// the checks a failed read leaves unproven,
/// and the sentence a gather that could not name the layout answers.
pub use the_machines_route_facts::{
    MachineFactsRefusal,
    MachineRouteFacts,
    gather_the_machine_route_facts,
};

/// The `doctor` section the checks print from one gather of these facts,
/// and the one call `doctor` makes on this machine.
pub(crate) use the_route_section::the_machines_route_section;

/// The section's marker and the section a control builds from its own facts,
/// which only controls read.
#[cfg(test)]
pub(crate) use the_lines_of_the_route_section::ROUTE_SECTION_MARKER;
#[cfg(test)]
pub(crate) use the_route_section::the_route_section;
