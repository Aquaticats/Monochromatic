//! What:
//!  The machine size a rented gate asks for and the refusal a backend without named sizes gives `--flavor`.
//! Why:
//!  The gate needs eight vCPUs and sixteen GiB on OVHcloud,
//!  libvirt,
//!  Google Cloud and the virtual provider,
//!  with thirty-two GiB on the last two,
//!  four vCPUs and sixteen GiB on Beam,
//!  and only OVHcloud accepts a catalogue flavor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateMachineVcpusOf, gateMachineSizeWords, ovhFlavorInEffect, gateFlavorVerdict, gateMachineSizeLineOf } from './native-rented-gate-machine-size.ts';
//! ```

/// What:
///  `GuestBackendKind` is the typed backend kind the sizing functions branch on.
/// Why:
///  The TypeScript functions only read `backend.kind`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GuestBackendKind } from './rented_options_guest_backend_kind.rs';
/// ```
use crate::rented_options_guest_backend_kind::GuestBackendKind;
/// Import the default checks deadline used when a call names none,
/// so the default create words and the kept machine's following call share one value.
/// What:
///     `DEFAULT_CHECKS_DEADLINE_SECONDS` is the whole-second deadline a call gives each check
///     when the command line names none.
/// Why:
///     the following call of a kept machine may also name no deadline,
///     so its reserved time reads the same constant as the option parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_CHECKS_DEADLINE_SECONDS } from './rented_options_command_line.rs';
/// ```
use crate::rented_options_command_line::DEFAULT_CHECKS_DEADLINE_SECONDS;
/// Import the destroy recipe step bound,
/// which covers the guest recipe's destroy command for a gate or checks call.
/// What:
///     `RECIPE_STEP_TIMEOUT_MS` is the milliseconds one guest recipe step may run.
/// Why:
///     the destroy of a gate machine is one guest recipe step,
///     so the machine must stay alive at least that long after the call starts destructing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECIPE_STEP_TIMEOUT_MS } from './guest_options_bounds.rs';
/// ```
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the log follower's bound for repeated unreadable reads,
/// which is part of following the machine's log before the call gives up.
/// What:
///     `UNREADABLE_LOG_BOUND_MS` is how long log reads may fail one after another before the follower stops.
/// Why:
///     a machine whose log stays unreadable is followed for this bound,
///     so its provider deletion time includes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNREADABLE_LOG_BOUND_MS } from './remote_machine_log_follow.rs';
/// ```
use crate::remote_machine_log_follow::UNREADABLE_LOG_BOUND_MS;
/// Import the machine preparation and log-follow bounds,
/// which the gate and checks calls run under before and beside their action.
/// What:
///     `PREPARE_TIMEOUT_MS` bounds the machine preparation script and
///     `FOLLOW_FINISH_MARGIN_MS` is how much longer the log follower waits past an action's timeout.
/// Why:
///     both are existing bounds of a rented gate or checks call,
///     so the provider's deletion time must cover them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLLOW_FINISH_MARGIN_MS, PREPARE_TIMEOUT_MS } from './remote_machine_steps.rs';
/// ```
use crate::remote_machine_steps::{
    FOLLOW_FINISH_MARGIN_MS,
    PREPARE_TIMEOUT_MS,
};
/// Import the gate preparation and action timeouts,
/// which bound the gate scratch preparation,
/// the whole gate and the checks script.
/// What:
///     `GATE_PREPARE_TIMEOUT_MS` bounds the gate pieces preparation,
///     `CHECKS_ACTION_TIMEOUT_MS` bounds the checks-only script and
///     `GATE_ACTION_TIMEOUT_MS` bounds the whole-gate script.
/// Why:
///     each one is a deadline the rented gate or checks call already runs under,
///     so the Google Cloud deletion time sums them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECKS_ACTION_TIMEOUT_MS, GATE_ACTION_TIMEOUT_MS, GATE_PREPARE_TIMEOUT_MS } from './remote_verdict_script_constants.rs';
/// ```
use crate::remote_verdict_script_constants::{
    CHECKS_ACTION_TIMEOUT_MS,
    GATE_ACTION_TIMEOUT_MS,
    GATE_PREPARE_TIMEOUT_MS,
};


/// What:
///  `RENTED_GATE_DEFAULT_OVH_FLAVOR` is the catalogue flavor used when neither the call nor environment names one.
/// Why:
///  OVHcloud's `c3-16-flex` is the size the gate's work needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_DEFAULT_OVH_FLAVOR = 'c3-16-flex';
/// ```
pub const RENTED_GATE_DEFAULT_OVH_FLAVOR: &str = "c3-16-flex";
/// What:
///  `RENTED_GATE_VCPUS` is eight vCPUs requested on backends that take direct floors.
/// Why:
///  The suite was measured to finish in the time the size was chosen for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_VCPUS = 8;
/// ```
pub const RENTED_GATE_VCPUS: u32 = 8;
/// What:
///  `RENTED_GATE_BEAM_VCPUS` is four vCPUs so more runs fit under Beam's concurrent limit.
/// Why:
///  The owner chose smaller Beam machines while keeping sixteen GiB of memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_BEAM_VCPUS = 4;
/// ```
pub const RENTED_GATE_BEAM_VCPUS: u32 = 4;
/// What:
///  `RENTED_GATE_GCLOUD_VCPUS` is eight vCPUs for Google Cloud and the virtual provider.
/// Why:
///  Google allows 32 processors at once under `CPUS_ALL_REGIONS` (read on 2026-12-23),
///  where Beam allows 30,
///  so Google Cloud takes the gate's full eight and has its own constant rather than Beam's four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_GCLOUD_VCPUS = 8;
/// ```
pub const RENTED_GATE_GCLOUD_VCPUS: u32 = 8;
/// What:
///  `RENTED_GATE_MEMORY_GIB` is sixteen GiB requested for a machine of every backend but Google Cloud.
/// Why:
///  The highest gate memory measured in use was 8,952 MiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_MEMORY_GIB = 16;
/// ```
pub const RENTED_GATE_MEMORY_GIB: u32 = 16;
/// What:
///  `RENTED_GATE_GCLOUD_MEMORY_GIB` is thirty-two GiB for Google Cloud and the virtual provider.
/// Why:
///  A gate that builds with eight processors ran out of sixteen GiB:
///  on 2026-12-23 the machine had 15,813 MiB in use when the kernel ended a build script with signal 9.
///  Thirty-two is what Google's own machines with eight vCPUs bring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_GCLOUD_MEMORY_GIB = 32;
/// ```
pub const RENTED_GATE_GCLOUD_MEMORY_GIB: u32 = 32;

/// What:
///  `gate_machine_vcpus_of` returns the vCPU floor for a backend kind.
/// Why:
///  Beam asks four;
///  Google Cloud,
///  the virtual provider,
///  libvirt and OVHcloud ask eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineVcpusOf({ backend }) {
///   if (backend.kind === 'beam') return RENTED_GATE_BEAM_VCPUS;
///   if (backend.kind === 'gcloud' || backend.kind === 'local-beam-gcloud') return RENTED_GATE_GCLOUD_VCPUS;
///   return RENTED_GATE_VCPUS;
/// }
/// ```
pub fn gate_machine_vcpus_of(backend: GuestBackendKind) -> u32 {
    return match backend {
        GuestBackendKind::Beam => RENTED_GATE_BEAM_VCPUS,
        GuestBackendKind::Gcloud | GuestBackendKind::LocalBeamGcloud => RENTED_GATE_GCLOUD_VCPUS,
        GuestBackendKind::Libvirt | GuestBackendKind::Ovh => RENTED_GATE_VCPUS,
    };
}

/// What:
///  `gate_machine_memory_gib_of` returns the memory floor in GiB for a backend kind.
/// Why:
///  Google Cloud and the virtual provider ask thirty-two,
///  because their eight processors build at once;
///  the others ask sixteen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineMemoryGibOf({ backend }) {
///   if (backend.kind === 'gcloud' || backend.kind === 'local-beam-gcloud') return RENTED_GATE_GCLOUD_MEMORY_GIB;
///   return RENTED_GATE_MEMORY_GIB;
/// }
/// ```
pub fn gate_machine_memory_gib_of(backend: GuestBackendKind) -> u32 {
    return match backend {
        GuestBackendKind::Gcloud | GuestBackendKind::LocalBeamGcloud => {
            RENTED_GATE_GCLOUD_MEMORY_GIB
        }
        GuestBackendKind::Beam | GuestBackendKind::Libvirt | GuestBackendKind::Ovh => {
            RENTED_GATE_MEMORY_GIB
        }
    };
}

/// What:
///  `gate_machine_size_words` returns the size flags the guest recipe forwards to `mvm create`.
/// Why:
///  OVHcloud takes its size through the environment,
///  so it receives no words;
///  every other backend receives `--vcpus` and `--memory`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineSizeWords({ backend }) {
///   if (backend.kind === 'ovh') return [];
///   return ['--vcpus', String(gateMachineVcpusOf({ backend })), '--memory', String(gateMachineMemoryGibOf({ backend }))];
/// }
/// ```
pub fn gate_machine_size_words(backend: GuestBackendKind) -> Vec<String> {
    return match backend {
        GuestBackendKind::Ovh => Vec::new(),
        _other => {
            let vcpus: u32 = gate_machine_vcpus_of(backend);
            vec![
                "--vcpus".to_string(),
                vcpus.to_string(),
                "--memory".to_string(),
                gate_machine_memory_gib_of(backend).to_string(),
            ]
        }
    };
}

/// What:
///  `GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS` is the sum of every bound a rented gate or checks call's steps already have.
/// Why:
///  Google Cloud counts `--max-run-duration` from when the machine enters `RUNNING`,
///  so the machine must outlive both preparation phases,
///  the checks and gate action bounds,
///  the caller's checks deadline,
///  following the log and destroying the machine;
///  every term is an existing constant rather than a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS = PREPARE_TIMEOUT_MS + GATE_PREPARE_TIMEOUT_MS + CHECKS_ACTION_TIMEOUT_MS + GATE_ACTION_TIMEOUT_MS + FOLLOW_FINISH_MARGIN_MS + UNREADABLE_LOG_BOUND_MS + RECIPE_STEP_TIMEOUT_MS;
/// ```
pub const GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS: i64 = PREPARE_TIMEOUT_MS
    + GATE_PREPARE_TIMEOUT_MS
    + CHECKS_ACTION_TIMEOUT_MS
    + GATE_ACTION_TIMEOUT_MS
    + FOLLOW_FINISH_MARGIN_MS
    + UNREADABLE_LOG_BOUND_MS
    + RECIPE_STEP_TIMEOUT_MS;
/// What:
///  `GCLOUD_MAX_DELETE_AFTER_SECONDS` is the longest run time Google Cloud Compute Engine accepts,
///  120 days in seconds.
/// Why:
///  `package/mvm/cli/README.md` records Google's run-time limits as 30 seconds to 120 days,
///  so a huge caller deadline still asks for an accepted duration instead of refusing a call someone could make before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_MAX_DELETE_AFTER_SECONDS = 120 * 24 * 60 * 60;
/// ```
pub const GCLOUD_MAX_DELETE_AFTER_SECONDS: u64 = 120 * 24 * 60 * 60;

/// What:
///  `gate_machine_delete_after_seconds_of` derives one Google Cloud machine's deletion time in whole seconds.
/// Why:
///  a gate or checks call sets it from the step bounds plus its checks deadline,
///  and a kept machine also reserves one following call because a later create does not extend its life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateMachineDeleteAfterSecondsOf({ checksDeadlineSeconds, keepMachine }) {
///   const current = GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS + checksDeadlineSeconds * 1000;
///   const total = keepMachine
///     ? current + GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS + Math.max(checksDeadlineSeconds, DEFAULT_CHECKS_DEADLINE_SECONDS) * 1000
///     : current;
///   if (!Number.isFinite(total) || total >= GCLOUD_MAX_DELETE_AFTER_SECONDS * 1000) return GCLOUD_MAX_DELETE_AFTER_SECONDS;
///   return Math.ceil(total / 1000);
/// }
/// ```
pub fn gate_machine_delete_after_seconds_of(
    checks_deadline_seconds: f64,
    keep_machine: bool,
) -> u64 {
    // What: `current_milliseconds` is the step-bound sum plus this call's checks deadline in milliseconds.
    // Why:  the machine must live through this call's own steps and its checks deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS + checksDeadlineSeconds * 1000;
    // ```
    let current_milliseconds: f64 = GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS as f64
        + checks_deadline_seconds * 1_000.0;
    // What: `total_milliseconds` adds a following call's bounds when the machine is kept.
    // Why:  a next call reuses the listed machine and cannot extend the creation time,
    //  so the next call must also be covered; it may name the default deadline when this one named a shorter one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = keepMachine ? current + GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS + Math.max(checksDeadlineSeconds, DEFAULT_CHECKS_DEADLINE_SECONDS) * 1000 : current;
    // ```
    let total_milliseconds: f64 = if keep_machine {
        let following_deadline_seconds: f64 = checks_deadline_seconds.max(
            DEFAULT_CHECKS_DEADLINE_SECONDS as f64,
        );
        current_milliseconds
            + GATE_DELETE_AFTER_STEP_BOUNDS_MILLISECONDS as f64
            + following_deadline_seconds * 1_000.0
    } else {
        current_milliseconds
    };
    // What: `max_milliseconds` is the provider's own 120-day limit expressed in milliseconds.
    // Why:  Google Cloud refuses a longer run-time limit, and a person can pass a huge checks deadline today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxMilliseconds = GCLOUD_MAX_DELETE_AFTER_SECONDS * 1000;
    // ```
    let max_milliseconds: f64 = (GCLOUD_MAX_DELETE_AFTER_SECONDS as f64) * 1_000.0;
    // What: `return GCLOUD_MAX_DELETE_AFTER_SECONDS` caps a non-finite or too-long total at Google's longest accepted time.
    // Why:  a huge deadline must still create a machine, as it did before the deletion option was passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isFinite(total) || total >= maxMilliseconds) return GCLOUD_MAX_DELETE_AFTER_SECONDS;
    // ```
    if !total_milliseconds.is_finite() || total_milliseconds >= max_milliseconds {
        return GCLOUD_MAX_DELETE_AFTER_SECONDS;
    }
    // What: `(total_milliseconds / 1_000.0).ceil()` turns milliseconds into whole seconds rounded up.
    // Why:  rounding up keeps the machine alive through the full bound rather than deleting it early.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.ceil(total / 1000);
    // ```
    return (total_milliseconds / 1_000.0).ceil() as u64;
}

/// What:
///  `gate_machine_delete_after_words` returns the `--delete-after` words for a backend's create step.
/// Why:
///  only Google Cloud's provider has `--max-run-duration` with the delete termination action;
///  the virtual provider refuses the option in `mvm` and every other backend keeps the words it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateMachineDeleteAfterWords({ backend, checksDeadlineSeconds, keepMachine }) {
///   if (backend.kind !== 'gcloud') return [];
///   return ['--delete-after', `${gateMachineDeleteAfterSecondsOf({ checksDeadlineSeconds, keepMachine })}s`];
/// }
/// ```
pub fn gate_machine_delete_after_words(
    backend: GuestBackendKind,
    checks_deadline_seconds: f64,
    keep_machine: bool,
) -> Vec<String> {
    if backend != GuestBackendKind::Gcloud {
        return Vec::new();
    }
    let seconds: u64 = gate_machine_delete_after_seconds_of(
        checks_deadline_seconds,
        keep_machine,
    );
    return vec![
        "--delete-after".to_string(),
        format!("{seconds}s"),
    ];
}

/// What:
///  `ovh_flavor_in_effect` chooses the flavor the call sets in `MVM_OVH_FLAVOR`.
/// Why:
///  The call's `--flavor` overrides the inherited environment,
///  which overrides the default;
///  empty environment text names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ovhFlavorInEffect({ environmentFlavor, flavor }) {
///   if (flavor !== undefined) return flavor;
///   if (environmentFlavor !== undefined && environmentFlavor !== '') return environmentFlavor;
///   return RENTED_GATE_DEFAULT_OVH_FLAVOR;
/// }
/// ```
pub fn ovh_flavor_in_effect(
    flavor: Option<&str>,
    environment_flavor: Option<&str>,
) -> String {
    if let Some(chosen) = flavor {
        return chosen.to_string();
    }
    if let Some(inherited) = environment_flavor
        && !inherited.is_empty()
    {
        return inherited.to_string();
    }
    return RENTED_GATE_DEFAULT_OVH_FLAVOR.to_string();
}

/// What:
///  `GateFlavorVerdict` is either an allowed flavor word or the sentence saying what to type instead.
/// Why:
///  The gate call refuses `--flavor` on a backend with no named sizes before any provider is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateFlavorVerdict = { kind: 'allowed' } | { kind: 'refused'; problem: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateFlavorVerdict {
    /// What:
    ///  `Allowed` marks an absent flavor or any flavor on OVHcloud.
    /// Why:
    ///  OVHcloud reads a catalogue flavor and another backend with no flavor asks for its floors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'allowed' };
    /// ```
    Allowed,
    /// What:
    ///  `Refused` carries the refusal sentence for another backend.
    /// Why:
    ///  The sentence names the exact `launcher exec` command a person types instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'refused'; problem: string };
    /// ```
    Refused {
        /// What:
        ///  `problem: String` is the exact refusal sentence.
        /// Why:
        ///  The command writes it to standard error and fixtures compare it.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly problem: string;
        /// ```
        problem: String,
    },
}

/// What:
///  `gate_flavor_verdict` allows an absent flavor or OVHcloud and refuses a named size elsewhere.
/// Why:
///  Beam,
///  Google Cloud,
///  the virtual provider and libvirt take vCPU and memory floors directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateFlavorVerdict({ backend, flavor }) {
///   if (flavor === undefined || backend.kind === 'ovh') return { kind: 'allowed' };
///   return { kind: 'refused', problem: `--flavor names a size in a provider's catalogue, and backend '${backend.kind}' has no catalogue of named sizes: drop --flavor, so this gate asks for ${gateMachineVcpusOf({ backend })} vCPUs and ${gateMachineMemoryGibOf({ backend })} GiB of memory, the size its work needs; to see what a create would ask for, type: launcher exec -- mvm --backend ${backend.kind} sizes --vcpus ${gateMachineVcpusOf({ backend })} --memory ${gateMachineMemoryGibOf({ backend })}` };
/// }
/// ```
pub fn gate_flavor_verdict(
    backend: GuestBackendKind,
    flavor: Option<&str>,
) -> GateFlavorVerdict {
    if flavor.is_none() || backend == GuestBackendKind::Ovh {
        return GateFlavorVerdict::Allowed;
    }
    let vcpus: u32 = gate_machine_vcpus_of(backend);
    let memory_gib: u32 = gate_machine_memory_gib_of(backend);
    let kind: &str = backend.as_str();
    return GateFlavorVerdict::Refused {
        problem: format!(
            "--flavor names a size in a provider's catalogue, and backend '{kind}' has no catalogue of named sizes: drop --flavor, so this gate asks for {vcpus} vCPUs and {memory_gib} GiB of memory, the size its work needs; to see what a create would ask for, type: launcher exec -- mvm --backend {kind} sizes --vcpus {vcpus} --memory {memory_gib}"
        ),
    };
}

/// What:
///  `gate_machine_size_line_of` returns the size phrase the gate call prints.
/// Why:
///  OVHcloud prints its flavor and every other backend prints its vCPU and GiB floors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineSizeLineOf({ backend, ovhFlavor }) {
///   if (backend.kind === 'ovh') return ovhFlavor;
///   return `${gateMachineVcpusOf({ backend })} vCPUs and ${gateMachineMemoryGibOf({ backend })} GiB`;
/// }
/// ```
pub fn gate_machine_size_line_of(
    backend: GuestBackendKind,
    ovh_flavor: &str,
) -> String {
    if backend == GuestBackendKind::Ovh {
        return ovh_flavor.to_string();
    }
    let vcpus: u32 = gate_machine_vcpus_of(backend);
    let memory_gib: u32 = gate_machine_memory_gib_of(backend);
    return format!("{vcpus} vCPUs and {memory_gib} GiB");
}
