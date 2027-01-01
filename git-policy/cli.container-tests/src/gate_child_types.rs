//! What:
//!  The shared typed records of the gate container runner,
//!  its ID file,
//!  its processes and the gate command runner.
//! Why:
//!  One role,
//!  identity,
//!  outcome and record shape is passed between the runner,
//!  the hooks and the manifest-facing records,
//!  so each stays a typed value instead of an anonymous map.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GateContainerRole = 'suite' | 'clippy';
//! type GateContainerIdentity = { role: GateContainerRole; name: string; label: string };
//! ```

/// Import serde's serializer for the ordered container record.
use serde::Serialize;

/// Which of one gate run's two containers a value belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerRole = 'suite' | 'clippy';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GateChildContainerRole {
    /// The suite container's role.
    Suite,
    /// Clippy's container role.
    Clippy,
}

/// Methods naming one role and its ID file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role === 'suite' ? 'suite' : 'clippy'
/// ```
impl GateChildContainerRole {
    /// The role's word as the TypeScript names and file names carry it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// role;
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            GateChildContainerRole::Suite => "suite",
            GateChildContainerRole::Clippy => "clippy",
        };
    }

    /// The file name one role's container writes its ID to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${role}.cid`;
    /// ```
    pub fn cid_file_name(self) -> String {
        return format!("{}.cid", self.as_str());
    }
}

/// What one container of a gate run is called and what label proves its run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerIdentity = { readonly role: GateContainerRole; readonly name: string; readonly label: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct GateChildContainerIdentity {
    /// The check this container runs.
    pub role: GateChildContainerRole,
    /// The `--name` podman assigns the container.
    pub name: String,
    /// The `--label` it carries.
    pub label: String,
}

/// One container of a gate run beside the file its client writes its ID to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRunContainer = { readonly identity: GateContainerIdentity; readonly cidFile: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateChildRunContainer {
    /// The role,
    /// name and label of the container.
    pub identity: GateChildContainerIdentity,
    /// The evidence file the client writes the container's ID to.
    pub cid_file: String,
}

/// One container as the run's manifest records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { role: GateContainerRole; name: string; label: string; cidFile: string; id?: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateChildContainerRecord {
    /// The check this record names.
    pub role: GateChildContainerRole,
    /// The container's assigned name.
    pub name: String,
    /// The label every container of the run carries.
    pub label: String,
    /// The evidence file holding the container's ID while it exists.
    pub cid_file: String,
    /// The container's ID when its client reported one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// What one container's client printed and how it exited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CommandOutcome { status?: number; signal?: string; stdout: string; stderr: string }
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GateChildProcessOutcome {
    /// Exit code when the process exited by itself.
    pub status: Option<i32>,
    /// Signal number when a signal ended the process.
    pub signal: Option<i32>,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
}
