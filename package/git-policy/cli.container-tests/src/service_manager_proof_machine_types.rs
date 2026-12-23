//! What:
//!  Typed records the proof commands share:
//!  one machine,
//!  one kept machine,
//!  the injected container identity and one trimmed command answer.
//! Why:
//!  The TypeScript types `Machine` and `RunAnswer` and the container name derivation are read by every proof step;
//!  keeping them free of execution lets the machine and context modules use them without a loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Machine = { readonly container: string; readonly units: number };
//! ```

/// What:
///  `PathBuf` is an owned growable filesystem path.
///  Its sibling `Path` is borrowed and could not be kept in the record after the call that built it returns.
/// Why:
///  a kept machine remembers its machine identity file until the proof removes the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityPath = join(scratchBase, 'machine-id');
/// ```
use std::path::PathBuf;

/// What:
///  `Machine` names one disposable proof container and the unit count it holds.
/// Why:
///  Every `podman exec`,
///  `podman cp` and `podman rm` names the container,
///  and reports print the unit count the fixture loaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Machine {
    /// The container's name,
    /// which every command of its proof names.
    pub container: String,
    /// How many transient units the machine was asked to hold.
    pub units: f64,
}

/// What:
///  `KeptMachine` records one started container and its machine identity file
///  until the proof removes both.
/// Why:
///  A failed proof still removes every container it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptMachine = { readonly machine: Machine; readonly identity: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct KeptMachine {
    /// The started machine this run still owns.
    pub machine: Machine,
    /// The host file bind-mounted as the container's `/etc/machine-id`.
    pub identity: PathBuf,
}

/// What:
///  `ContainerIdentity` carries the process and clock readings that name a container.
/// Why:
///  The TypeScript builds the name from `process.pid` and `Date.now()`;
///  tests inject both so every captured command is deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerIdentity = { readonly pid: number; readonly epochSeconds: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContainerIdentity {
    /// The process id inserted into the container name.
    pub pid: u32,
    /// The whole seconds since the Unix epoch inserted into the name.
    pub epoch_seconds: u64,
}

/// What:
///  `container_name_of` reproduces the fixture's container name from its two readings.
/// Why:
///  The captured commands normalize the volatile name to `<container>` while
///  the real proof keeps this unique name per run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `gpc-reload-proof-${String(process.pid)}-${String(Math.trunc(Date.now() / millisecondsPerSecond))}`;
/// ```
pub fn container_name_of(identity: ContainerIdentity) -> String {
    return format!(
        "gpc-reload-proof-{}-{}",
        identity.pid, identity.epoch_seconds
    );
}

/// What:
///  `RunAnswer` is the trimmed standard output and numeric status of one captured command.
/// Why:
///  Several proof helpers read only these two fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunAnswer = { readonly status: number; readonly stdout: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunAnswer {
    /// The command's exit status,
    /// with a missing status read as one.
    pub status: i32,
    /// The command's standard output with JavaScript whitespace trimmed.
    pub stdout: String,
}
