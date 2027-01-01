//! Captured gate image bounds and container argument case comparisons.

use super::support::field;
use super::support::load_fixture;
use super::support::string_list;
use git_policy_cli_container_tests::container_image_gate_limits::{
    GATE_BUILD_MEMORY,
    GateContainerBounds,
    PROCESSES_PER_TEST_THREAD,
};
use git_policy_cli_container_tests::remote_prepare_gate_images_bounds::{
    GateSyscallProfile,
    container_bounds_for_cpus,
    gate_bounds_for_cpus,
    gate_bounds_for_this_run,
};
use git_policy_cli_container_tests::remote_verdict_program_bounds::rented_machine_processor_count;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// Assert one captured limits object against actual container limits.
fn assert_limits(
    actual: &ContainerLimits,
    expected: &Value,
    name: &str,
) {
    assert_eq!(actual.memory, field(expected, "memory"), "{name} memory");
    assert_eq!(
        actual.cpus,
        expected["cpus"].as_f64().expect("cpus"),
        "{name} cpus"
    );
    assert_eq!(
        actual.pids_limit,
        expected["pidsLimit"].as_u64().expect("pidsLimit"),
        "{name} pids"
    );
}

#[test]
fn gate_image_bounds_cases_match_the_committed_fixture() {
    let fixture: Value = load_fixture("gate-images.json");
    let expected_bounds: &Value = &fixture["gateBounds"];
    let actual = gate_bounds_for_cpus(4);
    assert_limits(&actual.limits, &expected_bounds["limits"], "limits");
    assert_limits(
        &actual.clippy_limits,
        &expected_bounds["clippyLimits"],
        "clippyLimits",
    );
    assert_limits(
        &actual.build_limits,
        &expected_bounds["buildLimits"],
        "buildLimits",
    );
    assert_eq!(actual.raised, None);
    let profile_value: &Value = &fixture["syscallProfile"];
    let profile: GateSyscallProfile = GateSyscallProfile {
        arguments: string_list(&profile_value["arguments"]),
        lines: string_list(&profile_value["lines"]),
    };
    for case in fixture["containerBoundsCases"]
        .as_array()
        .expect("bounds cases")
    {
        let name: &str = field(case, "name");
        let input: &Value = &case["input"];
        let include_disk_weight: bool = input["includeDiskWeight"]
            .as_bool()
            .expect("includeDiskWeight");
        let switch: &str = field(input, "diskWeightSwitch");
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        if switch == "off" {
            environment.insert(
                String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
                String::from("off"),
            );
        }
        let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
            environment: Some(&environment),
            control_group_root: Some(Path::new(
                "/nonexistent-fixture-cgroup-root-for-machine-preparation",
            )),
            user_id: Some(1000),
            rootful: None,
            stderr: None,
        };
        let actual_bounds: GateContainerBounds =
            container_bounds_for_cpus(4, include_disk_weight, &profile, &mut options);
        assert_eq!(
            actual_bounds.suite,
            string_list(&case["expected"]["suite"]),
            "{name} suite"
        );
        assert_eq!(
            actual_bounds.clippy,
            string_list(&case["expected"]["clippy"]),
            "{name} clippy"
        );
    }
}

#[test]
fn the_rented_gate_image_bounds_read_this_machines_processor_count() {
    let count: u32 = rented_machine_processor_count();
    let system_threads: usize =
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    assert_eq!(
        count,
        u32::try_from(system_threads).expect("processor count fits in u32")
    );
    assert_eq!(gate_bounds_for_this_run().limits.cpus, f64::from(count));
    assert_eq!(
        gate_bounds_for_this_run().limits.pids_limit,
        u64::from(count) * PROCESSES_PER_TEST_THREAD
    );
}

#[test]
fn eight_processors_grow_the_rented_gate_image_bounds() {
    let limits = gate_bounds_for_cpus(8);
    assert_eq!(limits.limits.memory, "8g");
    assert_eq!(limits.limits.cpus, 8.0);
    assert_eq!(limits.limits.pids_limit, 2048);
    assert_eq!(limits.clippy_limits.memory, "8g");
    assert_eq!(limits.clippy_limits.cpus, 8.0);
    assert_eq!(limits.clippy_limits.pids_limit, 2048);
    assert_eq!(limits.build_limits.memory, GATE_BUILD_MEMORY);
    assert_eq!(limits.build_limits.cpus, 8.0);
    assert_eq!(limits.build_limits.pids_limit, 2048);
    let profile: GateSyscallProfile = GateSyscallProfile {
        arguments: vec![
            String::from("--security-opt"),
            String::from("seccomp=/t/p.json"),
            String::from("--env"),
            String::from("STATMNT=1"),
        ],
        lines: Vec::new(),
    };
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: Some(Path::new(
            "/nonexistent-fixture-cgroup-root-for-machine-preparation",
        )),
        user_id: Some(1000),
        rootful: None,
        stderr: None,
    };
    let bounds: GateContainerBounds = container_bounds_for_cpus(8, true, &profile, &mut options);
    let shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
        String::from("--security-opt"),
        String::from("seccomp=/t/p.json"),
        String::from("--env"),
        String::from("STATMNT=1"),
    ];
    let mut suite_expected: Vec<String> = shared.clone();
    suite_expected.extend([
        String::from("--memory=8g"),
        String::from("--cpus=8"),
        String::from("--pids-limit=2048"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ]);
    let mut clippy_expected: Vec<String> = shared.clone();
    clippy_expected.extend([
        String::from("--memory=8g"),
        String::from("--cpus=8"),
        String::from("--pids-limit=2048"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ]);
    assert_eq!(bounds.suite, suite_expected);
    assert_eq!(bounds.clippy, clippy_expected);
}
