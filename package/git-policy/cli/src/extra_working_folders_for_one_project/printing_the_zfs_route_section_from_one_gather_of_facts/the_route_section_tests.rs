//! What:
//!  The controls of the section `doctor` prints for the ZFS route:
//!  one marker line,
//!  one line per check in the checks' own order,
//!  an unknown in the place of the check a failed read fed,
//!  the commands a check holds printed as that check worded them,
//!  and the one line that says which group this build gathers nothing for.
//! Why:
//!  Plan step 18's acceptance test asks that `doctor` report a partial read and
//!  the decided setup's commands,
//!  and that it report an unreadable or unproven check as unknown
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 18,
//!  "Acceptance tests").
//!  The section takes one gathered value,
//!  so these controls build that value from a fixture and read every line,
//!  and no control of this file reads this machine's store,
//!  device or `/run` folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const section = theRouteSection({ route: healthyRouteFacts(), unread: [] });
//! expect(section.split('\n')[0]).toContain(ROUTE_SECTION_MARKER);
//! ```

/// The value the section is built from,
/// which the gather answers.
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts::MachineRouteFacts;
/// The section itself,
/// the marker every line of it starts with,
/// and the line about the removal.
use super::{
    ROUTE_SECTION_MARKER,
    the_route_section,
    the_staging_forms_line,
};
/// Every check's answer,
/// which a control compares the section's lines with.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckReport,
    finding,
    unknown,
};
/// The checks over the healthy facts,
/// so a control knows the lines the section should hold without spelling them.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks::route_checks;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts::healthy_route_facts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_clone::healthy_clone;
/// One healthy dataset of each role,
/// one managed clone,
/// and the whole fact set every control starts from.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::{
    DatasetBuilder,
    dataset,
};
/// The checkout's path,
/// which the rebuilt dataset names as its mount point.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CHECKOUT;
/// A dataset's role and the snapshot directory's own words,
/// which the command a finding carries is built from.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    snapshot_directory_checks::SNAPDIR_HIDDEN,
    snapshot_directory_checks::SNAPDIR_PROPERTY,
    zfs_checks_dataset_roles::DatasetRole,
};
/// The removal's answer and its refusal,
/// which the line about it spells.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    store_staging_removal::StagingRemoval,
    store_staging_removal::StagingRemovalRefusal,
};
/// An owned path,
/// which the rebuilt checkout dataset holds.
use std::path::PathBuf;

/// One gathered value at the design's state,
/// with the clone group the way this build's gather leaves it.
fn the_gathers_own_shape() -> MachineRouteFacts {
    // What:     `healthy_route_facts` builds every fact a check reads, from the fixture's own constants.
    // Why:      The section judges facts, so a control hands it facts rather than this machine's own reads.
    let mut route = healthy_route_facts();
    // What:     an empty clone list, which is what `gather_the_machine_route_facts` answers in this build.
    // Why:      The fixture's healthy route holds one clone, and the section's sentence for a group nothing gathered is what `doctor` prints today.
    route.clones = Vec::new();
    // What:     `MachineRouteFacts` holds the facts and one unknown per check a read left unproven.
    // Why:      It is exactly the value the live gather answers, so the section is judged on the shape `doctor` hands it.
    return MachineRouteFacts {
        route,
        unread: Vec::new(),
        sweep_progress: Vec::new(),
    };
}

/// What:
///  A machine at the design's state prints the marker,
///  then one line per check in the order the checks answer,
///  then the line for the clone group this build gathered nothing for.
/// Why:
///  A person reads the route's report as one block whose order never moves
///  between two runs,
///  and a control finds the block's edge by the marker rather than by the
///  absence of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const section = theRouteSection(theGathersOwnShape());
/// expect(section).toContain(routeChecks(facts.route).map((r) => r.line()).join('\n'));
/// ```
#[test]
fn a_machine_at_the_design_s_state_prints_one_line_per_check_under_one_marker() {
    let facts: MachineRouteFacts = the_gathers_own_shape();
    let section: String = the_route_section(&facts);
    // What:     `lines` splits the section into its rows, which is what a person reads on standard error.
    // Why:      A control compares rows with the checks' own lines one at a time.
    let lines: Vec<&str> = section.lines().collect();
    let checks: Vec<CheckReport> = route_checks(&facts.route);
    assert!(lines[0].starts_with(ROUTE_SECTION_MARKER), "{}", lines[0]);
    // The marker opens the section, every check's own line follows in the checks' order, and the clone group's sentence ends it.
    assert_eq!(lines.len(), checks.len() + 2, "{section}");
    for (index, report) in checks.iter().enumerate() {
        assert_eq!(lines[index + 1], report.line(), "{section}");
    }
    let last: &str = lines[lines.len() - 1];
    assert!(
        last.starts_with(ROUTE_SECTION_MARKER) && last.contains("gathers no managed clone's facts"),
        "{section}"
    );
}

/// What:
///  A check whose read the machine refused prints the read's own reason,
///  in the check's own place,
///  and never a pass over the list the failed read left empty.
/// Why:
///  The store's four checks read one listing,
///  and a listing this account could not open leaves an empty list every one
///  of them would pass;
///  a person who read that pass would believe a store was proved.
///  A check whose line the report prints and one whose line it does not,
///  a slot's identity below an empty store,
///  both take their unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { ...theGathersOwnShape(), unread: [unknownOf(Check.StoreEntries, reason), unknownOf(Check.SlotIdentity, reason)] };
/// expect(theRouteSection(facts)).toContain(`zfs: store-entries: unknown: ${reason}`);
/// expect(theRouteSection(facts)).not.toContain('zfs: store-entries: pass:');
/// ```
#[test]
fn a_read_the_machine_refused_answers_unknown_and_never_pass() {
    let mut facts: MachineRouteFacts = the_gathers_own_shape();
    // What:     the words the store's own listing gives, which a failed read of it answers with.
    // Why:      The unknown carries the read's words rather than a vocabulary of this control's.
    let reason: &str = "the identity store in /var/lib/monochromatic-git-policy-cli/slots could not be opened for its listing (os error 13), so no record and no staging form was proved";
    facts.unread = vec![
        // What:     `CheckReport::new` pairs one check with one answer, which is the shape the gather answers.
        // Why:      The section puts each pair where that check's own line would stand.
        CheckReport::new(Check::StoreEntries, unknown(reason)),
        CheckReport::new(Check::SlotIdentity, unknown(reason)),
        CheckReport::new(Check::StagingForms, unknown(reason)),
    ];
    let section: String = the_route_section(&facts);
    for name in ["store-entries", "slot-identity", "staging-forms"] {
        // What:     `format!` spells the row the check's name and the reason the read gave.
        // Why:      A person reads one row per check and the store's own words about why it stands unknown.
        let expected: String = format!("zfs: {name}: unknown: {reason}");
        assert!(
            section.contains(expected.as_str()),
            "the section lost {expected}: {section}"
        );
        assert!(
            !section.contains(format!("zfs: {name}: pass:").as_str()),
            "the section passed a check the read refused: {section}"
        );
    }
    // What:     `lines` splits the section, so the order of the three rows can be read.
    // Why:      A refused store narrows the report to one slot's unknown where the design orders it, not to a row after every check.
    let lines: Vec<&str> = section.lines().collect();
    // What:     `position` finds each neighbour's row by the marker's own prefix and the check's name.
    // Why:      The slot's identity must read between the parent identity and the store's listing.
    let parent: usize = lines
        .iter()
        .position(|line| return line.starts_with("zfs: parent-identity: "))
        .expect("the parent identity's line");
    let slot: usize = lines
        .iter()
        .position(|line| return line.starts_with("zfs: slot-identity: "))
        .expect("the slot identity's unknown");
    let store: usize = lines
        .iter()
        .position(|line| return line.starts_with("zfs: store-entries: "))
        .expect("the store listing's unknown");
    assert!(parent < slot && slot < store, "{section}");
}

/// What:
///  A command a check holds prints inside that check's own line,
///  character for character,
///  so the section has no second spelling of a root-once command.
/// Why:
///  Plan step 18's acceptance test reads the tested root-once commands from
///  `doctor`,
///  and a command the section re-typed could drift from the one the check
///  proved;
///  a person would then run a command no check of this build accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRouteSection(facts)).toContain(`zfs set snapdir=disabled ${CHECKOUT_DATASET}`);
/// ```
#[test]
fn a_command_a_check_holds_prints_as_that_check_worded_it() {
    let mut facts: MachineRouteFacts = the_gathers_own_shape();
    // What:     the three datasets with the checkout's snapshot directory at the default rather than the design's `disabled`.
    // Why:      That dataset's check answers a finding carrying the command that sets it, which is the command a person runs.
    facts.route.datasets = vec![
        // What:     `dataset` pairs a role with the facts the fixture's builder returns for it.
        // Why:      The check reads the role and the properties, and the builder writes both as the kernel does.
        dataset(
            DatasetRole::Checkout {
                mount_point: PathBuf::from(CHECKOUT),
            },
            DatasetBuilder::checkout()
                .snapdir(Some(SNAPDIR_HIDDEN))
                .build(),
        ),
        dataset(DatasetRole::Container, DatasetBuilder::container().build()),
        dataset(DatasetRole::Clone, DatasetBuilder::clone().build()),
    ];
    let checks: Vec<CheckReport> = route_checks(&facts.route);
    // What:     `find` takes the one check whose answer holds the command.
    // Why:      The section's row is compared with the check's own row, never with a spelling this control writes.
    let snapdir: &CheckReport = checks
        .iter()
        .find(|report| return report.check == Check::CheckoutSnapdir)
        .expect("the checkout's snapshot directory");
    assert!(
        snapdir.line().contains("zfs set") && snapdir.line().contains(SNAPDIR_PROPERTY),
        "{}",
        snapdir.line()
    );
    let section: String = the_route_section(&facts);
    assert!(
        section.contains(snapdir.line().as_str()),
        "the section lost the check's own command: {section}"
    );
}

/// What:
///  The one line for a group nothing gathered prints exactly while the
///  gathered value holds no clone,
///  and a gathered clone's own lines take its place.
/// Why:
///  This build's gather answers no clone,
///  and the round that gathers a clone's removal facts must not read a
///  sentence claiming nothing was gathered beside that clone's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRouteSection(factsWithNoClone)).toContain('gathers no managed clone');
/// expect(theRouteSection(factsWithOneClone)).not.toContain('gathers no managed clone');
/// ```
#[test]
fn the_clone_group_s_absence_is_one_line_that_a_gathered_clone_removes() {
    let empty: MachineRouteFacts = the_gathers_own_shape();
    assert!(
        the_route_section(&empty).contains("gathers no managed clone's facts"),
        "{}",
        the_route_section(&empty)
    );
    let mut gathered: MachineRouteFacts = the_gathers_own_shape();
    // What:     the fixture's one healthy clone, which is what the sibling round's gather answers.
    // Why:      The sentence about an empty group stands only while the group is empty.
    gathered.route.clones = vec![healthy_clone()];
    let section: String = the_route_section(&gathered);
    assert!(
        !section.contains("gathers no managed clone's facts"),
        "{section}"
    );
    assert!(section.contains("zfs: clone-state: "), "{section}");
}

/// What:
///  The marker names the route after the doctor's own command,
///  so a person who reads two sections of one report tells them apart.
/// Why:
///  The filesystem section's marker shares the command's prefix,
///  and the words after it are what a reader finds the route's lines by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(ROUTE_SECTION_MARKER.endsWith('zfs route:')).toBe(true);
/// ```
#[test]
fn the_marker_names_the_route_after_the_command() {
    assert!(ROUTE_SECTION_MARKER.starts_with("git monochromatic-git-policy-cli doctor: "));
    assert!(ROUTE_SECTION_MARKER.ends_with("zfs route:"));
}
/// What:
///  The line about the staging forms names every leftover the removal took,
///  says so when the store held none,
///  and carries the store's own words when the removal was refused.
/// Why:
///  This is the report's one change to the machine,
///  so a person must read which names went and,
///  where none could go,
///  the file and cause the store named.
///  The removal has controls of its own;
///  what this control judges is the line `doctor` prints about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theStagingFormsLine({ removed: ['.a1b2'] })).toContain('.a1b2');
/// expect(theStagingFormsLine({ removed: [] })).toContain('nothing was removed');
/// ```
#[test]
fn the_removal_line_names_what_went_and_says_so_when_nothing_did() {
    // What:     `StagingRemoval` is the removal's answer: the names it took, in the folder's own order.
    // Why:      The line's words are what a person reads, so the control builds the answer's two shapes.
    let took: Result<StagingRemoval, StagingRemovalRefusal> = Ok(StagingRemoval {
        removed: vec![
            String::from("..parent.0123456789abcdef.partial"),
            String::from(".0123456789abcdef0123456789abcdef"),
        ],
    });
    let line: String = the_staging_forms_line(&took);
    assert!(line.starts_with(ROUTE_SECTION_MARKER), "{line}");
    assert!(line.contains(".0123456789abcdef0123456789abcdef"), "{line}");
    assert!(line.contains("..parent.0123456789abcdef.partial"), "{line}");
    // What:     the same answer with no name in it, which is a store holding neither form.
    // Why:      "nothing was removed" is a different fact from a removal that failed, and a person acts differently on each.
    let empty: Result<StagingRemoval, StagingRemovalRefusal> = Ok(StagingRemoval {
        removed: Vec::new(),
    });
    let quiet: String = the_staging_forms_line(&empty);
    assert!(quiet.contains("nothing was removed"), "{quiet}");
    // What:     the store's own words about a folder it could not clear.
    // Why:      The line must carry them rather than a vocabulary of this file's.
    let reason: &str = "the store folder could not be written (os error 13)";
    let refused: Result<StagingRemoval, StagingRemovalRefusal> = Err(StagingRemovalRefusal {
        why: String::from(reason),
    });
    let said: String = the_staging_forms_line(&refused);
    assert!(said.contains(reason), "{said}");
    assert!(said.contains("not removed"), "{said}");
}

/// What:
///  The Sanoid summary and the comparison's own evidence and repair in the rendered section.
/// Why:
///  A field name alone gave no dataset or correction on a real pool.
///  A partial comparison can still have established a drift before it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(section).toContain([summary, detail, correction].join('\n'));
/// ```
#[test]
fn the_sanoid_summary_keeps_each_drift_and_its_correction() {
    let mut facts: MachineRouteFacts = the_gathers_own_shape();
    let dataset: &str = "pool/excluded";
    let detail: String = format!("finding: exclusion-marker: {dataset} has no marker");
    let correction: String = format!("correction: zfs set com.sun:auto-snapshot=false {dataset}");
    let config: &str = "correction: [pool/home]\n  recursive = yes";
    let lines: Vec<String> = vec![detail, correction, String::from(config)];
    let evidence: String = lines.join("\n");
    let reason: &str = "the store has no known mount";
    for outcome in [finding("exclusion-marker", dataset), unknown(reason)] {
        let report: CheckReport = CheckReport::new(Check::Sanoid, outcome.clone());
        facts.route.sanoid.outcome = outcome;
        facts.route.sanoid.lines.clone_from(&lines);
        if report.unknown() {
            facts.route.sanoid.lines.push(format!("unknown: {reason}"));
        }
        let section: String = the_route_section(&facts);
        let expected: String = format!("{}\n{evidence}\n", report.line());
        assert!(section.contains(&expected), "{section}");
        assert_eq!(section.matches(&evidence).count(), 1, "{section}");
        assert_eq!(
            section.matches(reason).count(),
            usize::from(report.unknown()),
            "{section}"
        );
    }
}

/// A read the gather refused must replace the whole check,
/// including any stale advice.
#[test]
fn a_refused_sanoid_read_leaves_no_earlier_correction() {
    let mut facts: MachineRouteFacts = the_gathers_own_shape();
    let stale: &str = "correction: use the earlier section";
    facts.route.sanoid.outcome = finding("section-order", "the old order");
    facts.route.sanoid.lines.push(String::from(stale));
    let unread: CheckReport = CheckReport::new(Check::Sanoid, unknown("no readable file"));
    facts.unread.push(unread.clone());
    let section: String = the_route_section(&facts);
    assert!(section.contains(&unread.line()), "{section}");
    assert!(!section.contains(stale), "{section}");
}
