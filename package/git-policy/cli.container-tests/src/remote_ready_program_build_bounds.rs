//! The bounds of the two containers that build the gate's program on this computer,
//! and what a container ended by its memory bound leaves behind.

/// Import the gate's limits at a stated processor count.
///
/// What:
///     `gate_limits_for_cpus` answers the bounds of the gate's three kinds of container
///     for a number of processors.
/// Why:
///     This build takes the gate's image-build memory bound and process floor,
///     so it invents no bound of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLimitsForCpus } from './container_image_gate_limits.ts';
/// ```
use crate::container_image_gate_limits::gate_limits_for_cpus;
/// Import the record of memory,
/// processors and processes a container may use.
///
/// What:
///     `ContainerLimits` is the value the writers of Podman's limit words read.
/// Why:
///     The image build and the program build are bounded from one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerLimits } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

/// The processors the image build and the program build may use.
///
/// Measured on 2026-12-24 on the workstation (32 processors seen by the container,
/// a load average of 70 to 120),
/// cold builds of the program taken in turns with builds without bounds.
/// Without bounds:
/// 145 to 207 s,
/// memory peak 8.0 to 8.9 GB,
/// up to 387 processes.
/// With 8 processors:
/// 219 and 222 s,
/// 1.30 to 1.53 times the builds beside them,
/// and the kernel held the build back for its quota for about 65 s in all.
/// With 16 processors:
/// 158 and 266 s,
/// 0.76 to 1.29 times the builds beside them,
/// held back for at most 3 s,
/// so what remains is the computer's other load.
/// Memory peak at 16 was 6.5 GB,
/// with at most 236 processes,
/// and no memory or process bound was met.
/// The machine was ready after three to four minutes in the gates of those days.
/// The image build,
/// with no cached layer and 8 processors:
/// 0.47 GB and 11 processes,
/// with the bounds and without them.
pub(crate) const PROGRAM_BUILD_CPUS: u32 = 16;

/// The bounds of both containers of this build:
/// the gate's image-build memory and its process floor at `PROGRAM_BUILD_CPUS`.
/// A build one of them ends answers `ReadyProgram::NotBuilt`,
/// and the rented machine compiles the program itself.
///
/// No `--memory-swap` is passed,
/// as no container of the gate passes one,
/// so Podman allows as much swap as memory.
/// The measured peak leaves about a fifth of the memory free,
/// and swap is what lets this computer set aside the build's idle pages when its own memory runs short.
pub fn build_bounds() -> ContainerLimits {
    return gate_limits_for_cpus(PROGRAM_BUILD_CPUS).build_limits;
}

/// What a failed Podman command shows when the kernel killed it,
/// or a process in it,
/// for memory:
/// absent for every other failure.
///
/// The three signs were each produced on 2026-12-24 with a small memory bound.
/// The container's first process killed leaves status 137
/// (a `--timeout` that ran out leaves 255).
/// A compiler killed under cargo leaves status 101 and cargo's `signal: 9, SIGKILL`.
/// The command of an image build's step killed leaves status 1 and Podman's `container exited on killed`.
pub(crate) fn memory_kill_sign(
    status: i32,
    said: &str,
) -> Option<&'static str> {
    if status == 137 {
        return Some("its container was killed");
    }
    if said.contains("signal: 9, SIGKILL") {
        return Some("a compiler in it was killed");
    }
    if said.contains("container exited on killed") {
        return Some("a step of it was killed");
    }
    return None;
}
