//! Container bounds,
//! identity arguments and fixture-root arguments of the rented gate's own program,
//! built from the existing gate limits and the shared mutation container-option library.
//! The suite container binds the machine's prepared btrfs folder as its fixture root,
//! so the gate's btrfs controls run on a real btrfs filesystem,
//! and names that folder for the real-subvolume controls as well.

/// Import the borrowed path type the evidence directory is handed in as.
/// Import the ordered environment map the host search path is read from.
///
/// What:
///     `BTreeMap<String, String>` holds one value per environment name in sorted order;
///     its sibling `HashMap` would not keep a stable order.
/// Why:
///     The host PowerShell lookup reads `PATH` from the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;
/// Import the borrowed path type the mounted folders are built from.
use std::path::Path;

/// Import the lowest disk weight the container option library allows,
/// used when the kernel lacks io.weight support.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::LOWEST_DISK_WEIGHT;
/// Import the disk-weight options record the container bounds builder takes.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

/// Import the test image's package root and subject crate names that the bounds derive from.
use crate::container_image_containerfile::{
    IMAGE_PACKAGE_ROOT,
    SUBJECT_CRATE,
};
/// Import the gate limit and bounds records and the builders that turn a processor count into the two containers' arguments.
use crate::container_image_gate_limits::{
    GateContainerBounds,
    GateLimits,
    gate_container_bounds,
    gate_limits_for_cpus,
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
    return environment_value
        .unwrap_or(DEFAULT_GATE_IMAGE_TAG)
        .to_string();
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

/// The suite container PATH without any mounted pwsh folder.
const SUITE_PATH_WITHOUT_PWSH: &str =
    "/opt/rustup/toolchain/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// The result of placing one host PowerShell 7 binary into the suite container.
pub struct SuitePwshHost {
    /// The podman arguments that mount the real PowerShell folder and put it last on PATH,
    /// or only the PATH when no folder may be mounted.
    pub arguments: Vec<String>,
    /// A sentence saying what is missing when the real file stands in a system folder.
    pub note: Option<String>,
}

/// What:
///  `suite_pwsh_host_of` decides the suite's PowerShell arguments for one resolved host pwsh binary.
/// Why:
///  `/usr/bin`,
///  `/bin` and `/usr/local/bin` are refused because a mount of one of them would shadow the image's own
///  programs in the same folder;
///  every other folder,
///  including another system folder such as `/usr/sbin`,
///  `/sbin` or `/usr/lib`,
///  or a folder with thousands of programs,
///  is mounted and sits **last** on the container's `PATH`,
///  so the image's folders are searched first and nothing in the mounted folder can hide a program of the image.
pub fn suite_pwsh_host_of(real_pwsh: &Path) -> SuitePwshHost {
    let folder: String = match real_pwsh.parent() {
        Some(parent) => parent.to_string_lossy().into_owned(),
        None => String::from("/"),
    };
    for system_folder in ["/usr/bin", "/bin", "/usr/local/bin"] {
        if folder == system_folder {
            let note: String = format!(
                "no PowerShell 7 folder was mounted into the suite container: the real pwsh is {}; it stands in the system folder {}, whose programs belong to the image, so pwsh is missing from the container PATH",
                real_pwsh.display(),
                folder
            );
            return SuitePwshHost {
                arguments: vec![
                    String::from("--env"),
                    format!("PATH={SUITE_PATH_WITHOUT_PWSH}"),
                ],
                note: Some(note),
            };
        }
    }
    return SuitePwshHost {
        arguments: vec![
            String::from("--volume"),
            format!("{folder}:/opt/pwsh:ro"),
            String::from("--env"),
            format!("PATH={SUITE_PATH_WITHOUT_PWSH}:/opt/pwsh"),
        ],
        note: None,
    };
}

/// Find the first pwsh on one search path and answer its real file.
fn resolved_pwsh_on_path(
    environment: Option<&BTreeMap<String, String>>
) -> Option<std::path::PathBuf> {
    let given = environment?;
    let path = given.get("PATH")?;
    for folder in path.split(':') {
        if folder.is_empty() {
            continue;
        }
        let candidate: std::path::PathBuf = Path::new(folder).join("pwsh");
        if candidate.is_file() {
            return Some(std::fs::canonicalize(candidate.as_path()).unwrap_or(candidate));
        }
    }
    return None;
}

/// What:
///  `suite_pwsh_arguments` mounts the resolved PowerShell 7 folder and puts it last on the suite's search path.
/// Why:
///  the suite's image has no network and pwsh comes from the lock's archive on the machine;
///  last on PATH means its folder can hide no program of the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suitePwshArguments(): string[]
/// ```
pub fn suite_pwsh_arguments() -> Vec<String> {
    let candidate: std::path::PathBuf = Path::new("/opt/pwsh").join("pwsh");
    let real: Option<std::path::PathBuf> = if candidate.is_file() {
        Some(std::fs::canonicalize(candidate.as_path()).unwrap_or(candidate))
    } else {
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        if let Ok(path) = std::env::var("PATH") {
            environment.insert(String::from("PATH"), path);
        }
        resolved_pwsh_on_path(Some(&environment))
    };
    let Some(real_pwsh) = real else {
        eprintln!(
            "no PowerShell 7 program was found at /opt/pwsh/pwsh or on PATH, so pwsh is missing from the suite container"
        );
        return Vec::new();
    };
    let host = suite_pwsh_host_of(real_pwsh.as_path());
    if let Some(note) = &host.note {
        eprintln!("{note}");
    }
    return host.arguments;
}

/// Build the suite's PowerShell arguments for one host folder.
pub fn suite_pwsh_arguments_from(host_folder: &str) -> Vec<String> {
    return suite_pwsh_host_of(Path::new(host_folder).join("pwsh").as_path()).arguments;
}

/// Find the host folder holding `pwsh` on one search path and answer the suite's mount arguments.
/// An empty list means the host has no pwsh to mount,
/// the same empty answer `suite_pwsh_arguments` gives when it finds none:
/// both callers let the image's own PATH stand in that case.
pub fn host_pwsh_suite_arguments(environment: Option<&BTreeMap<String, String>>) -> Vec<String> {
    let Some(real_pwsh) = resolved_pwsh_on_path(environment) else {
        eprintln!(
            "no PowerShell 7 program was found on PATH, so pwsh is missing from the suite container"
        );
        return Vec::new();
    };
    let host = suite_pwsh_host_of(real_pwsh.as_path());
    if let Some(note) = &host.note {
        eprintln!("{note}");
    }
    return host.arguments;
}

/// The extra Clippy-container arguments for one mounted toolchain symlink path.
pub fn clippy_toolchain_arguments(sysroot: &str) -> Vec<String> {
    return vec![
        String::from("--security-opt"),
        String::from("label=disable"),
        String::from("--volume"),
        format!("{sysroot}:/toolchain:ro"),
        String::from("--env"),
        String::from(
            "PATH=/toolchain/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
        ),
        String::from("--env"),
        String::from("RUSTC=/toolchain/bin/rustc"),
        String::from("--env"),
        String::from("RUSTDOC=/toolchain/bin/rustdoc"),
    ];
}

/// What:
///     `rented_machine_processor_count` reads how many processors the rented gate's machine gives this process.
/// Why:
///     A rented machine is this run's alone,
///     so the gate's containers get every processor it has;
///     reading the count here lets them follow the machine instead of the workstation's shared four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rentedMachineProcessorCount(): number {
///   return Math.max(1, os.availableParallelism());
/// }
/// ```
pub fn rented_machine_processor_count() -> u32 {
    // What: `available_parallelism()` reports how many threads this process may run at once,
    //     including its cgroup CPU quota; `map_or(1, ...)` substitutes one when the system gives no count.
    // Why: the count comes from the rented machine at run time, and a host that reports no count
    //     still gets a usable whole number of processors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = os.availableParallelism() || 1;
    // ```
    let count: usize = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    // What: `u32::try_from(count).unwrap_or(u32::MAX)` keeps a count wider than four billion
    //     from wrapping into a smaller number.
    // Why: the gate limits take a `u32`, and a machine cannot hold more processors than that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bounded = Math.min(count, 0xffffffff);
    // ```
    return u32::try_from(count).unwrap_or(u32::MAX);
}

/// What:
///     `container_bounds_for_cpus` builds both gate containers' complete bounds at a stated processor count.
/// Why:
///     Tests state four or eight processors to check the exact arguments,
///     and the shipped path passes the rented machine's own count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerBoundsForCpus({ cpus, includeDiskWeight, syscallProfile, options }): ProgramContainerBounds
/// ```
pub fn container_bounds_for_cpus(
    cpus: u32,
    include_disk_weight: bool,
    syscall_profile: &SyscallProfile,
    options: &mut DiskWeightOptions<'_>,
) -> ProgramContainerBounds {
    let limits: GateLimits = gate_limits_for_cpus(cpus);
    let mut shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
    ];
    shared.extend(syscall_profile.arguments.iter().cloned());
    let complete: GateContainerBounds = gate_container_bounds(
        shared.as_slice(),
        &limits.limits,
        &limits.clippy_limits,
        options,
    );
    if include_disk_weight {
        return ProgramContainerBounds {
            suite: complete.suite,
            clippy: complete.clippy,
            suite_memory: limits.limits.memory.clone(),
            clippy_memory: limits.clippy_limits.memory.clone(),
        };
    }
    let weight_word: String = format!("--blkio-weight={LOWEST_DISK_WEIGHT}");
    let conf_word: String = format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}");
    let mut suite: Vec<String> = Vec::new();
    for argument in complete.suite {
        if argument != weight_word && argument != conf_word {
            suite.push(argument);
        }
    }
    let mut clippy: Vec<String> = Vec::new();
    for argument in complete.clippy {
        if argument != weight_word && argument != conf_word {
            clippy.push(argument);
        }
    }
    return ProgramContainerBounds {
        suite,
        clippy,
        suite_memory: limits.limits.memory.clone(),
        clippy_memory: limits.clippy_limits.memory.clone(),
    };
}

/// The bounds both gate containers share and their own limits on the rented machine.
pub fn container_bounds_of(
    include_disk_weight: bool,
    syscall_profile: &SyscallProfile,
    options: &mut DiskWeightOptions<'_>,
) -> ProgramContainerBounds {
    let cpus: u32 = rented_machine_processor_count();
    return container_bounds_for_cpus(cpus, include_disk_weight, syscall_profile, options);
}
