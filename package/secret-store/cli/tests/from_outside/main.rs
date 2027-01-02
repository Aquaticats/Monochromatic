//! What:
//! Tests that see the program from outside:
//! with real connections,
//! and by starting it.
//! Why:
//! They are one test program,
//! because each one more takes minutes to build.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_program_and_a_site.rs`
//! - `passing_requests_on.rs`
//! - `starting_the_command.rs`
//! - `preparing_a_container.rs`
//! - `how_fast_it_is.rs`
//! - `the_door_actors.rs`
//! - `the_door_cases.rs`
//! - `the_door.rs`
//! - `the_service_behind_the_command.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import './passing_requests_on.test.ts';
//! ```

/// A pretend site,
/// a program that talks to it,
/// and the service in between.
mod a_program_and_a_site;

/// Sends real requests through the service.
mod passing_requests_on;

/// Starts the built program the way a person does.
mod starting_the_command;

/// Prepares settings inside a user namespace like Podman's rootless hook.
mod preparing_a_container;

/// How much time the command and the service take.
mod how_fast_it_is;

/// The service,
/// container and client that the door tests use.
mod the_door_actors;

/// The cases that run inside the test world for the door.
mod the_door_cases;

/// The tests of the door inside a container's network.
mod the_door;

/// Starts the real service and checks that it always takes its clients.
mod the_service_behind_the_command;
