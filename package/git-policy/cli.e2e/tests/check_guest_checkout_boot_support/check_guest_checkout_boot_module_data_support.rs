//! What:
//!  Compares the Rust constants,
//!  migration steps and planted-fault steps with the captured module data.
//! Why:
//!  Direct imports in the TypeScript capture are the durable oracle for the
//!  exported data and generated command arrays.

use crate::check_guest_checkout_boot_fixture_support::{
    fixture,
    object_of,
};
use git_policy_cli_e2e::check_guest_checkout_boot_constants as constants;
use git_policy_cli_e2e::check_guest_checkout_boot_layout_scripts::require_fresh_pool;
use git_policy_cli_e2e::check_guest_checkout_boot_migration_doctor::{
    THE_WRAPPER_FOLDER,
    THE_WRAPPER_PATH,
    doctor_report_step,
};
use git_policy_cli_e2e::check_guest_checkout_boot_migration_layout::{
    require_loaded_checkout,
    shell_header,
};
use git_policy_cli_e2e::check_guest_checkout_boot_migration_table::{
    MIGRATION_STEP_TIMEOUT_MILLISECONDS,
    migration_steps,
};
use git_policy_cli_e2e::check_guest_checkout_boot_migration_unmounted::unmounted_entry_step;
use serde_json::Map;
use serde_json::Value;

fn strings_to_value(words: &[&str]) -> Value {
    return Value::Array(
        words
            .iter()
            .map(|word| return Value::String((*word).to_owned()))
            .collect(),
    );
}

fn strings_list(words: Vec<String>) -> Value {
    return Value::Array(words.into_iter().map(Value::String).collect());
}

fn step_to_value(
    step: &git_policy_cli_e2e::check_guest_checkout_boot_migration_step::MigrationStep
) -> Value {
    let mut map: Map<String, Value> = Map::new();
    map.insert(String::from("name"), Value::String(step.name.clone()));
    map.insert(String::from("section"), Value::String(step.section.clone()));
    map.insert(
        String::from("commands"),
        strings_list(step.commands.clone()),
    );
    if let Some(markers) = &step.markers {
        map.insert(String::from("markers"), strings_list(markers.clone()));
    }
    if let Some(log) = &step.log {
        map.insert(String::from("log"), Value::String(log.clone()));
    }
    if let Some(timeout) = step.timeout_milliseconds {
        map.insert(String::from("timeoutMilliseconds"), Value::from(timeout));
    }
    return Value::Object(map);
}

fn fixture_value() -> Value {
    return object_of(vec![
        (
            "armTimeoutMilliseconds",
            Value::from(constants::ARM_TIMEOUT_MILLISECONDS),
        ),
        ("bootTest", Value::from(constants::BOOT_TEST)),
        ("checkoutDataset", Value::from(constants::CHECKOUT_DATASET)),
        ("checkoutPath", Value::from(constants::CHECKOUT_PATH)),
        (
            "containerDataset",
            Value::from(constants::CONTAINER_DATASET),
        ),
        (
            "crateBuildTimeoutMilliseconds",
            Value::from(constants::CRATE_BUILD_TIMEOUT_MILLISECONDS),
        ),
        ("crateDirectory", Value::from(constants::CRATE_DIRECTORY)),
        ("cratePackage", Value::from(constants::CRATE_PACKAGE)),
        (
            "directChildDataset",
            Value::from(constants::DIRECT_CHILD_DATASET),
        ),
        (
            "directChildMountpoint",
            Value::from(constants::DIRECT_CHILD_MOUNTPOINT),
        ),
        ("directChildSlug", Value::from(constants::DIRECT_CHILD_SLUG)),
        (
            "expectedFailedBootMarkers",
            strings_to_value(constants::EXPECTED_FAILED_BOOT_MARKERS),
        ),
        (
            "expectedHealthyBootMarkers",
            strings_to_value(constants::EXPECTED_HEALTHY_BOOT_MARKERS),
        ),
        (
            "expectedSnapdirMarkers",
            strings_to_value(constants::EXPECTED_SNAPDIR_MARKERS),
        ),
        (
            "expectedUnderlayMarkers",
            strings_to_value(constants::EXPECTED_UNDERLAY_MARKERS),
        ),
        (
            "expectedUnitMarkers",
            strings_to_value(constants::EXPECTED_UNIT_MARKERS),
        ),
        (
            "finishMarginMilliseconds",
            Value::from(constants::FINISH_MARGIN_MILLISECONDS),
        ),
        ("fixtureRoot", Value::from(constants::FIXTURE_ROOT)),
        ("guestVariable", Value::from(constants::GUEST_VARIABLE)),
        (
            "installedProgram",
            Value::from(constants::INSTALLED_PROGRAM),
        ),
        ("keyUnit", Value::from(constants::KEY_UNIT)),
        (
            "migrationCheckout",
            Value::from(constants::MIGRATION_CHECKOUT),
        ),
        ("migrationImage", Value::from(constants::MIGRATION_IMAGE)),
        ("migrationPool", Value::from(constants::MIGRATION_POOL)),
        (
            "migrationSnapshotPrefix",
            Value::from(constants::MIGRATION_SNAPSHOT_PREFIX),
        ),
        (
            "migrationStaging",
            Value::from(constants::MIGRATION_STAGING),
        ),
        ("nestedDataset", Value::from(constants::NESTED_DATASET)),
        (
            "nestedMountpoint",
            Value::from(constants::NESTED_MOUNTPOINT),
        ),
        ("nestedSlug", Value::from(constants::NESTED_SLUG)),
        ("openZfsLibrary", Value::from(constants::OPEN_ZFS_LIBRARY)),
        ("openZfsPath", Value::from(constants::OPEN_ZFS_PATH)),
        ("openZfsSbin", Value::from(constants::OPEN_ZFS_SBIN)),
        ("openZfsSource", Value::from(constants::OPEN_ZFS_SOURCE)),
        ("pool", Value::from(constants::POOL)),
        ("rebootTest", Value::from(constants::REBOOT_TEST)),
        (
            "rebootTimeoutMilliseconds",
            Value::from(constants::REBOOT_TIMEOUT_MILLISECONDS),
        ),
        ("releaseBinary", Value::from(constants::RELEASE_BINARY)),
        ("slot", Value::from(constants::SLOT)),
        ("underlay", Value::from(constants::UNDERLAY)),
        (
            "underlayEntryFolder",
            Value::from(constants::UNDERLAY_ENTRY_FOLDER),
        ),
        ("underlayTest", Value::from(constants::UNDERLAY_TEST)),
        (
            "zedHistoryEventName",
            Value::from(constants::ZED_HISTORY_EVENT_NAME),
        ),
    ]);
}

#[test]
fn captured_module_data_matches_rust_constants_steps_and_faults() {
    let document: Value = fixture("module-data.json");
    assert_eq!(fixture_value(), document["fixture"], "fixture constants");
    let names: Value = object_of(vec![
        (
            "migrationCheckout",
            Value::from(constants::MIGRATION_CHECKOUT),
        ),
        (
            "migrationCheckoutDataset",
            Value::from(constants::MIGRATION_CHECKOUT_DATASET),
        ),
        (
            "migrationHomeDataset",
            Value::from(constants::MIGRATION_HOME_DATASET),
        ),
        (
            "migrationHomePath",
            Value::from(constants::MIGRATION_HOME_PATH),
        ),
        ("migrationNested", Value::from(constants::MIGRATION_NESTED)),
        ("migrationPool", Value::from(constants::MIGRATION_POOL)),
        (
            "migrationStaging",
            Value::from(constants::MIGRATION_STAGING),
        ),
    ]);
    assert_eq!(names, document["migrationLayoutNames"], "migration names");
    let layout: Value = object_of(vec![
        (
            "installedOpenZfsPrefix",
            Value::from(constants::INSTALLED_OPEN_ZFS_PREFIX),
        ),
        ("poolCacheFile", Value::from(constants::POOL_CACHE_FILE)),
        ("storeFolder", Value::from(constants::STORE_FOLDER)),
        ("checkoutRecord", Value::from(constants::CHECKOUT_RECORD)),
        (
            "configurationPath",
            Value::from(constants::CONFIGURATION_PATH),
        ),
        (
            "freshPoolChecks",
            object_of(vec![
                (
                    "pool",
                    strings_list(require_fresh_pool(
                        constants::POOL,
                        &[constants::FIXTURE_ROOT],
                    )),
                ),
                (
                    "migration",
                    strings_list(require_fresh_pool(
                        constants::MIGRATION_POOL,
                        &[
                            constants::MIGRATION_IMAGE,
                            constants::MIGRATION_HOME_PATH,
                            constants::MIGRATION_STAGING,
                        ],
                    )),
                ),
            ]),
        ),
    ]);
    assert_eq!(layout, document["layout"], "layout constants");
    assert_eq!(
        strings_list(shell_header()),
        document["migrationShellHeader"],
        "migration shell header"
    );
    assert_eq!(
        Value::from(MIGRATION_STEP_TIMEOUT_MILLISECONDS),
        document["migrationStepTimeoutMilliseconds"],
        "migration step timeout"
    );
    let steps: Vec<Value> = migration_steps(None, "")
        .expect("default migration steps")
        .iter()
        .map(step_to_value)
        .collect();
    assert_eq!(
        Value::Array(steps),
        document["migrationSteps"],
        "migration steps"
    );
    assert_eq!(
        strings_list(require_loaded_checkout(constants::MIGRATION_CHECKOUT)),
        document["loadedCheckout"],
        "loaded checkout"
    );
    assert_eq!(
        Value::from(THE_WRAPPER_FOLDER),
        document["wrapperFolder"],
        "wrapper folder"
    );
    assert_eq!(
        Value::from(THE_WRAPPER_PATH),
        document["wrapperPath"],
        "wrapper path"
    );
    let doctor_default: Value = step_to_value(&doctor_report_step(None).expect("doctor default"));
    assert_eq!(doctor_default, document["doctorDefault"], "doctor default");
    let mut doctor_faults: Vec<(&str, Value)> = Vec::new();
    for name in [
        "the-configuration-names-the-boot-checkout",
        "the-record-is-taken-away",
        "one-check-line-is-dropped",
    ] {
        let step = doctor_report_step(Some(name)).expect("doctor fault");
        doctor_faults.push((name, step_to_value(&step)));
    }
    assert_eq!(
        object_of(doctor_faults),
        document["doctorFaults"],
        "doctor faults"
    );
    let unmounted_default: Value =
        step_to_value(&unmounted_entry_step("").expect("unmounted default"));
    assert_eq!(
        unmounted_default, document["unmountedDefault"],
        "unmounted default"
    );
    let unmounted_fault: Value =
        step_to_value(&unmounted_entry_step("the-flag-is-cleared").expect("unmounted fault"));
    assert_eq!(
        object_of(vec![("the-flag-is-cleared", unmounted_fault)]),
        document["unmountedFault"],
        "unmounted fault"
    );
}
