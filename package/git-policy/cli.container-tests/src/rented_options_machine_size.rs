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
