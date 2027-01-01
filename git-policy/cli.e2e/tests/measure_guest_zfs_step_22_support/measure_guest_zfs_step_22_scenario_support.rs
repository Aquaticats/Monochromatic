//! What:
//!  Scripted launch logs and inert responses of one captured step 22 case.
//! Why:
//!  The recording runner replays these settings without starting a program.

use git_policy_cli_e2e::measure_guest_zfs_step_22_constants::{
    ARM_LOG,
    ARM_STEP_LOG,
    BUILD_LOG,
    EXPECTED_MARKERS,
    HOLDER_SCAN_LOG,
    HOLDER_SCAN_STEP_LOG,
    POOL_LOG,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Parse the effective launch log table of one case.
pub fn launch_table(input: &Value) -> BTreeMap<String, LaunchSpec> {
    let mut table: BTreeMap<String, LaunchSpec> = BTreeMap::new();
    let arm_log_content: String = format!("{}\n", EXPECTED_MARKERS.join("\n"));
    table.insert(
        String::from(BUILD_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: BTreeMap::new(),
        },
    );
    table.insert(
        String::from(POOL_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: BTreeMap::new(),
        },
    );
    let mut arm_files: BTreeMap<String, String> = BTreeMap::new();
    arm_files.insert(String::from(ARM_LOG), arm_log_content);
    table.insert(
        String::from(ARM_STEP_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: arm_files,
        },
    );
    let mut scan_files: BTreeMap<String, String> = BTreeMap::new();
    scan_files.insert(
        String::from(HOLDER_SCAN_LOG),
        String::from("MEASUREMENT holder-scan-ms=12\n"),
    );
    table.insert(
        String::from(HOLDER_SCAN_STEP_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: scan_files,
        },
    );
    if let Some(launch) = input["launch"].as_object() {
        for (name, spec) in launch {
            let log: String = spec["log"].as_str().unwrap_or("DONE=0\n").to_owned();
            let mut files: BTreeMap<String, String> = BTreeMap::new();
            if let Some(file_map) = spec["files"].as_object() {
                for (file_name, content) in file_map {
                    files.insert(file_name.clone(), content.as_str().unwrap_or("").to_owned());
                }
            }
            table.insert(
                name.clone(),
                LaunchSpec {
                    log,
                    files,
                },
            );
        }
    }
    return table;
}

/// One scripted detached launch log and its extra files.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaunchSpec {
    pub log: String,
    pub files: BTreeMap<String, String>,
}

/// One case's scripted inert responses.
#[derive(Clone, Debug, Default)]
pub struct Scenario {
    pub recipe_failures: BTreeMap<String, i32>,
    pub push_statuses: Vec<i32>,
    pub push_stderr: Option<String>,
    pub launch_statuses: BTreeMap<String, i32>,
    pub launch: BTreeMap<String, LaunchSpec>,
    pub ensure_folder_status: i32,
    pub ensure_folder_stderr: Option<String>,
    pub tar_status: i32,
    pub push_count: usize,
}

/// Parse the captured recipe failures and scenario fields.
pub fn scenario_of(input: &Value) -> Scenario {
    let mut scenario: Scenario = Scenario::default();
    if let Some(map) = input["recipeFailures"].as_object() {
        for (key, status) in map {
            scenario
                .recipe_failures
                .insert(key.clone(), status.as_i64().expect("a status") as i32);
        }
    }
    if let Some(case_scenario) = input["scenario"].as_object() {
        if let Some(statuses) = case_scenario.get("pushStatuses").and_then(Value::as_array) {
            for status in statuses {
                scenario
                    .push_statuses
                    .push(status.as_i64().expect("a push status") as i32);
            }
        }
        scenario.push_stderr = case_scenario
            .get("pushStderr")
            .and_then(Value::as_str)
            .map(String::from);
        scenario.ensure_folder_status = case_scenario
            .get("ensureFolderStatus")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32;
        scenario.ensure_folder_stderr = case_scenario
            .get("ensureFolderStderr")
            .and_then(Value::as_str)
            .map(String::from);
        if let Some(launch_statuses) = case_scenario.get("launchStatus").and_then(Value::as_object)
        {
            for (name, status) in launch_statuses {
                scenario.launch_statuses.insert(
                    name.clone(),
                    status.as_i64().expect("a launch status") as i32,
                );
            }
        }
    }
    scenario.launch = launch_table(input);
    return scenario;
}
