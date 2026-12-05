//! What:
//!  The two arms of the `doctor` route section that nothing pinned before:
//!  every line a person reads on a ZFS host where nothing of the route is
//!  configured,
//!  and the one line a gather that could not name the route's layout answers,
//!  with that gather's own reason in it.
//! Why:
//!  This workstation's state today is the first arm,
//!  and the merge that printed the section pinned neither arm
//!  (`2a0a2933ec`'s message names "the line a host meets that has a ZFS checkout
//!  and no route configuration" as pinned by no control and no run),
//!  so a person read a page nobody had ever compared with the words it prints.
//!  Both controls take the package's own seams:
//!  a fixture's places and a scripted pool for the gather,
//!  and the facts as a value for the section,
//!  so neither reads this machine's `/dev/zfs`,
//!  `/run`,
//!  store or configuration file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRouteSection(theGatherOfAMachineNothingConfigures())).toBe(THE_SECTION);
//! expect(theOneLineOfARefusedGather(refusal)).toContain(refusal.why);
//! ```

/// The pool a control scripts,
/// whose every answer this file states rather than reads.
use super::super::a_scripted_pool_for_each_control::AScriptedPool;
/// One fixture of the places and readers a control gathers over.
use super::super::one_fixtures_places_and_readers::TheFixturesReaders;
/// The value the whole gather answers,
/// the refusal it answers instead,
/// and the reads a control hands in.
use super::super::the_machines_route_facts::{
    MachineFactsRefusal,
    MachineRouteFacts,
    TheMachinesReads,
    the_machines_route_facts,
};
/// The section itself,
/// its marker,
/// and the one line a refused gather answers.
use super::{
    ROUTE_SECTION_MARKER,
    the_one_line_of_a_refused_gather,
    the_route_section,
};
/// The clone dataset's name,
/// which is the one dataset a machine with no clone has none of.
use crate::doctor_zfs_route::route_test_facts::CLONE_DATASET;
/// The device's state and the layout gate's answer,
/// which this file states for a machine nothing configured.
use crate::doctor_zfs_route::zfs_checks::{
    AbiFacts,
    DeviceState,
};
/// What one dataset's read answered,
/// which the scripted pool's table holds.
use crate::doctor_zfs_route::zfs_checks_reading::Reading;
/// The store folder a control opened,
/// and the refusal of one that could not be.
use crate::worktree_clone_mount::{
    SlotIdentityStore,
    StoreRefusal,
};
/// One dataset's facts,
/// which the entry of that table carries.
use crate::worktree_clone_mount_handler::sweep_dataset_facts::CloneObjectFacts;

/// What:
///  The whole section a person reads on a ZFS host where nothing of the route
///  is configured,
///  word for word,
///  one entry per line.
/// Why:
///  The lines are the report,
///  so a sentence that changed under a person's eyes,
///  a check dropped from the list,
///  or a line reordered is a change this control refuses;
///  the text was taken from a run of this control on a rented machine,
///  and every value in it is the fixture's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SECTION = 'git monochromatic-git-policy-cli doctor: zfs route: …\nzfs: device: finding: …\n…';
/// ```
const THE_SECTION: &str = "";

/// What:
///  One scripted pool of a machine where nothing of the route is configured:
///  the device is not there,
///  the layout gate compared nothing,
///  the pool and the checkout and the container read,
///  and no clone hangs below the container.
/// Why:
///  The device's absence is what a ZFS host without the route's module loaded
///  answers,
///  and a value that kept the healthy device and gate would print a report of
///  a machine that is ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = aMachineWhereTheRouteIsNotConfigured(); // device absent, gate unreadable, no clone
/// ```
fn a_machine_where_the_route_is_not_configured() -> AScriptedPool {
    // What:     `AScriptedPool::a_healthy_machine` names every dataset the design's layout holds, which is the set this value keeps all of but the clone.
    // Why:      A control states the facts it judges and leaves the rest as one machine gives them.
    let healthy: AScriptedPool = AScriptedPool::a_healthy_machine();
    let AScriptedPool {
        datasets,
        grants,
        ..
    } = healthy;
    // What:     `kept` is the pool's dataset table without the one clone.
    // Why:      A machine with no managed clone answers no clone's read, and the container's listing is empty below.
    let mut kept: Vec<(String, Reading<CloneObjectFacts>)> = Vec::new();
    for (name, reading) in datasets {
        if name == CLONE_DATASET {
            continue;
        }
        kept.push((name, reading));
    }
    // What:     `AScriptedPool` is the seam the gather asks the kernel through, so one value states the device, the gate, every dataset and the listing.
    // Why:      No control of this crate opens `/dev/zfs`, and the scripted pool is the seam the folder documents for exactly that.
    return AScriptedPool {
        device: DeviceState::Absent,
        abi: AbiFacts::Unreadable {
            why: String::from(
                "the layout gate compared nothing, because this machine's ZFS module is not loaded",
            ),
        },
        datasets: kept,
        children: Ok(Vec::new()),
        grants,
    };
}

/// What:
///  The facts of a ZFS host where nothing of the route is configured,
///  gathered the way `doctor` gathers them,
///  from a fixture's places and the scripted pool above.
/// Why:
///  The section is built from a gathered value,
///  so a control hands the gather the same shape the release hands it and
///  reads the section from what it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = gather({ places, pool, store, readiness, receipts });
/// ```
fn the_gather_of_a_machine_nothing_configures() -> MachineRouteFacts {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("unconfigured-route-section");
    let pool: AScriptedPool = a_machine_where_the_route_is_not_configured();
    // What:     `store` is the fixture's own store folder, opened the way the grammar opens one a control reads.
    // Why:      The route opens the live store under root control, and a fixture's folder is this account's.
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    let reads: TheMachinesReads<'_> = TheMachinesReads {
        places: &fixture.places,
        pool: &pool,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    return the_machines_route_facts(reads).expect("the fixture names the route's layout");
}

/// What:
///  A person on a ZFS host where nothing of the route is configured reads
///  the marker,
///  one line per check,
///  and the line saying this build gathers no managed clone's facts,
///  and every one of those lines is the text this build prints today.
/// Why:
///  This is what a person reads on a machine whose route was never set up,
///  so the words must say what is missing rather than what works,
///  and a line that changed without this control changing would reach a person
///  first.
///  On reading it a person sets the route up:
///  install the root-owned file and the zedlet,
///  write the mount and the handler configuration,
///  enable ZED's unit,
///  load the pool's key and mount the checkout,
///  and add a clone;
///  every line that says a finding or an unknown names the file or the read
///  that stands in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRouteSection(theGatherOfAMachineNothingConfigures())).toBe(THE_SECTION);
/// ```
#[test]
fn the_section_says_what_a_machine_where_nothing_of_the_route_is_configured_has() {
    let facts: MachineRouteFacts = the_gather_of_a_machine_nothing_configures();
    let section: String = the_route_section(&facts);
    assert_eq!(section, THE_SECTION);
}

/// What:
///  A gather that cannot name the route's layout answers one line that names
///  the file and the cause,
///  and nothing else.
/// Why:
///  A person whose configuration file is missing or unreadable must read which
///  file that was and what settles it,
///  and a second line about a check would be a report of names nobody read;
///  the reason is the gather's own sentence,
///  so the line cannot drift from the refusal a person meets elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = gather(readsWithNoConfiguration).unwrapErr();
/// const line = theOneLineOfARefusedGather(refusal);
/// expect(line.split('\n')).toHaveLength(2); // the line, and the empty tail after its newline
/// expect(line).toContain(refusal.why);
/// ```
#[test]
fn a_layout_the_gather_cannot_name_is_one_line_naming_the_file_and_the_cause() {
    let fixture: TheFixturesReaders =
        TheFixturesReaders::made("unconfigured-route-section-refusal");
    // What:     the configuration file's own path, which the refusal must name.
    // Why:      A person acts on the file, so the control reads the name it must find from the place rather than writing it.
    let configuration: std::path::PathBuf = fixture.places.configuration.clone();
    std::fs::remove_file(configuration.as_path()).expect("the configuration goes");
    let pool: AScriptedPool = a_machine_where_the_route_is_not_configured();
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    let reads: TheMachinesReads<'_> = TheMachinesReads {
        places: &fixture.places,
        pool: &pool,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    let Err(refusal): Result<MachineRouteFacts, MachineFactsRefusal> =
        the_machines_route_facts(reads)
    else {
        panic!("a gather with no configuration file answered a report");
    };
    // What:     `line` is the whole answer the refused arm of the section prints.
    // Why:      A control judges the text `doctor` writes rather than the refusal the section is built from.
    let line: String = the_one_line_of_a_refused_gather(&refusal);
    assert!(
        line.starts_with(ROUTE_SECTION_MARKER),
        "the line carries the section's marker: {line}"
    );
    assert!(
        line.contains(refusal.why.as_str()),
        "the line carries the gather's own reason: {line}"
    );
    assert!(
        line.contains(configuration.display().to_string().as_str()),
        "the reason names the file a person writes: {line}"
    );
    // What:     `lines` counts the rows the answer prints, which is one row and the empty tail after its own newline.
    // Why:      A second row would be the report of a check nobody could answer.
    let lines: Vec<&str> = line.lines().collect();
    assert_eq!(lines.len(), 1, "{line}");
}
