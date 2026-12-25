//! What:
//!  The section `doctor` prints for the ZFS route:
//!  one summary per check,
//!  in the checks' own order,
//!  answered from one gather of this machine's facts,
//!  a Sanoid finding's evidence and correction,
//!  and observations about clone records or ordinary worktrees.
//! Why:
//!  Plan step 18 wires the checks and the gather into `doctor`,
//!  so a person reads the boot plan,
//!  the covered entry's flag and a clone's holders instead of guessing them
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 18,
//!  "What it builds";
//!  `package/git-policy/cli/SPEC.md`,
//!  "### Doctor").
//!  The section is built from the value the gather answered,
//!  so a control hands it facts a fixture built and reads every line,
//!  and `the_machines_route_section` is the one call the report makes on this machine.
//!  A check whose read the machine refused prints the unknown the gather
//!  recorded rather than the pass an empty list it left would earn,
//!  and a command a check holds prints as that check worded it,
//!  so no second spelling of a root-once command can drift from the check's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const section = theRouteSection(gathered); // 'git monochromatic-git-policy-cli doctor: zfs route: …\nzfs: device: pass: …\n…'
//! ```

/// The gather of every machine fact the checks read,
/// the value it answers,
/// and the sentence it answers instead when the layout cannot be named.
use super::the_machines_route_facts::{
    MachineFactsRefusal,
    MachineRouteFacts,
    gather_the_machine_route_facts,
};
/// The place the store is read from.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_route_places::TheRoutePlaces;
/// The store folder the removal acts on.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::SlotIdentityStore;
/// One check and its answer,
/// which `line` spells as the report prints it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// Every check's answer from one set of facts,
/// in the order the design prints them.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks::route_checks_with_inventory;
/// The removal of the two known staging forms,
/// its request,
/// its answer and its refusal.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    store_staging_removal::StagingRemoval,
    store_staging_removal::StagingRemovalRefusal,
    store_staging_removal::StagingRemovalRequest,
    store_staging_removal::remove_known_staging_forms,
};
/// A borrowed path,
/// which the repository's common directory is.
use std::path::Path;
/// What:
///  `RefCell` is a box whose contents can be changed through a shared reference,
///  checked while the program runs.
/// Why:
///  The report's sections are handed one viewpoint they only read,
///  and the counted lines must still be written into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: any object a caller holds can be changed.
/// ```
use std::cell::RefCell;
/// The short form of this section,
/// which counts what needs nobody.
use super::the_short_route_section::the_short_route_section;

/// What:
///  The start of the ZFS heading in the report.
///  Check summaries start with `zfs:` and a repair may span several lines.
/// Why:
///  This marker identifies the section on standard error.
///  Read the following lines too so the report keeps the setting or command a finding asks the reader to use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUTE_SECTION_MARKER = 'git monochromatic-git-policy-cli doctor: zfs route:';
/// ```
pub(crate) const ROUTE_SECTION_MARKER: &str = "git monochromatic-git-policy-cli doctor: zfs route:";

/// The account could list the records and nothing needs a per-clone check.
pub(super) const NO_BINDINGS: &str = "no managed worktree bindings were found in the checkout";

/// What:
///  The Sanoid comparison's evidence and corrections in their original order.
/// Why:
///  The summary names the affected fields.
///  Only the details name their datasets and repairs.
///  A partial comparison can prove a drift before it stops.
///  Its final reason already appears in the summary,
///  and a refused read replaces the whole comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const details = unreadSanoid ? [] : reasonAtEnd ? lines.slice(0, -1) : lines;
/// ```
fn the_sanoid_details(facts: &MachineRouteFacts) -> &[String] {
    for read in facts.unread.iter() {
        if read.check == Check::Sanoid {
            return &[];
        }
    }
    let comparison = &facts.route.sanoid;
    if let CheckOutcome::Unknown {
        reason,
    } = &comparison.outcome
        && let Some((last, findings)) = comparison.lines.split_last()
        && last.strip_prefix("unknown: ") == Some(reason.as_str())
    {
        return findings;
    }
    return &comparison.lines;
}

/// The lines that follow one check's own line:
/// Sanoid's evidence and corrections,
/// and the sweep's progress under readiness.
pub(super) fn the_details_under(
    facts: &MachineRouteFacts,
    check: Check,
) -> &[String] {
    return match check {
        Check::Sanoid => the_sanoid_details(facts),
        Check::Readiness => &facts.sweep_progress,
        // `&[]` lends an empty list: the other checks have no further lines.
        _ => &[],
    };
}

/// What:
///  The section's text for one gathered value of this machine's facts:
///  the marker and what the lines are,
///  one line per check followed by any Sanoid evidence and corrections,
///  and any observations from listing this checkout's worktrees.
/// Why:
///  The report prints one order,
///  the design's,
///  so two runs of one machine are comparable,
///  and every answer comes from the one value,
///  so no line can judge a state another line already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const section = theRouteSection(gathered); // heading, summaries, corrections and worktree observations
/// ```
pub(crate) fn the_route_section(facts: &MachineRouteFacts) -> String {
    // What:     `format!` builds the marker line once, with the section's own words after it.
    // Why:      The marker introduces the checks and their details on standard error.
    let mut section: String = format!(
        "{ROUTE_SECTION_MARKER} the checks below were answered from one gather of this machine's facts\n"
    );
    for report in the_lines_the_section_prints(facts) {
        // What:     `line` is the check's own spelling of its answer, which is what the section prints.
        // Why:      A command a check holds reaches the person exactly as the check worded it.
        section.push_str(report.line().as_str());
        // What:     one line feed per report, because `line` carries none.
        // Why:      Each check gets its own row, as every other section of the report writes them.
        section.push('\n');
        for detail in the_details_under(facts, report.check) {
            section.push_str(detail);
            section.push('\n');
        }
    }
    if facts.route.clones.is_empty() && facts.clone_listing.is_empty() {
        section.push_str(format!("{ROUTE_SECTION_MARKER} {NO_BINDINGS}\n").as_str());
    }
    for line in &facts.clone_listing {
        section.push_str(format!("{ROUTE_SECTION_MARKER} {line}\n").as_str());
    }
    return section;
}

/// What:
///  The live section:
///  one gather of this machine's facts,
///  or the one line that says why no check could be answered at all.
/// Why:
///  `doctor` calls this once per run,
///  so every check of the section sees the same facts and no read is made twice,
///  and a machine whose route layout cannot be named reads which file that was
///  instead of a report about names nobody read.
///  The repository's common Git directory is the one `doctor` already read,
///  so the claims beside the copy journal are read at the repository's own place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const section = theMachinesRouteSection(common); // theRouteSection(gathered) or one refusal line
/// ```
pub(crate) fn the_machines_route_section(
    common: &Path,
    counted: Option<&RefCell<Vec<String>>>,
) -> String {
    // What:     the places this machine's route is read from, which name the store the removal acts on.
    // Why:      One value names every path, so the section and the removal cannot disagree about the store's folder.
    let places: TheRoutePlaces = TheRoutePlaces::live();
    let mut section: String = match gather_the_machine_route_facts(common) {
        // What:     `match` on an `Option`: `Some` holds the list the short report counts into,
        //           `None` asks for every line. `borrow_mut` takes that list for writing.
        // Why:      the counts are printed after everything that needs a person, by the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return counted ? shortRouteSection(gathered, counted) : theRouteSection(gathered);
        // ```
        Ok(gathered) => match counted {
            Some(list) => the_short_route_section(&gathered, &mut list.borrow_mut()),
            None => the_route_section(&gathered),
        },
        Err(refusal) => the_one_line_of_a_refused_gather(&refusal),
    };
    // What:     the two known staging forms a killed writer left, removed after every line above was read.
    // Why:      The step's one write comes after the count and age are reported, so a person reads what was there before it went.
    let removal: Result<StagingRemoval, StagingRemovalRefusal> = the_staging_forms_removed(&places);
    // `if let` runs this block only for a short report whose removal found nothing to remove:
    // that line needs nobody, so it is counted.
    if let Some(list) = counted
        && matches!(&removal, Ok(taken) if taken.removed.is_empty())
    {
        list.borrow_mut()
            .push(String::from("zfs: staging forms: none to remove"));
        return section;
    }
    section.push_str(the_staging_forms_line(&removal).as_str());
    return section;
}

/// What:
///  The one line a gather that refused answers:
///  the section's marker,
///  and the gather's own sentence about the file and the cause.
/// Why:
///  A person learns the one read that stopped the report and what settles it,
///  and the line is built here rather than inside the report's own call,
///  so a control reads the line this build prints for a refusal,
///  without this machine's configuration file,
///  its pool or its `/run` folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theOneLineOfARefusedGather(refusal); // 'git … doctor: zfs route: no check could be answered: <why>\n'
/// ```
pub(crate) fn the_one_line_of_a_refused_gather(refusal: &MachineFactsRefusal) -> String {
    // What:     `format!` puts the gather's own sentence after the marker, which already names the file and the cause.
    // Why:      A person learns the one read that stopped the report and what settles it.
    return format!(
        "{ROUTE_SECTION_MARKER} no check could be answered: {}\n",
        refusal.why
    );
}

/// What:
///  The two known staging forms a killed writer left,
///  removed from the store folder the places name.
/// Why:
///  The project gave this removal to `doctor` while the store's sweep stays unlisted,
///  and only the two forms this layout's writers make are removed,
///  so a stranger's dot entry and every record keep their bytes
///  (`doc/decision/cli-git-zfs-slot-identity-store-format.md`,
///  "Who removes a killed writer's staging file").
///  A store this account may not open answers the store's own refusal rather
///  than a report of a folder nobody listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removal = theStagingFormsRemoved(places); // { removed: [...] } | { why }
/// ```
fn the_staging_forms_removed(
    places: &TheRoutePlaces
) -> Result<StagingRemoval, StagingRemovalRefusal> {
    let store: SlotIdentityStore =
        match SlotIdentityStore::open_under_root_control(places.store.as_path()) {
            Ok(opened) => opened,
            // What:     `format!`-free shape of the removal's refusal: the store's own message, which names the file and the cause.
            // Why:      The removal travels with the store's vocabulary instead of a second one, so a person acts on the same words.
            Err(refusal) => {
                return Err(StagingRemovalRefusal {
                    why: refusal.message(),
                });
            }
        };
    return remove_known_staging_forms(StagingRemovalRequest {
        store: &store,
    });
}

/// What:
///  The one line that says what became of the two known staging forms:
///  the names removed,
///  that there was none,
///  or why they could not be removed.
/// Why:
///  A removal nobody reports is a change to a person's store they never learn of,
///  and the decision gives `doctor` this one write,
///  so the line says which names went and,
///  when none could be removed,
///  the store's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theStagingFormsLine(removal); // 'git … doctor: zfs route: removed …'
/// ```
pub(crate) fn the_staging_forms_line(
    removal: &Result<StagingRemoval, StagingRemovalRefusal>
) -> String {
    // What:     `taken` is the removal's answer, or the line its refusal prints, which ends the function.
    // Why:      The three answers read as three lines, and only one of them has no names to spell.
    let taken: &StagingRemoval = match removal {
        Ok(done) => done,
        // What:     `format!` puts the store's own words about why nothing could go after the marker.
        // Why:      A person learns which file refused and what settles it, not only that a removal failed.
        Err(refusal) => {
            return format!(
                "{ROUTE_SECTION_MARKER} the two known staging forms were not removed: {}\n",
                refusal.why
            );
        }
    };
    if taken.removed.is_empty() {
        // What:     `format!` writes the one line a store holding neither form answers.
        // Why:      A person reads that nothing was there, which is not the same answer as a removal that failed.
        return format!(
            "{ROUTE_SECTION_MARKER} the store held neither of the two known staging forms a killed writer leaves, so nothing was removed\n"
        );
    }
    // What:     `join` spells every removed name in the order the folder listed them.
    // Why:      A person learns exactly which leftovers went, and a control compares them with the names it planted.
    let names: String = taken.removed.join(", ");
    // What:     `format!` writes the marker and the names the removal answered with.
    // Why:      A leftover removed without a word would be a change to the store nobody could account for.
    return format!(
        "{ROUTE_SECTION_MARKER} removed the known staging names a killed writer left: {names}\n"
    );
}

/// What:
///  Every line the section prints,
///  in the checks' order,
///  with the gather's unknown standing where its check's own line would.
/// Why:
///  A list a failed read left empty answers a pass without proving anything,
///  so the gather records the unknown beside the facts,
///  and this puts that unknown in the line's own place rather than after every check,
///  where a person would read a pass and a refusal about the same check.
///  A check the report prints no line for,
///  as a slot's identity is when no slot was listed,
///  still takes its unknown,
///  placed where the design's order puts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = theLinesTheSectionPrints(facts); // routeChecks(facts.route) with each unread's check replaced by its unknown
/// ```
pub(super) fn the_lines_the_section_prints(facts: &MachineRouteFacts) -> Vec<CheckReport> {
    // What:     `route_checks` answers every check from the gathered facts, in the design's order.
    // Why:      The section prints that list and decides no order of its own.
    let mut lines: Vec<CheckReport> =
        route_checks_with_inventory(&facts.route, facts.empty_inventory, &facts.records_left);
    for unread in &facts.unread {
        // What:     `position` finds the first line of the check the failed read fed.
        // Why:      The unknown takes that line's place, so the two never stand for one check.
        let mut first: Option<usize> = None;
        for (at, report) in lines.iter().enumerate() {
            if report.check == unread.check {
                first = Some(at);
                break;
            }
        }
        // What:     `match` takes the first line's place where one stands, and otherwise the place the design orders this check at.
        // Why:      A check no line was printed for still reads where its neighbours are read.
        let at: usize = match first {
            Some(index) => index,
            None => {
                let mut after: Option<usize> = None;
                for (at, report) in lines.iter().enumerate() {
                    if report.check > unread.check {
                        after = Some(at);
                        break;
                    }
                }
                after.unwrap_or(lines.len())
            }
        };
        // What:     `retain` drops every other line of that check, and `insert` writes the unknown where the first one stood.
        // Why:      One unknown stands for the check, whatever count of slots or datasets its lines would have covered.
        let mut kept: Vec<CheckReport> = Vec::new();
        for report in lines.into_iter() {
            if report.check != unread.check {
                kept.push(report);
            }
        }
        lines = kept;
        lines.insert(at, unread.clone());
    }
    return lines;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_route_section_tests.rs"]
mod tests;

/// The section's two arms on a machine where nothing of the route is configured,
/// and on a gather that could not name the layout,
/// which no control read before this one.
#[cfg(test)]
#[path = "the_route_section_when_nothing_is_configured_tests.rs"]
mod when_nothing_is_configured;
