//! What:
//! Starts programs with stand-ins or with real values.
//! Why:
//! A program that does not work together with the service still has to be usable,
//! and one with a real value has to be held to its sites.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `settings_for_programs.rs`
//! - `finding_a_program.rs`
//! - `names_in_packets.rs`
//! - `sockets_and_mounts_between_namespaces.rs`
//! - `limits_of_the_door.rs`
//! - `files_and_folders_of_a_container.rs`
//! - `a_site_at_the_door.rs`
//! - `a_request_at_the_door.rs`
//! - `answering_a_connection_at_the_door.rs`
//! - `answering_requests_from_the_helper_inside.rs`
//! - `what_a_helper_gives_up.rs`
//! - `a_process_in_the_containers_network.rs`
//! - `serving_connections_at_the_door.rs`
//! - `a_network_of_its_own.rs`
//! - `reaching_a_site_through_the_service.rs`
//! - `a_door_into_a_containers_network.rs`
//! - `leading_connections.rs`
//! - `running_to_the_end.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './settings_for_programs';
//! export * from './finding_a_program';
//! export * from './names_in_packets';
//! export * from './files_and_folders_of_a_container';
//! export * from './a_network_of_its_own';
//! export * from './reaching_a_site_through_the_service';
//! export * from './leading_connections';
//! export * from './running_to_the_end';
//! ```

/// The variables that lead programs to the service and make them trust it.
pub mod settings_for_programs;

/// Finds the file of a program that was typed by its name.
pub mod finding_a_program;

/// Answers questions for the address of a name.
pub mod names_in_packets;

/// Hands sockets over and mounts settings files between namespaces.
pub mod sockets_and_mounts_between_namespaces;

/// The limits of the door inside a container.
pub mod limits_of_the_door;

/// Checks the files and the certificates folder that a door hook uses.
pub mod files_and_folders_of_a_container;

/// Takes the site and port of a CONNECT request apart strictly.
pub mod a_site_at_the_door;

/// Reads one request from a program and asks the service about its site.
pub mod a_request_at_the_door;

/// Answers one connection taken at the door.
pub mod answering_a_connection_at_the_door;

/// Answers the requests the other helper hands to the helper inside the container.
pub mod answering_requests_from_the_helper_inside;

/// Makes a helper process give up what it does not need.
pub mod what_a_helper_gives_up;

/// The helper inside the network of a container.
pub mod a_process_in_the_containers_network;

/// Answers connections that arrive at the door.
pub mod serving_connections_at_the_door;

/// Gives a program a network in which only `secret` can be reached.
pub mod a_network_of_its_own;

/// Opens a door inside a container's network that leads to the service.
pub mod a_door_into_a_containers_network;

/// What:
/// Asking the service for a connection to a site.
/// Why:
/// Its answer has bounds of its own.
pub mod reaching_a_site_through_the_service;

/// Takes the connections from that network and leads them on.
pub mod leading_connections;

/// Waits for a program and ends the way it did.
pub mod running_to_the_end;
