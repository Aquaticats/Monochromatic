//! What:
//! The lines this command says about the versions of a tool it keeps only because no order here places them,
//! for the version directories the other routes install into and for the versions under the `cargo` route.
//! Why:
//! Such a version is kept instead of deleted,
//! so it stays for ever without a word unless a line names it;
//! naming it changes no decision,
//! because every name here is one the keep rule already keeps;
//! and the two routes read one rule,
//! so their lines are built in one place rather than twice with a chance to differ.
//! It sits in a file of its own because the prune next to it is longer than a person reads at once.
//! A caller imports from `the_prune_itself` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-versions-no-order-places-it-says.ts
//! function sayTheLinesAboutTheVersionsNoOrderPlaces(walk: WhatTheWalkJudges, present: Map<string, PresentVersion[]>, named: NamedByTheLocks): void;
//! ```

/// Imports the sorted collection the `cargo` route's crates are held in.
/// Why:
/// The scan of the versions installed now is read as this collection,
/// so the lines about the crate route are built from it.
use std::collections::BTreeMap;

/// Imports the record of one tool's versions kept for want of an order,
/// and the line about it.
use super::super::the_names_kept_for_want_of_an_order::{
    AVersionKeptForWantOfAnOrder,
    the_kept_name_line,
};
/// Imports the `cargo` route's rule for the names it keeps that way,
/// and the version directories it reads.
use super::super::the_rule_that_decides_what_goes::{
    PresentVersion,
    plan_the_names_kept_for_want_of_an_order,
};
/// Imports the walk over the version directories the other routes install into,
/// which holds the names it keeps for want of an order.
use super::super::the_version_directories_under_the_toolchain_root::WhatTheWalkJudges;
/// Imports every version the known locks name.
use super::super::what_the_known_locks_name::NamedByTheLocks;

/// What:
/// Says one line on standard error for each tool whose versions this rule cannot place,
/// and for each crate of the `cargo` route in that state.
/// Why:
/// This runs before the first deletion of a pass,
/// so the lines describe what stayed rather than what a later state holds;
/// the names come from the same answers the deletions were decided from,
/// so no line can name a version the same run deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayTheLinesAboutTheVersionsNoOrderPlaces(walk, present, named): void {
///   for (const kept of walk.keptForWantOfAnOrder) say(theKeptNameLine(kept));
///   for (const [crate, versions] of planTheNamesKeptForWantOfAnOrder(present, named.crates)) say(theKeptNameLine({ tool: crate, versions }));
/// }
/// ```
pub(super) fn say_the_lines_about_the_versions_no_order_places(
    walk: &WhatTheWalkJudges,
    present: &BTreeMap<String, Vec<PresentVersion>>,
    named: &NamedByTheLocks,
) {
    // What: one line per tool directory whose versions the walk keeps for want of an order.
    // Why: those names came from the listing this run judged, so the line names what stands in the store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const kept of walk.keptForWantOfAnOrder) say(theKeptNameLine(kept));
    // ```
    for kept in &walk.kept_for_want_of_an_order {
        crate::notices::say(&the_kept_name_line(kept));
    }
    // What: one line per crate whose versions the `cargo` route's rule keeps for want of an order.
    // Why: that route reads the same keep rule, so a crate in the same state is owed the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [crate, versions] of planTheNamesKeptForWantOfAnOrder(present, named.crates)) say(theKeptNameLine({ tool: crate, versions }));
    // ```
    for (crate_name, versions) in plan_the_names_kept_for_want_of_an_order(present, &named.crates) {
        crate::notices::say(&the_kept_name_line(&AVersionKeptForWantOfAnOrder {
            tool: crate_name,
            versions,
        }));
    }
}
