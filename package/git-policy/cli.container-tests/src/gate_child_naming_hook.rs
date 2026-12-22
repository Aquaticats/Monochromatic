//! What:
//!  The typed integration point through which the gate container runner asks for
//!  a run id,
//!  a container identity,
//!  its podman arguments and the printed lines that name it.
//! Why:
//!  Naming is a concurrent module of the port,
//!  and this group uses its values without copying its rules;
//!  the integration binds one naming provider into these hooks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { gateContainerArgumentsOf, gateContainerIdLineOf, gateContainerIdentityOf, gateContainerLineOf,
//!   gateContainerNoIdLineOf, gateContainerNotCreatedLineOf, gateRunIdOf } from './native-gate-container-identity.ts';
//! ```

/// Import the role and identity records the naming provider answers.
use crate::gate_child_types::{
    GateChildContainerIdentity,
    GateChildContainerRole,
};

/// The naming operations the container runner and ID file reader call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Naming {
///   runIdOf(evidenceDirectory: string): string;
///   identityOf(runId: string, role: GateContainerRole): GateContainerIdentity;
///   containerArguments(identity: GateContainerIdentity): string[];
///   containerLine(identity: GateContainerIdentity, cidFile: string): string;
///   idLine(identity: GateContainerIdentity, id: string): string;
///   notCreatedLine(identity: GateContainerIdentity, cidFile: string): string;
///   noIdLine(identity: GateContainerIdentity, cidFile: string, waitedMilliseconds: number): string;
/// }
/// ```
pub trait GateChildContainerNaming {
    /// The run id an evidence directory names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateRunIdOf({ evidenceDirectory });
    /// ```
    fn run_id_of(
        &self,
        evidence_directory: &str,
    ) -> String;

    /// The identity of one container of a run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateContainerIdentityOf({ runId, role });
    /// ```
    fn identity_of(
        &self,
        run_id: &str,
        role: GateChildContainerRole,
    ) -> GateChildContainerIdentity;

    /// The podman options that give a container its name and label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateContainerArgumentsOf({ identity });
    /// ```
    fn container_arguments(
        &self,
        identity: &GateChildContainerIdentity,
    ) -> Vec<String>;

    /// The line printed before a container's client starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateContainerLineOf({ identity, cidFile });
    /// ```
    fn container_line(
        &self,
        identity: &GateChildContainerIdentity,
        cid_file: &str,
    ) -> String;

    /// The line printed once the client writes the container's ID.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateContainerIdLineOf({ identity, id });
    /// ```
    fn id_line(
        &self,
        identity: &GateChildContainerIdentity,
        id: &str,
    ) -> String;

    /// The line printed when the client ended before writing an ID.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateContainerNotCreatedLineOf({ identity, cidFile });
    /// ```
    fn not_created_line(
        &self,
        identity: &GateChildContainerIdentity,
        cid_file: &str,
    ) -> String;

    /// The line printed when no ID arrived before the wait bound passed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateContainerNoIdLineOf({ identity, cidFile, waitedMilliseconds });
    /// ```
    fn no_id_line(
        &self,
        identity: &GateChildContainerIdentity,
        cid_file: &str,
        waited_milliseconds: u64,
    ) -> String;
}
