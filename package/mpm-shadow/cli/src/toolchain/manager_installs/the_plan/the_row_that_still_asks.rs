//! What:
//! Three questions the plan asks of a row of this scope's lock:
//! whether it still asks for the install an entry records,
//! what version it names now,
//! and whether the version a manager lists is the one the record names,
//! together with what this run's own install step did.
//! Why:
//! `the_plan` decides what leaves and what stays,
//! and these are the answers its decision reads from a row and from the run;
//! they stand apart from the plan itself because that file is at the crate's file-size limit.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ThisRun = { installed: string[]; failed: string[] };
//! export function theLockStillAsks(tool: LockedTool, entry: Entry): boolean;
//! export function theEntryBroughtTo(entry: Entry, tool: LockedTool): Entry;
//! export function theListingIsTheRecordedOne(manager: Manager, listed: string, recorded: string): boolean;
//! ```

/// Imports `LockedTool` from `super::super::super::model`.
use super::super::super::model::LockedTool;
/// Imports the rule that says what package a row installs,
/// and what a row's compared text is.
use super::super::super::observe::{
    compared_with_lock,
    package_name,
};
/// Imports what this crate compares a listed version with.
use super::super::super::parse_output::{
    normalize_version,
    version_matches,
};
/// Imports the entry and the managers it names.
use super::super::the_record::{
    Entry,
    Manager,
};

/// What:
/// What this run's own install step did,
/// which only an install run can say.
/// Why:
/// Two questions need it and a lock cannot answer either:
/// whether a row's new install was made,
/// which is what lets the old one leave,
/// and whether this tool put the version there,
/// which is what a record may be renewed on.
/// `prune --managers` and `list` pass nothing,
/// because neither installs anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThisRun = { installed: string[]; failed: string[] };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ThisRun<'a> {
    /// The rows this run's install or reconcile completed.
    pub installed: &'a [String],
    /// The rows whose install failed,
    /// which are kept whether or not they still ask for the same install.
    pub failed: &'a [String],
}

/// What:
/// Whether a row of this scope's lock still asks for the same install this entry records:
/// the same row,
/// route and package,
/// whatever version or channel it names now.
/// Why:
/// A row that still installs the same tool through the same manager is not stale,
/// whatever version or channel it names now:
/// a package row's version moves under a request that still names the package,
/// and a rustup channel that moved is the same row installing a toolchain through the same manager.
/// So its install stays even when this run's install of it failed,
/// and only a row that left,
/// or that now installs by another route or another package,
/// stops asking for the manager install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLockStillAsks(tool: LockedTool, entry: Entry): boolean
/// ```
pub fn the_lock_still_asks(
    tool: &LockedTool,
    entry: &Entry,
) -> bool {
    if tool.declaration.id != entry.id || tool.declaration.route != entry.route {
        return false;
    }
    return match entry.manager {
        // The package is the tool a pnpm or uv row installs, so a row that names another package asks for
        // another install; its version may move under the same package and the row has not left.
        Manager::Pnpm | Manager::Uv => package_name(tool) == entry.package,
        // What: a rustup row asks for the channel it names now.
        // Why: a channel is a toolchain of its own, so a row that moved from `nightly-2026-11-27` to
        //  `nightly-2026-11-28` or from `1.80.0` to `1.81.0` asks for another install,
        //  and the one it left stays on the machine in no record otherwise
        //  (the second-pass read of `0.2.7-alpha.25`, F5).
        Manager::Rustup => tool.rustup_channel() == entry.package,
        // The `bin` CLI's programs are what its entry names, and one entry is decided as a whole.
        Manager::Bin => true,
    };
}

/// What:
/// The entry as the row that still asks for it names it now:
/// its recorded version,
/// and (for a rustup row) its recorded channel,
/// follow the row.
/// Why:
/// The version a later run judges is the recorded one,
/// so a record left at the version a row has moved away from would name an install nothing asks for;
/// the programs stay as they were recorded,
/// because they are what the manager installed for the row that existed then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntryBroughtTo(entry: Entry, tool: LockedTool): Entry
/// ```
pub fn the_entry_brought_to(
    entry: &Entry,
    tool: &LockedTool,
) -> Entry {
    let mut brought: Entry = entry.clone();
    brought.version = compared_with_lock(tool).to_string();
    if entry.manager == Manager::Rustup {
        // A rustup entry's package is the channel itself, which is the text its version holds too.
        brought.package = brought.version.clone();
    }
    return brought;
}

/// What:
/// Whether the version a manager lists is the one the record names.
/// Why:
/// For a pnpm package,
/// a uv tool and a `bin` program the version is the identity,
/// so only an equal version is the install this tool made:
/// a pre-release of the recorded version is another build,
/// which a person or another program put there,
/// and it stays.
/// A rustup channel is written with a host suffix that the lock does not carry
/// (`nightly-2026-10-21-x86_64-unknown-linux-gnu` for `nightly-2026-10-21`),
/// so that one is compared with the suffix rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theListingIsTheRecordedOne(manager: Manager, listed: string, recorded: string): boolean {
///   if (manager === Manager.Rustup) return versionMatches(listed, recorded);
///   return normalizeVersion(listed) === normalizeVersion(recorded);
/// }
/// ```
pub(super) fn the_listing_is_the_recorded_one(
    manager: Manager,
    listed: &str,
    recorded: &str,
) -> bool {
    if manager == Manager::Rustup {
        return version_matches(listed, recorded);
    }
    return normalize_version(listed) == normalize_version(recorded);
}
