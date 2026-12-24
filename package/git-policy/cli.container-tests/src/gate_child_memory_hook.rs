//! What:
//!  The typed integration point through which the gate container runner watches one
//!  container's memory accounting and asks what a memory kill says.
//! Why:
//!  Memory measurement is a concurrent module of the port;
//!  this group starts and stops the watch and prints its line without copying the cgroup reader or its wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! watchMemory({ containerId });
//! memory.stop();
//! containerMemoryKilledLine({ role, sample: memory.lastRead() });
//! ```

/// Import the role record the kill line names.
use crate::gate_child_types::GateChildContainerRole;
/// Import the input/output error type of a refused stop.
use std::io;

/// One running container's memory watch as the runner holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ContainerMemoryWatch { lastRead(): ContainerMemoryRead; stop(): Promise<void> }
/// ```
pub trait GateChildMemoryWatch {
    /// Stop the watch and answer any read error it met.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await memory.stop();
    /// ```
    fn stop(&self) -> io::Result<()>;

    /// The sentence naming a kill inside the container's bound,
    /// or nothing when no such kill was counted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const killed = containerMemoryKilledLine({ role, sample: memory.lastRead() });
    /// ```
    fn killed_line(
        &self,
        role: GateChildContainerRole,
    ) -> Option<String>;
}

/// The provider that starts one container's memory watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = watchContainerMemory({ containerId });
/// ```
pub trait GateChildMemoryMeter {
    /// Start watching the container's own memory accounting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchContainerMemory({ containerId });
    /// ```
    fn watch(
        &self,
        container_id: &str,
    ) -> Box<dyn GateChildMemoryWatch>;
}
