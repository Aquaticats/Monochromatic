//! What:
//!  The production naming adapter from the sibling identity module to the gate
//!  container naming hook.
//! Why:
//!  The container runner asks its naming hook for run IDs,
//!  identities,
//!  identity arguments and printed lines,
//!  while the sibling identity module owns the one wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as identity from './native-gate-container-identity.ts';
//! ```

/// Import the trait this adapter implements.
///
/// What:
///  `GateChildContainerNaming` is the typed integration point used by the runner
///  and the ID file reader;
///  its sibling the sibling identity functions are the concrete behavior.
/// Why:
///  Tests and production both pass a naming hook into the container runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The gateContainerIdentity functions above implement this hook.
/// ```
use crate::gate_child_naming_hook::GateChildContainerNaming;
/// Import the child identity and role types.
///
/// What:
///  `GateChildContainerIdentity` holds the role,
///  name and label;
///  `GateChildContainerRole` spells suite or Clippy;
///  their siblings are the identity module's own records.
/// Why:
///  The trait works in child runner types and converts at the adapter boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateContainerIdentity, GateContainerRole } from './native-gate-container-identity.ts';
/// ```
use crate::gate_child_types::{
    GateChildContainerIdentity,
    GateChildContainerRole,
};
/// Import the sibling identity module functions.
///
/// What:
///  `image_retention_gate_identity` owns run IDs,
///  container names and labels and printed lines;
///  its sibling `gate_child_naming_hook` holds the trait this module implements.
/// Why:
///  The adapter must call existing naming logic instead of duplicating its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRunIdOf, gateContainerIdentityOf, gateContainerArgumentsOf,
///   gateContainerLineOf, gateContainerIdLineOf, gateContainerNotCreatedLineOf,
///   gateContainerNoIdLineOf } from './native-gate-container-identity.ts';
/// ```
use crate::image_retention_gate_identity as identity;

/// Convert one child role into the sibling identity role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role; // both unions spell 'suite' or 'clippy'
/// ```
fn identity_role(role: GateChildContainerRole) -> identity::GateContainerRole {
    return match role {
        GateChildContainerRole::Suite => identity::GateContainerRole::Suite,
        GateChildContainerRole::Clippy => identity::GateContainerRole::Clippy,
    };
}

/// Build the sibling identity record from one child identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { role: identityRoleOf(identity.role), name: identity.name, label: identity.label };
/// ```
fn sibling_identity(
    identity_value: &GateChildContainerIdentity
) -> identity::GateContainerIdentity {
    return identity::GateContainerIdentity {
        role: identity_role(identity_value.role),
        name: identity_value.name.clone(),
        label: identity_value.label.clone(),
    };
}

/// The production naming adapter from the sibling identity module to the child hook.
///
/// What:
///  `GateLivePairNaming` is a zero-sized implementation of
///  `GateChildContainerNaming`;
///  its sibling a test fixture would hard-code fixture lines instead of real rules.
/// Why:
///  The container runner asks the hook for names and lines while the sibling identity
///  module owns the one wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateLivePairNaming = { runIdOf: gateRunIdOf, identityOf: gateContainerIdentityOf, ... };
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct GateLivePairNaming;

/// Delegate every naming operation to the sibling identity module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Each method calls the matching native-gate-container-identity.ts function.
/// ```
impl GateChildContainerNaming for GateLivePairNaming {
    /// Answer the run ID from the evidence directory's base name.
    fn run_id_of(
        &self,
        evidence_directory: &str,
    ) -> String {
        return identity::gate_run_id_of(evidence_directory);
    }

    /// Build the child identity for one run and role.
    fn identity_of(
        &self,
        run_id: &str,
        role: GateChildContainerRole,
    ) -> GateChildContainerIdentity {
        let built = identity::gate_container_identity_of(run_id, identity_role(role));
        return GateChildContainerIdentity {
            role,
            name: built.name,
            label: built.label,
        };
    }

    /// Build the Podman identity options from the sibling function.
    fn container_arguments(
        &self,
        identity_value: &GateChildContainerIdentity,
    ) -> Vec<String> {
        return identity::gate_container_arguments_of(&sibling_identity(identity_value));
    }

    /// Build the line printed before a container starts.
    fn container_line(
        &self,
        identity_value: &GateChildContainerIdentity,
        cid_file: &str,
    ) -> String {
        return identity::gate_container_line_of(&sibling_identity(identity_value), cid_file);
    }

    /// Build the line printed once the client reports an ID.
    fn id_line(
        &self,
        identity_value: &GateChildContainerIdentity,
        id: &str,
    ) -> String {
        return identity::gate_container_id_line_of(&sibling_identity(identity_value), id);
    }

    /// Build the line printed when the client ended before writing an ID.
    fn not_created_line(
        &self,
        identity_value: &GateChildContainerIdentity,
        cid_file: &str,
    ) -> String {
        return identity::gate_container_not_created_line_of(
            &sibling_identity(identity_value),
            cid_file,
        );
    }

    /// Build the line printed when no ID arrived before the wait bound.
    fn no_id_line(
        &self,
        identity_value: &GateChildContainerIdentity,
        cid_file: &str,
        waited_milliseconds: u64,
    ) -> String {
        return identity::gate_container_no_id_line_of(
            &sibling_identity(identity_value),
            cid_file,
            waited_milliseconds,
        );
    }
}
