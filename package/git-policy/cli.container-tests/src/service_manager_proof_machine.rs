//! What:
//!  Starts and provisions the disposable proof container,
//!  waits for its system manager and loads the transient units a reload costs time over.
//! Why:
//!  Both proofs run against one machine whose manager has thousands of units;
//!  starting it is the first step of each proof,
//!  and every command word here is part of the captured reference behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await startMachine({ image, units });
//! ```

/// What:
///  `CONTAINER_RUNTIME_DIRECTORY` and `CONTAINER_USER` name the account and its runtime folder inside the container,
///  `MANAGER_LOG_PATH` is the log file the fixture's user manager writes,
///  `MEMORY_LIMIT` is the memory cap of a proof container,
///  `READINESS_ATTEMPTS` and `READINESS_PAUSE_MILLISECONDS` size the readiness wait,
///  and `RELEASE_SEED_PATH`,
///  `RELEASE_FIRST_PATH` and `RELEASE_SECOND_PATH` are the folders the three Git releases sit in.
///  Their sibling typing them here would drift from the scripts that spell them.
/// Why:
///  this module starts the container,
///  waits for its manager and copies those releases into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memoryLimit = '8g'; const readinessAttempts = 240;
/// ```
use crate::service_manager_proof_constants::{
    CONTAINER_RUNTIME_DIRECTORY,
    CONTAINER_USER,
    MANAGER_LOG_PATH,
    MEMORY_LIMIT,
    READINESS_ATTEMPTS,
    READINESS_PAUSE_MILLISECONDS,
    RELEASE_FIRST_PATH,
    RELEASE_SECOND_PATH,
    RELEASE_SEED_PATH,
};
/// What:
///  `ProofContext` is the effectful handle the machine steps receive:
///  command runner,
///  printer,
///  sleeper and started containers.
///  Its sibling module globals would share one machine list between proof runs.
/// Why:
///  starting,
///  provisioning and waiting all run their commands and sleeps through this context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await context.inside({ machine, script });
/// ```
use crate::service_manager_proof_context::ProofContext;
/// What:
///  `ServiceManagerProofError` is the refusal a machine step returns when the container or its manager cannot be used.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  starting the machine and waiting for its manager both return it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `Machine` names the started proof container and its unit count,
///  and `container_name_of` builds that name from the injected process and clock readings.
///  Their sibling building the name inline would make a captured command differ per run.
/// Why:
///  the start step returns the `Machine` and every later step names it in its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = containerNameOf(identity);
/// ```
use crate::service_manager_proof_machine_types::{
    Machine,
    container_name_of,
};
/// What:
///  `javascript_number_to_string` prints a number the way JavaScript's `String(number)` does,
///  and `trim_javascript_whitespace` trims both ends by JavaScript's whitespace set.
///  Their sibling Rust's `to_string` and `trim` would word numbers and strip whitespace differently.
/// Why:
///  the machine's readiness loop compares printed numbers and trims its answers as its TypeScript form did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(units); text.trim();
/// ```
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// What:
///  `DiskWeightOptions` carries the environment and root options the shared disk-weight argument reads.
///  Its sibling passing the environment as one map here would skip how a rootless run computes the weight.
/// Why:
///  an injected environment from the proof context reaches the shared disk-weight argument through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const diskWeight = diskWeightOptions({ environment });
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight_types::DiskWeightOptions;
/// What:
///  `ContainerLimits` is the memory,
///  CPU and process caps of one container,
///  and `container_limit_arguments` turns them into the argument list a container start takes.
///  Their sibling typing `--memory` and `--cpus` here would repeat the shared limit implementation.
/// Why:
///  the proof container is started with the same bounds the mutation engine's containers carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = containerLimitArguments({ memory: memoryLimit, cpus: 2, pidsLimit: 1_024 });
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    container_limit_arguments,
};
/// What:
///  `fs` is the standard filesystem module,
///  used here to create the identity folder and write the container's machine identity file.
///  Its sibling `std::path` only names paths and never touches the filesystem.
/// Why:
///  the start step materializes the identity file and its scratch folder before any container mounts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` an owned growable one.
///  Their sibling `String` would lose the platform's path rules.
/// Why:
///  the identity file's path is built by joining the scratch base and kept as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityPath = join(scratchBase, 'machine-id');
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Duration` is a span of time.
///  Its sibling a bare millisecond count would not match the sleeper's signature.
/// Why:
///  the readiness pause between two manager checks is passed to the sleeper as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
use std::time::Duration;

/// What:
///  `machine_identity_file_text` is the `/etc/machine-id` content the fixture writes.
/// Why:
///  A manager running as PID 1 needs an identity file and the gate image lacks one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '0123456789abcdef0123456789abcdef\n';
/// ```
pub const MACHINE_IDENTITY_TEXT: &str = "0123456789abcdef0123456789abcdef\n";

/// What:
///  `machine_limit_arguments` builds the container bounds through the shared mutation engine.
/// Why:
///  Memory,
///  CPU,
///  process and disk-weight options live in one shared implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerLimitArguments({ memory: memoryLimit, cpus: 2, pidsLimit: 1_024 });
/// ```
pub fn machine_limit_arguments(context: &ProofContext) -> Vec<String> {
    let limits: ContainerLimits = ContainerLimits {
        memory: MEMORY_LIMIT.to_owned(),
        cpus: 2.0,
        pids_limit: 1_024,
    };
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: context.disk_weight_environment(),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    return container_limit_arguments(&limits, &mut options);
}

/// What:
///  `machine_run_arguments` builds the exact `podman run` command for a proof machine.
/// Why:
///  The container name,
///  identity mount,
///  network isolation,
///  system manager init
///  and image are all captured command words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['podman', 'run', '--detach', '--name', container, `--user=${containerUser}`, ...containerLimitArguments(...), '--network=none', '--systemd=always', '--security-opt=label=disable', `--mount=type=bind,source=${identity},destination=/etc/machine-id,readonly`, '--entrypoint=/usr/lib/systemd/systemd', image];
/// ```
pub fn machine_run_arguments(
    context: &ProofContext,
    container: &str,
    identity: &Path,
    image: &str,
) -> Vec<String> {
    let mut args: Vec<String> = vec![
        String::from("podman"),
        String::from("run"),
        String::from("--detach"),
        String::from("--name"),
        container.to_owned(),
        format!("--user={CONTAINER_USER}"),
    ];
    args.extend(machine_limit_arguments(context));
    args.push(String::from("--network=none"));
    args.push(String::from("--systemd=always"));
    args.push(String::from("--security-opt=label=disable"));
    args.push(format!(
        "--mount=type=bind,source={},destination=/etc/machine-id,readonly",
        identity.display()
    ));
    args.push(String::from("--entrypoint=/usr/lib/systemd/systemd"));
    args.push(image.to_owned());
    return args;
}

/// What:
///  `machine_setup_script` is the script that prepares the runtime folders,
///  starts the private session bus and user manager,
///  and waits for its socket.
/// Why:
///  The wrapper proof may reach only the manager inside its own container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [mkdir --parents ..., chmod 700 ..., ulimit -n 65536, dbus-daemon ..., systemd --user ..., wait loop, systemctl is-system-running].join('\n');
/// ```
pub fn machine_setup_script() -> String {
    let runtime: &str = CONTAINER_RUNTIME_DIRECTORY;
    let lines: [String; 7] = [
        format!(
            "mkdir --parents {runtime}/systemd/user {RELEASE_FIRST_PATH} {RELEASE_SECOND_PATH} {RELEASE_SEED_PATH}"
        ),
        format!("chmod 700 {runtime}"),
        String::from("ulimit -n 65536"),
        format!(
            "/usr/sbin/dbus-daemon --session --address=unix:path={runtime}/bus --nofork --nopidfile --syslog-only --fork"
        ),
        format!(
            "DBUS_SESSION_BUS_ADDRESS=unix:path={runtime}/bus /usr/lib/systemd/systemd --user >{MANAGER_LOG_PATH} 2>&1 &"
        ),
        format!(
            "for _ in $(seq 1 200); do [ -S {runtime}/systemd/private ] && break; sleep 0.1; done"
        ),
        String::from("systemctl --user is-system-running --wait 2>/dev/null || true"),
    ];
    return lines.join("\n");
}

/// What:
///  `machine_load_units_script` is the script that starts the requested transient units,
///  reloads the manager and counts its listed units.
/// Why:
///  The loaded unit count is what makes a manager-wide reload cost time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = ['i=0', `while [ "$i" -lt ${String(units)} ]; do`, ...]; lines.join('\n');
/// ```
pub fn machine_load_units_script(units: f64) -> String {
    let unit_text: String = javascript_number_to_string(units);
    let lines: [String; 8] = [
        String::from("i=0"),
        format!("while [ \"$i\" -lt {unit_text} ]; do"),
        String::from(
            "  busctl --user call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager \\",
        ),
        String::from(
            "    StartTransientUnit \"ssa(sv)a(sa(sv))\" \"bulk-$i.service\" replace 3 Type s oneshot RemainAfterExit b true \\",
        ),
        String::from(
            "    ExecStart \"a(sasb)\" 1 /bin/true 1 /bin/true 0 0 >/dev/null 2>&1 || true",
        ),
        String::from("  i=$((i+1))"),
        String::from("done"),
        String::from("systemctl --user daemon-reload"),
    ];
    let mut script: String = lines.join("\n");
    script.push('\n');
    script.push_str("systemctl --user list-units --all --no-legend --no-pager | wc -l");
    return script;
}

/// What:
///  `wait_for_system_manager` waits until the container's init manager is up.
/// Why:
///  A manager still starting cannot start a user manager;
///  the wait is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForSystemManager({ machine, attempt }) { if (attempt >= readinessAttempts) throw ...; const state = await askedOrNothing({ machine, script: 'systemctl is-system-running || true' }); if (state === 'running' || state === 'degraded') return; await pause(readinessPauseMilliseconds); return waitForSystemManager({ machine, attempt: attempt + 1 }); }
/// ```
pub fn wait_for_system_manager(
    context: &mut ProofContext,
    machine: &Machine,
) -> Result<(), ServiceManagerProofError> {
    let mut attempt: u64 = 0;
    while attempt < READINESS_ATTEMPTS {
        let state: String =
            context.asked_or_nothing(machine, "systemctl is-system-running || true");
        if state == "running" || state == "degraded" {
            return Ok(());
        }
        context.sleep(Duration::from_millis(READINESS_PAUSE_MILLISECONDS));
        attempt += 1;
    }
    return Err(ServiceManagerProofError::new(format!(
        "the container {} never brought its system manager up",
        machine.container
    )));
}

/// What:
///  `start_machine` starts the container,
///  keeps it for cleanup,
///  waits for its manager and loads its transient units.
/// Why:
///  The TypeScript `startMachine` is the one entry both proofs use to make a
///  disposable machine whose init is a system manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function startMachine({ image, units }): Promise<RunningMachine> { ... }
/// ```
pub fn start_machine(
    context: &mut ProofContext,
    image: &str,
    units: f64,
) -> Result<Machine, ServiceManagerProofError> {
    let scratch_base: PathBuf = context.scratch_base().to_path_buf();
    if let Err(error) = fs::create_dir_all(scratch_base.as_path()) {
        return Err(ServiceManagerProofError::new(error.to_string()));
    }
    let container: String = container_name_of(context.identity());
    let identity: PathBuf = scratch_base.join(format!("machine-id-{container}"));
    if let Err(error) = fs::write(identity.as_path(), MACHINE_IDENTITY_TEXT) {
        return Err(ServiceManagerProofError::new(error.to_string()));
    }
    let machine: Machine = Machine {
        container,
        units,
    };
    let args: Vec<String> =
        machine_run_arguments(context, &machine.container, identity.as_path(), image);
    context.run(args.as_slice())?;
    context.keep(machine.clone(), identity);
    wait_for_system_manager(context, &machine)?;
    let setup: String = machine_setup_script();
    context.inside(&machine, setup.as_str())?;
    let loaded_script: String = machine_load_units_script(units);
    let loaded: String = context.inside(&machine, loaded_script.as_str())?;
    let trimmed: &str = trim_javascript_whitespace(loaded.as_str());
    context.line(
        format!(
            "machine {}: holding {trimmed} units, so a reload of it costs what a loaded host's costs",
            machine.container
        )
        .as_str(),
    );
    return Ok(machine);
}
