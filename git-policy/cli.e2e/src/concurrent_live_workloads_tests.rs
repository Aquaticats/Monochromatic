//! Check dispatch for every catalog entry,
//! including entries skipped by the installed Git version.

use super::Workload;
use crate::concurrent_catalog_scenario_catalog::scenario_catalog;
use crate::seeded_random::SeededRandom;

/// A missing workload must be visible even when a version filter skips its scenario.
#[test]
fn each_catalog_entry_reaches_its_own_setup() {
    let catalog = scenario_catalog();
    assert!(!catalog.is_empty());
    for definition in catalog {
        let name = definition.name.as_str();
        let workload = Workload::for_name(name).expect("every scenario has a workload");
        let mut random = SeededRandom::new(u32::MIN).fork("repository");
        let options = workload.options(name, &mut random);
        assert!(options.is_ok(), "{name} reached {workload:?}: {options:?}");
    }
}

/// An unsupported phase cannot select the nearest valid fault.
#[test]
fn reject_an_unknown_interruption_before_creating_the_repository() {
    let name = "sigkill-service-after-unknown";
    let reason = Workload::for_name(name).expect_err("no workload for an unlisted phase");
    assert!(reason.contains(name));
}
