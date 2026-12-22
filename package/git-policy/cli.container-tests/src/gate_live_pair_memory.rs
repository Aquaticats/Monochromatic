//! What:
//!  The production memory meter adapter from the sibling measurement module to the
//!  gate container memory hook.
//! Why:
//!  The container runner starts and stops one memory watch for each reported ID,
//!  while the sibling measurement module owns the cgroup reader and kill wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { watchContainerMemory, containerMemoryKilledLine } from './native-gate-container-memory.ts';
//! ```

/// Import the input/output result used when stopping a watch.
///
/// What:
///  `io::Result` carries an operating-system read error from the watch thread;
///  its sibling `Option` would lose why a read failed.
/// Why:
///  The container runner stops the watch and reports a read error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await watch.stop(); } catch (error) { ... }
/// ```
use std::io;
/// Import the watch duration type.
///
/// What:
///  `Duration` holds the poll interval in milliseconds;
///  its sibling `u64` would pass a bare number to the sibling watch API.
/// Why:
///  The sibling watch takes a `Duration` poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // milliseconds as a number
/// ```
use std::time::Duration;

/// Import the container memory hook traits.
///
/// What:
///  `GateChildMemoryMeter` starts one watch and
///  `GateChildMemoryWatch` stops it and answers a kill line;
///  their siblings are the concrete measurement types below.
/// Why:
///  This module adapts those hooks to the sibling measurement module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ContainerMemoryWatch and watchMemory callback types
/// ```
use crate::gate_child_memory_hook::{
    GateChildMemoryMeter,
    GateChildMemoryWatch,
};
/// Import the child container role type.
///
/// What:
///  `GateChildContainerRole` names suite or Clippy on the runner side;
///  its sibling `GateContainerRole` names the same roles in measurement.
/// Why:
///  The kill line needs the measurement role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateContainerRole } from './native-gate-container-identity.ts';
/// ```
use crate::gate_child_types::GateChildContainerRole;
/// Import the sibling memory watch and kill line helpers.
///
/// What:
///  `watch_container_memory` starts the cgroup watch,
///  `container_memory_killed_line` formats a kill,
///  `MemoryKillLine` distinguishes no kill from a line,
///  `ContainerMemoryWatch` owns the thread and
///  `GATE_MEMORY_POLL_MILLISECONDS` is the interval;
///  their siblings are the lower-level cgroup reader and counter types.
/// Why:
///  The adapter reuses the measured poll interval and kill wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchContainerMemory, containerMemoryKilledLine, NO_MEMORY_KILL,
///   gateMemoryPollMilliseconds } from './native-gate-container-memory.ts';
/// ```
use crate::gate_measurements_memory::{
    ContainerMemoryWatch,
    GATE_MEMORY_POLL_MILLISECONDS,
    MemoryKillLine,
    container_memory_killed_line,
    watch_container_memory,
};
/// Import the measurement role type.
///
/// What:
///  `GateContainerRole` labels suite or Clippy for memory functions;
///  its sibling `GateChildContainerRole` lives on the runner types.
/// Why:
///  The adapter maps one role type to the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // both unions spell 'suite' or 'clippy'
/// ```
use crate::gate_measurements_types::GateContainerRole as MeasurementRole;

/// Convert one child role into the measurement role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role; // 'suite' or 'clippy'
/// ```
fn measurement_role(role: GateChildContainerRole) -> MeasurementRole {
    return match role {
        GateChildContainerRole::Suite => MeasurementRole::Suite,
        GateChildContainerRole::Clippy => MeasurementRole::Clippy,
    };
}

/// One production watch implementing the child memory watch hook.
///
/// What:
///  `GateLivePairMemoryWatch` owns a sibling `ContainerMemoryWatch`;
///  its sibling a second cgroup reader would duplicate measurement code.
/// Why:
///  The container runner stops the watch and asks for a kill line the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = watchContainerMemory({ containerId });
/// ```
struct GateLivePairMemoryWatch {
    /// The sibling watch reading the container's own cgroup.
    watch: ContainerMemoryWatch,
}

/// Delegate stop and kill-line wording to the sibling measurement module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // watch.stop(); containerMemoryKilledLine({ role, sample: watch.lastRead() });
/// ```
impl GateChildMemoryWatch for GateLivePairMemoryWatch {
    /// Stop the sibling watch and answer its read result.
    fn stop(&self) -> io::Result<()> {
        return self.watch.stop();
    }

    /// Answer a kill sentence only when the last reading counted a memory kill.
    fn killed_line(
        &self,
        role: GateChildContainerRole,
    ) -> Option<String> {
        let reading = self.watch.last_read();
        return match container_memory_killed_line(measurement_role(role), &reading) {
            MemoryKillLine::NoKill => None,
            MemoryKillLine::Line(line) => Some(line),
        };
    }
}

/// The production memory meter built on the sibling cgroup watch.
///
/// What:
///  `GateLivePairMemoryMeter` is a zero-sized implementation of
///  `GateChildMemoryMeter`;
///  its sibling a no-op meter would hide memory kills in production.
/// Why:
///  The container runner needs one typed provider that starts the real watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watchMemory = ({ containerId }) => watchContainerMemory({ containerId });
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct GateLivePairMemoryMeter;

/// Start one real container memory watch through the sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchContainerMemory({ containerId });
/// ```
impl GateChildMemoryMeter for GateLivePairMemoryMeter {
    /// Start the sibling watch at the recorded poll interval.
    fn watch(
        &self,
        container_id: &str,
    ) -> Box<dyn GateChildMemoryWatch> {
        let started = watch_container_memory(
            container_id,
            None,
            None,
            Duration::from_millis(GATE_MEMORY_POLL_MILLISECONDS),
        );
        return Box::new(GateLivePairMemoryWatch {
            watch: started,
        });
    }
}

/// Sidecar tests for the production live-pair memory watch's kill line.
#[cfg(test)]
#[path = "gate_live_pair_memory_tests.rs"]
mod tests;
