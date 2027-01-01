//! What:
//!  The controls of the device's facts and the pool's:
//!  the pool a dataset's name begins with,
//!  and the three answers a pool read turns into the report's reading.
//! Why:
//!  A pool a configuration still names and the kernel no longer has is a finding naming the pool,
//!  one this account could not read is unknown,
//!  and both are read from the pool's own statistics,
//!  so the two arms must be shown apart without this machine's pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(thePoolsName('zpcachyos/ROOT/cos/home/x')).toBe('zpcachyos');
//! expect(thePoolFacts({ layout, pool })).toMatchObject({ pool: 'zpcachyos', reading: { kind: 'missing' } });
//! ```

/// The pool a control scripts.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::a_scripted_pool_for_each_control::AScriptedPool;
/// The places a fixture names.
use super::super::the_route_places::TheRoutePlaces;
/// The two reads a control judges.
use super::{
    the_device_facts,
    the_pool_facts,
    the_pools_name,
};
/// The names the design's layout fixes.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CHECKOUT_DATASET;
/// The device's state and the pool's facts.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::{
    DeviceFacts,
    DeviceState,
    PoolFacts,
};
/// What a pool read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// One fixture folder of this call's own.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The three names a layout holds.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;
/// Read the root dataset directly to check which identity the report used.
use super::super::the_machines_pool_answers::TheMachinesPool;
/// The owned and borrowed paths these controls use.
use std::path::{
    Path,
    PathBuf,
};

/// One layout naming the design's checkout dataset.
fn the_layout(checkout: &Path) -> SweepConfiguration {
    return SweepConfiguration {
        parent_dataset: String::from(
            "zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets",
        ),
        checkout: checkout.to_path_buf(),
        checkout_dataset: String::from(CHECKOUT_DATASET),
    };
}

/// What:
///  A dataset's name begins with its pool's,
///  and a name with no separator is the pool itself.
/// Why:
///  The pool's own statistics are read by the name its datasets begin with,
///  so a wrong first component would ask the kernel about another pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(thePoolsName('zpcachyos/ROOT/cos/home/x')).toBe('zpcachyos');
/// expect(thePoolsName('zpcachyos')).toBe('zpcachyos');
/// ```
#[test]
fn a_datasets_name_answers_its_pool() {
    assert_eq!(
        the_pools_name("zpcachyos/ROOT/cos/home/monochromatic-git-checkout"),
        "zpcachyos"
    );
    assert_eq!(the_pools_name("zpcachyos"), "zpcachyos");
    assert_eq!(the_pools_name(""), "");
}

/// What:
///  The device's facts name the place's path and the state the pool answered,
///  and a device that is not there answers absent.
/// Why:
///  A finding names the device a person checks,
///  and the release path is the binding's own constant,
///  so a report and an install cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theDeviceFacts({ places, pool })).toEqual({ path: places.device, state: { kind: 'opens' } });
/// ```
#[test]
fn the_devices_facts_name_the_place_and_the_state() {
    let root: PathBuf = fixture("device-facts");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let facts: DeviceFacts = the_device_facts(&places, &pool);
    assert_eq!(facts.path, places.device);
    assert_eq!(facts.state, DeviceState::Opens);
    let mut absent: AScriptedPool = AScriptedPool::a_healthy_machine();
    absent.device = DeviceState::Absent;
    assert_eq!(
        the_device_facts(&places, &absent).state,
        DeviceState::Absent
    );
}

/// What:
///  The pool's facts carry the name its dataset begins with and the reading the pool answered:
///  its GUID when it answered,
///  and the missing or unreadable reason when it did not.
/// Why:
///  The pool check decides a finding from a missing pool and an unknown from an unreadable one,
///  so the reading must arrive whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(thePoolFacts({ layout, pool }).reading).toEqual(pool.poolGuid);
/// ```
#[test]
fn the_pools_facts_carry_its_name_and_its_reading() {
    let root: PathBuf = fixture("pool-facts");
    let layout: SweepConfiguration = the_layout(root.join("checkout").as_path());
    let answered: AScriptedPool = AScriptedPool::a_healthy_machine();
    let facts: PoolFacts = the_pool_facts(&layout, &answered);
    assert_eq!(facts.pool, "zpcachyos");
    let Reading::Read(guid) = facts.reading else {
        panic!("the pool answered: {:?}", facts.reading);
    };
    assert_eq!(facts.reading, answered.pool_guid);
    let Reading::Read(dataset) = answered.one_datasets_facts(facts.pool.as_str()) else {
        panic!("the root dataset of the healthy fixture is unreadable");
    };
    assert_ne!(guid, dataset.guid);
    // The root dataset bears the same name. Its reply must not decide the pool check.
    let hidden_root: AScriptedPool = answered.answering(
        facts.pool.as_str(),
        Reading::Unreadable {
            why: String::from("the root dataset cannot be read"),
        },
    );
    assert_eq!(the_pool_facts(&layout, &hidden_root).reading, facts.reading);
    let missing: AScriptedPool = AScriptedPool {
        pool_guid: Reading::Missing {
            why: String::from("no such pool"),
        },
        ..AScriptedPool::a_healthy_machine()
    };
    let unanswered: PoolFacts = the_pool_facts(&layout, &missing);
    assert_eq!(
        unanswered.reading,
        Reading::Missing {
            why: String::from("no such pool"),
        }
    );
    let unreadable: AScriptedPool = AScriptedPool {
        pool_guid: Reading::Unreadable {
            why: String::from("EACCES"),
        },
        ..AScriptedPool::a_healthy_machine()
    };
    assert_eq!(
        the_pool_facts(&layout, &unreadable).reading,
        Reading::Unreadable {
            why: String::from("EACCES"),
        }
    );
}

/// What:
///  A checkout on a different pool cannot inherit the scripted pool's identity.
/// Why:
///  The pool's identity is the one term the pool check reports,
///  and a name no read answered must not pass for a pool that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(thePoolFacts({ layout, pool: scripted }).reading.kind).toBe('missing');
/// ```
#[test]
fn a_pool_no_read_answered_is_missing() {
    let root: PathBuf = fixture("pool-unanswered");
    let layout: SweepConfiguration = SweepConfiguration {
        checkout_dataset: format!("another-{CHECKOUT_DATASET}"),
        ..the_layout(root.join("checkout").as_path())
    };
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let facts: PoolFacts = the_pool_facts(&layout, &pool);
    assert!(
        matches!(facts.reading, Reading::Missing { .. }),
        "{:?}",
        facts.reading
    );
}
