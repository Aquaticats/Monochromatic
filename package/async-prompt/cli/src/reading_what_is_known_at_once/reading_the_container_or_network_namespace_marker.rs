//! What:
//! Chooses the one container or network-namespace marker the design names.
//! Why:
//! Starship has two separate modules,
//! `container` and `netns`.
//! The plan asks for one marker,
//! so this piece reports the container
//! when Starship detects one,
//! and otherwise the network namespace.
//! That priority is the narrowest choice the design leaves open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ContainerOrNetworkNamespaceMarker =
//!   | { kind: 'container'; name: string }
//!   | { kind: 'network-namespace'; name: string };
//! function readContainerOrNetworkNamespaceMarker(machine: MachineThePromptRunsOn):
//!   | ContainerOrNetworkNamespaceMarker
//!   | undefined;
//! ```

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root the two readers use.
/// Why:
/// Both marker readers take the same machine view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the container-name reader.
/// What:
/// `read_container_name` returns Starship's container marker name when one exists.
/// Why:
/// The combined marker tries the container side first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readContainerName } from './reading_the_container_name.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_container_name::read_container_name;

/// Import the network-namespace reader.
/// What:
/// `read_network_namespace_name` returns the named network namespace when one matches.
/// Why:
/// The combined marker falls back to this side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readNetworkNamespaceName } from './reading_the_network_namespace_name.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_network_namespace_name::read_network_namespace_name;

/// What:
/// Which of the two Starship marker modules produced a name.
/// Why:
/// The prompt may draw the container and network-namespace markers differently,
/// and the name alone would hide which marker it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkerKind = 'container' | 'network-namespace';
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContainerOrNetworkNamespaceMarker {
    /// A container name from Starship's container module.
    Container(
        /// The container name Starship detects.
        String,
    ),
    /// A network namespace name from Starship's netns module.
    NetworkNamespace(
        /// The network namespace name Starship detects.
        String,
    ),
}

/// What:
/// Reads the container marker,
/// or the network-namespace marker when no container exists.
/// Why:
/// The design names one marker for either condition,
/// and Starship's container module is checked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContainerOrNetworkNamespaceMarker(machine: MachineThePromptRunsOn) {
///   const container = readContainerName(machine);
///   if (container !== undefined) return { kind: 'container', name: container };
///   const netns = readNetworkNamespaceName(machine);
///   if (netns !== undefined) return { kind: 'network-namespace', name: netns };
///   return undefined;
/// }
/// ```
pub fn read_container_or_network_namespace_marker(
    machine: &MachineThePromptRunsOn,
) -> Option<ContainerOrNetworkNamespaceMarker> {
    // What:
    // The container reader runs first and answers an owned name when a marker exists.
    // Why:
    // The plan names one marker, so a container wins over a network namespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const container = readContainerName(machine);
    // ```
    let container: Option<String> = read_container_name(machine);
    // `if let` returns early when a container name was found.
    if let Some(name) = container {
        // What:
        // `Container(name)` wraps the name in the container variant of the enum.
        // Why:
        // The caller can tell which Starship module detected it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'container', name };
        // ```
        return Some(ContainerOrNetworkNamespaceMarker::Container(name));
    }
    // The network-namespace reader runs only when no container was found.
    let namespace: Option<String> = read_network_namespace_name(machine);
    // `if let` wraps the present network namespace name.
    if let Some(name) = namespace {
        // What:
        // `NetworkNamespace(name)` wraps the name in the namespace variant.
        // Why:
        // The caller can tell which Starship module detected it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'network-namespace', name };
        // ```
        return Some(ContainerOrNetworkNamespaceMarker::NetworkNamespace(name));
    }
    // What: `None` means neither Starship marker module found anything.
    // Why: The prompt shows no container or namespace marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
