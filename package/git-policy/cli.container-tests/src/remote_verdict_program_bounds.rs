//! Container bounds,
//! identity arguments and fixture-root arguments of the rented gate's own program,
//! built from the existing gate limits and the shared mutation container-option library.
//! The suite container binds the machine's prepared btrfs folder as its fixture root,
//! so the gate's btrfs controls run on a real btrfs filesystem,
//! and names that folder for the real-subvolume controls as well.

/// Import the borrowed path type the evidence directory is handed in as.
use std::path::Path;

/// Import the lowest disk weight the container option library allows,
/// used when the kernel lacks io.weight support.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::LOWEST_DISK_WEIGHT;
/// Import the disk-weight options record the container bounds builder takes.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the default container limits the gate's limits start from.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::default_container_limits;

/// Import the test image's package root and subject crate names that the bounds derive from.
use crate::container_image_containerfile::{
    IMAGE_PACKAGE_ROOT,
    SUBJECT_CRATE,
};
/// Import the gate limit and bounds records,
/// the CPU constant and the builders that turn the limits into the two containers' arguments.
use crate::container_image_gate_limits::{
    GATE_CONTAINER_CPUS,
    GateContainerBounds,
    GateLimits,
    gate_container_bounds,
    gate_limits_from,
};
/// What:
///     `RENTED_BTRFS_ROOT` is the absolute host folder where the rented machine mounts its btrfs fixture filesystem.
/// Why:
///     Binding that folder into the suite container gives its btrfs controls a real btrfs root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_BTRFS_ROOT } from './native-rented-machine-constants.ts';
/// ```
use crate::remote_prepare_machine_constants::RENTED_BTRFS_ROOT;
/// Import the program bounds record and the syscall profile the bounds builder appends.
use crate::remote_verdict_program_operations::{
    ProgramContainerBounds,
    SyscallProfile,
};
/// Import the default image tag a call uses when no environment value names one.
use crate::remote_verdict_script_constants::DEFAULT_GATE_IMAGE_TAG;

/// Label every container of one gate run carries.
const GATE_RUN_LABEL_NAME: &str = "dev.monochromatic.git-policy.gate-run";
/// Prefix of every gate container's name.
const GATE_CONTAINER_NAME_PREFIX: &str = "gpc-gate";
/// Environment variable moving the Rust test fixture root.
const GATE_FIXTURE_ROOT_VARIABLE: &str = "CLI_GIT_TEST_ROOT";
/// Environment variable telling the real-subvolume controls where the btrfs root is.
const GATE_REAL_BTRFS_ROOT_VARIABLE: &str = "CLI_GIT_REAL_BTRFS_ROOT";

/// Read the image tag from an optional environment value.
pub fn gate_image_tag_of(environment_value: Option<&str>) -> String {
    return environment_value.unwrap_or(DEFAULT_GATE_IMAGE_TAG).to_string();
}

/// The run id every container of one run carries.
pub fn gate_run_id_of(evidence_directory: &Path) -> String {
    let text: String = evidence_directory.to_string_lossy().into_owned();
    return crate::guest_script_host_paths::basename_posix(text.as_str());
}

/// The `--name` and `--label` arguments of one gate container.
pub fn gate_container_arguments_of(
    run_id: &str,
    role: &str,
) -> Vec<String> {
    return vec![
        String::from("--name"),
        format!("{GATE_CONTAINER_NAME_PREFIX}-{run_id}-{role}"),
        String::from("--label"),
        format!("{GATE_RUN_LABEL_NAME}={run_id}"),
    ];
}

/// The bind-mount and environment arguments that point the suite at the machine's btrfs fixture folder.
pub fn fixture_root_arguments() -> Vec<String> {
    // What: `root` is the derived fixture root path inside the suite container.
    // Why:
    //  both the mount destination and the environment variable carry it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = `${IMAGE_PACKAGE_ROOT}/${SUBJECT_CRATE}/target/gate-fixtures`;
    // ```
    let root: String = format!("{IMAGE_PACKAGE_ROOT}/{SUBJECT_CRATE}/target/gate-fixtures");
    // What: `mount_argument` binds the machine's btrfs folder to the container fixture root read-write.
    // Why:
    //  the controls create subvolumes and fixtures below that folder, so the mount must be writable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mountArgument = `${RENTED_BTRFS_ROOT}:${root}:rw`;
    // ```
    let mount_argument: String = format!("{RENTED_BTRFS_ROOT}:{root}:rw");
    // What: `variable_argument` is the environment assignment naming the container's fixture root.
    // Why:
    //  both faces of the suite read `CLI_GIT_TEST_ROOT` from the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variableArgument = `${GATE_FIXTURE_ROOT_VARIABLE}=${root}`;
    // ```
    let variable_argument: String = format!("{GATE_FIXTURE_ROOT_VARIABLE}={root}");
    // What: `real_btrfs_root_argument` is the environment assignment naming the btrfs root the real-subvolume controls use.
    // Why:
    //  the controls skip unless this separate variable says the fixture root is on a real btrfs filesystem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realBtrfsRootArgument = `${GATE_REAL_BTRFS_ROOT_VARIABLE}=${root}`;
    // ```
    let real_btrfs_root_argument: String = format!("{GATE_REAL_BTRFS_ROOT_VARIABLE}={root}");
    // What: `vec![...]` builds the ordered option list.
    // Why:
    //  podman reads options in argument order before the image name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--volume', mountArgument, '--env', variableArgument, '--env', realBtrfsRootArgument];
    // ```
    return vec![
        "--volume".to_string(),
        mount_argument,
        "--env".to_string(),
        variable_argument,
        "--env".to_string(),
        real_btrfs_root_argument,
    ];
}

/// The extra Clippy-container arguments for one mounted toolchain symlink path.
pub fn clippy_toolchain_arguments(sysroot: &str) -> Vec<String> {
    return vec![
        String::from("--security-opt"),
        String::from("label=disable"),
        String::from("--volume"),
        format!("{sysroot}:/toolchain:ro"),
        String::from("--env"),
        String::from("PATH=/toolchain/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"),
        String::from("--env"),
        String::from("RUSTC=/toolchain/bin/rustc"),
        String::from("--env"),
        String::from("RUSTDOC=/toolchain/bin/rustdoc"),
    ];
}

/// The bounds both gate containers share and their own limits.
pub fn container_bounds_of(
    include_disk_weight: bool,
    syscall_profile: &SyscallProfile,
    options: &mut DiskWeightOptions<'_>,
) -> ProgramContainerBounds {
    let mut given = default_container_limits();
    given.cpus = f64::from(GATE_CONTAINER_CPUS);
    let limits: GateLimits = gate_limits_from(&given, &[]);
    let mut shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
    ];
    shared.extend(syscall_profile.arguments.iter().cloned());
    let complete: GateContainerBounds =
        gate_container_bounds(shared.as_slice(), &limits.limits, &limits.clippy_limits, options);
    if include_disk_weight {
        return ProgramContainerBounds {
            suite: complete.suite,
            clippy: complete.clippy,
        };
    }
    let weight_word: String = format!("--blkio-weight={LOWEST_DISK_WEIGHT}");
    let conf_word: String = format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}");
    let keep = |argument: &String| -> bool {
        return argument != &weight_word && argument != &conf_word;
    };
    return ProgramContainerBounds {
        suite: complete.suite.into_iter().filter(keep).collect(),
        clippy: complete.clippy.into_iter().filter(keep).collect(),
    };
}
