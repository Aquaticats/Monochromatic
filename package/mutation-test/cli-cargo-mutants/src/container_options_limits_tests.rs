//! What:
//!  Unit controls for container limits,
//!  arithmetic and argument builders.
//! Why:
//!  The TypeScript test suite checks defaults,
//!  overrides,
//!  rounding and malformed values beyond the fixture operations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(memoryBytes('1k')).toBe(1024);
//! ```

/// Import the parent module's public and private limit helpers.
use super::{
    ContainerLimitFlag,
    ContainerLimits,
    build_limit_arguments,
    container_limit_arguments,
    cpu_quota_microseconds,
    default_container_limits,
    is_cpu_count,
    is_memory_size,
    is_positive_whole_number,
    memory_arguments,
    memory_bytes,
    parallel_jobs,
    run_limit_arguments,
};
/// Import the constants naming the off switch.
use crate::container_options_constants::{
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    LOWEST_DISK_WEIGHT,
};
/// Import the disk-weight options record the builders take.
use crate::container_options_disk_weight_types::DiskWeightOptions;
/// Import the typed tooling failure message check.
use crate::container_options_errors::CargoMutantsToolingError;
/// Import maps for an explicit switch-off environment.
use std::collections::BTreeMap;
/// Import filesystem writes for a disposable cgroup tree.
use std::fs;
/// Import path types for the disposable root.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::TempDir;

/// What:
///  Creates a disposable directory under the package build directory.
/// Why:
///  The available cgroup tree must live in a writable build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(scratchRoot(), 'limits-'));
/// ```
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return tempfile::Builder::new()
        .prefix("container-options-limits-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// What:
///  Writes one relative fixture file below a root.
/// Why:
///  The available cgroup tree needs controller and weight files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(root, relative), content);
/// ```
fn write_tree_file(
    root: &Path,
    relative: &str,
    content: &str,
) {
    let destination: PathBuf = root.join(relative);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).expect("fixture parent directory");
    }
    fs::write(destination.as_path(), content.as_bytes()).expect("fixture file write");
}

/// What:
///  Builds deterministic disk-weight options with the switch off.
/// Why:
///  Unit controls avoid reading the host cgroup hierarchy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = { environment: { CONTAINER_LIMIT_DISK_WEIGHT: 'off' } };
/// ```
fn switch_off_options(environment: &BTreeMap<String, String>) -> DiskWeightOptions<'_> {
    return DiskWeightOptions {
        environment: Some(environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
}

/// Overridden limits differing from every default field.
fn overridden_limits() -> ContainerLimits {
    return ContainerLimits {
        memory: "512m".to_string(),
        cpus: 1.5,
        pids_limit: 64,
    };
}

/// The units b,
/// k,
/// m and g are powers of 1024 and a bare number is bytes.
#[test]
fn converts_memory_units_and_bare_bytes() {
    assert_eq!(
        memory_bytes("1k").expect("1k"),
        1_024 * memory_bytes("1b").expect("1b")
    );
    assert_eq!(
        memory_bytes("1m").expect("1m"),
        1_024 * memory_bytes("1k").expect("1k")
    );
    assert_eq!(
        memory_bytes("1g").expect("1g"),
        1_024 * memory_bytes("1m").expect("1m")
    );
    assert_eq!(
        memory_bytes("2g").expect("2g"),
        2 * memory_bytes("1g").expect("1g")
    );
    assert_eq!(
        memory_bytes("512").expect("512"),
        memory_bytes("512b").expect("512b")
    );
    assert_eq!(
        memory_bytes("2048m").expect("2048m"),
        memory_bytes("2g").expect("2g")
    );
    assert!(memory_bytes("1500m").expect("1500m") < memory_bytes("2g").expect("2g"));
    assert!(memory_bytes("2049m").expect("2049m") > memory_bytes("2g").expect("2g"));
}

/// Malformed memory text is refused with the exact tooling error.
#[test]
fn refuses_non_memory_sizes_with_exact_message() {
    for text in ["", "lots", "0g", "1.5g", "-1m", "g"] {
        let error: CargoMutantsToolingError = memory_bytes(text).expect_err("bad memory must fail");
        assert_eq!(error.name(), "CargoMutantsToolingError");
        assert_eq!(
            error.to_string(),
            format!(
                "{text} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
            )
        );
        assert_eq!(
            error,
            CargoMutantsToolingError::NotMemorySize {
                size: text.to_string(),
            }
        );
    }
}

/// Memory text whose byte product overflows the unsigned width is rejected.
#[test]
fn rejects_memory_size_overflow() {
    let too_large: &str = "18446744073709551615g";
    assert!(memory_bytes(too_large).is_err());
}

/// Defaults are two gibibytes,
/// two CPUs and five hundred twelve processes.
#[test]
fn defaults_match_the_repository_container_rule() {
    let defaults: ContainerLimits = default_container_limits();
    assert_eq!(defaults.memory, "2g");
    assert_eq!(defaults.cpus, 2.0);
    assert_eq!(defaults.pids_limit, 512);
    assert_eq!(
        build_limit_arguments(&defaults),
        vec![
            "--memory=2g".to_string(),
            "--cpu-period=100000".to_string(),
            "--cpu-quota=200000".to_string(),
        ]
    );
    assert_eq!(memory_arguments(&defaults), vec!["--memory=2g".to_string()]);
    assert_eq!(parallel_jobs(&defaults), 2);
}

/// Overrides change memory,
/// CPU and the derived quota while keeping the period.
#[test]
fn overrides_build_and_run_arguments() {
    let limits: ContainerLimits = overridden_limits();
    assert_eq!(
        build_limit_arguments(&limits),
        vec![
            "--memory=512m".to_string(),
            "--cpu-period=100000".to_string(),
            "--cpu-quota=150000".to_string(),
        ]
    );
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    environment.insert(DISK_WEIGHT_SWITCH.to_string(), DISK_WEIGHT_OFF.to_string());
    let mut options: DiskWeightOptions<'_> = switch_off_options(&environment);
    assert_eq!(
        run_limit_arguments(&limits, true, &mut options),
        vec![
            "--memory=512m".to_string(),
            "--cpus=1.5".to_string(),
            "--pids-limit=64".to_string(),
        ]
    );
    assert_eq!(
        container_limit_arguments(&limits, &mut options),
        vec![
            "--memory=512m".to_string(),
            "--cpus=1.5".to_string(),
            "--pids-limit=64".to_string(),
        ]
    );
    let mut without_pids: DiskWeightOptions<'_> = switch_off_options(&environment);
    assert_eq!(
        run_limit_arguments(&limits, false, &mut without_pids),
        vec!["--memory=512m".to_string(), "--cpus=1.5".to_string()]
    );
}

/// Every run argument list ends with the disk weight,
/// whatever the limits and process cap.
#[test]
fn run_arguments_end_with_disk_weight_for_available_hierarchy() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpu io\n");
    write_tree_file(root, "cgroup.subtree_control", "cpu io\n");
    write_tree_file(root, "io.cost.model", "");
    write_tree_file(root, "machine.slice/cgroup.controllers", "cpu io\n");
    write_tree_file(root, "machine.slice/io.weight", "default 100\n");
    let empty: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    let defaults: ContainerLimits = default_container_limits();
    let overridden: ContainerLimits = overridden_limits();
    let limits_list: [ContainerLimits; 2] = [defaults, overridden];
    for limits in &limits_list {
        for with_pids_limit in [true, false] {
            let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
                environment: Some(&empty),
                control_group_root: Some(root),
                user_id: None,
                rootful: Some(true),
                stderr: None,
            };
            let built: Vec<String> = run_limit_arguments(limits, with_pids_limit, &mut options);
            let tail: Vec<String> = built[built.len() - 2..].to_vec();
            assert_eq!(
                tail,
                vec![
                    format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
                    format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
                ]
            );
        }
    }
}

/// The CFS quota rounds floating point noise to a whole microsecond.
#[test]
fn rounds_the_derived_cpu_quota() {
    assert_eq!(cpu_quota_microseconds(2.0), 200_000);
    assert_eq!(cpu_quota_microseconds(1.5), 150_000);
    assert_eq!(cpu_quota_microseconds(0.1), 10_000);
    assert_eq!(cpu_quota_microseconds(0.07), 7_000);
}

/// Parallel jobs floor the CPU count and never drop below one.
#[test]
fn floors_parallel_jobs_at_one() {
    let mut four: ContainerLimits = default_container_limits();
    four.cpus = 4.0;
    let mut fractional: ContainerLimits = default_container_limits();
    fractional.cpus = 2.5;
    let mut half: ContainerLimits = default_container_limits();
    half.cpus = 0.5;
    assert_eq!(parallel_jobs(&four), 4);
    assert_eq!(parallel_jobs(&fractional), 2);
    assert_eq!(parallel_jobs(&half), 1);
}

/// Whole-number and memory-size predicates accept only the documented forms.
#[test]
fn validates_whole_numbers_and_memory_sizes() {
    assert!(is_positive_whole_number("1"));
    assert!(is_positive_whole_number("128"));
    for text in ["0", "01", "1.5", ""] {
        assert!(
            !is_positive_whole_number(text),
            "{text} must not be a whole number"
        );
    }
    assert!(is_memory_size("2g"));
    assert!(is_memory_size("512m"));
    for text in ["", "g", "0g", "01g", "2G", "--"] {
        assert!(!is_memory_size(text), "{text} must not be a memory size");
    }
}

/// CPU counts accept up to two decimals down to one hundredth.
#[test]
fn validates_cpu_counts() {
    for text in ["1", "0.5", "0.01", "2.25", "16"] {
        assert!(is_cpu_count(text), "{text} must be accepted");
    }
    for text in ["0", "0.001", "1.", ".5", "-1", "1e1", "01", ""] {
        assert!(!is_cpu_count(text), "{text} must be rejected");
    }
}

/// Limit flags map between enum variants and their command-line spelling.
#[test]
fn maps_limit_flags_to_their_spelling() {
    assert_eq!(ContainerLimitFlag::Memory.as_str(), "--memory");
    assert_eq!(ContainerLimitFlag::Cpus.as_str(), "--cpus");
    assert_eq!(ContainerLimitFlag::PidsLimit.as_str(), "--pids-limit");
    for flag in [
        ContainerLimitFlag::Memory,
        ContainerLimitFlag::Cpus,
        ContainerLimitFlag::PidsLimit,
    ] {
        assert_eq!(ContainerLimitFlag::from_argument(flag.as_str()), Some(flag));
    }
    assert_eq!(ContainerLimitFlag::from_argument("--other"), None);
}
