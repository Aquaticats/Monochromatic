//! What:
//! The library behind the `secret` program:
//! a folder for each part of the work.
//! Why:
//! Kept apart from `main.rs`,
//! so tests can call each part without starting a process.
//! Each folder uses only folders declared before it,
//! and the links in its `uses` folder say which.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './telling_the_person';
//! export * from './keeping_secrets_in_files';
//! export * from './reading_the_rules';
//! export * from './making_stand_ins';
//! export * from './putting_secrets_into_requests';
//! export * from './speaking_with_the_service';
//! export * from './certificates_for_sites';
//! export * from './passing_requests_on';
//! export * from './signing_in_with_ssh';
//! export * from './places_on_this_computer';
//! export * from './being_the_service';
//! export * from './certificate_folder_of_a_container';
//! export * from './starting_programs';
//! export * from './preparing_containers';
//! export * from './installing';
//! export * from './doing_what_is_asked';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Writes lines for the person or for the log of the system.
pub mod telling_the_person;

/// Keeps each secret in an encrypted file of its own,
/// so one can be read,
/// changed or removed without opening another.
pub mod keeping_secrets_in_files;

/// Reads the rules file and refuses mistakes in it,
/// so everything after it can rely on the rules.
pub mod reading_the_rules;

/// Makes the texts that programs get instead of secrets,
/// and recognises them again.
pub mod making_stand_ins;

/// Puts real values into a request in the place of stand-ins,
/// where the rules allow it.
pub mod putting_secrets_into_requests;

/// What the `secret` command and the service say to each other.
pub mod speaking_with_the_service;

/// Makes the certificates that the service shows to programs.
pub mod certificates_for_sites;

/// Stands between programs and sites,
/// and passes requests on in both directions.
pub mod passing_requests_on;

/// Signs in to other computers with SSH keys that no program can read.
pub mod signing_in_with_ssh;

/// Where everything is on this computer,
/// and whose it is.
pub mod places_on_this_computer;

/// The service as systemd runs it.
pub mod being_the_service;

/// The certificate folder of one container,
/// its lock and the removal of old folders.
pub mod certificate_folder_of_a_container;

/// Starts programs with stand-ins or with real values.
pub mod starting_programs;

/// Changes the settings of a container so that a stand-in in it works.
pub mod preparing_containers;

/// Installs and removes everything that needs the administrator.
pub mod installing;

/// Does what a person asks for on the command line.
pub mod doing_what_is_asked;
