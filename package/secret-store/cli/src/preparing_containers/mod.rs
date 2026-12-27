//! What:
//! Changes the settings of a container so that a stand-in in it works.
//! Why:
//! Podman asks before it creates a container,
//! and a build step uses a runtime of ours.
//! Both do the same work.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `certificate_lists_for_a_container.rs`
//! - `settings_for_a_container.rs`
//! - `changing_the_settings_of_a_container.rs`
//! - `port_of_the_service.rs`
//! - `a_build_step_runtime.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './certificate_lists_for_a_container';
//! export * from './settings_for_a_container';
//! export * from './changing_the_settings_of_a_container';
//! export * from './port_of_the_service';
//! export * from './a_build_step_runtime';
//! ```

/// The two lists of certificates that a container reads.
pub mod certificate_lists_for_a_container;

/// Changes one container's settings when it has a stand-in.
pub mod settings_for_a_container;

/// Makes the settings of one container that gets a stand-in.
pub mod changing_the_settings_of_a_container;

/// Asks the service where it listens.
pub mod port_of_the_service;

/// Does the work for one step of a build and becomes the real runtime.
pub mod a_build_step_runtime;
