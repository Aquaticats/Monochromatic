//! What:
//! The `podman-shadow` crate root:
//! every part of the program that sits in front of `podman`.
//! Why:
//! Keeping the work in a library lets unit tests call each decision without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './cli.ts';
//! // ...one line per module...
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// `compile_error!` on any system other than Linux stops the build loudly.
/// Why:
/// The faults this shadow repairs are Podman's on Linux,
/// read from `/proc`;
/// another system would compile against files that are not there.
#[cfg(not(target_os = "linux"))]
compile_error!("podman-shadow supports Linux only; other systems are a later change");

/// Reads the argument words of a call and says whether they move storage or name a remote.
pub mod arguments_that_move_storage;
/// Runs one program requested by a quirk under a deadline and keeps its answer.
pub mod bounded_program;
/// The build stand-in decision and where its global option goes.
pub mod build_stand_in;
/// The command-line grammar under the name `podman-shadow`.
pub mod cli;
/// The fixed names,
/// variables and status numbers.
pub mod constants;
/// Reads the containers.conf file a call names and says whether it moves storage or names a remote.
pub mod containers_conf_file_that_moves_storage;
/// Replaces this process with the real podman.
pub mod execute;
/// The loop guard that keeps a launcher from starting this shadow forever.
pub mod guard;
/// The identity every shadow carries,
/// and the launcher records that lead to one.
pub mod identity;
/// Says when Podman's pause process cannot see the working folder of a build or a start.
pub mod invisible_folder;
/// What:
/// The `lean` subcommand:
/// one pass over what Podman leaves behind,
/// the end of dead pause processes,
/// and the install of the hourly timer.
/// Why:
/// Started as `podman` the shadow never calls into it;
/// started as `podman-shadow` the `lean` subcommand is this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './lean/mod.ts';
/// ```
pub mod lean;
/// Decides when to add `--http-proxy=false` and reads Podman's proxy configuration.
pub mod local_proxy;
/// Finds the real podman on PATH and passes over shadows.
pub mod lookup;
/// Puts back a running container's missing conmon pid file.
pub mod lost_conmon_pid;
/// Asks the account's user manager for the XDG folders it uses.
pub mod manager_xdg_folders;
/// Reads Linux mountinfo lines and compares mounts between two namespaces.
pub mod mountinfo;
/// The option table of Podman 6.2.1 this shadow reads.
pub mod options;
/// Decides a call from a user namespace that would make Podman delete its own `pause.pid`.
pub mod pause_process_out_of_reach;
/// Decides whether a call of podman can leave something behind.
pub mod podman_calls_that_leave_things;
/// Reads the options of `run`,
/// `create` and `build`.
pub mod podman_option_scans;
/// Reads the words of a podman call up to its command.
pub mod podman_words;
/// Remembers the checkout of a call that works on the person's own storage.
pub mod remembered_call_on_the_persons_storage;
/// What:
/// Decides of each remembered checkout whether a pass may read it,
/// forget its record because the disk that held it is there while the checkout was deleted,
/// or must keep every named image and volume because its disk is not mounted now.
/// Why:
/// A checkout removed with its folder and a disk that is not mounted look the same to one listing,
/// and the mount point recorded beside the path tells them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './remembered_checkout_on_its_mount.ts';
/// ```
pub mod remembered_checkout_on_its_mount;
/// What:
/// The content of one remembered checkout record file:
/// its header,
/// the mount point and checkout path it holds,
/// and its age.
/// Why:
/// Keeping the format in one module lets the reader and the pass agree on what one record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './remembered_checkout_record.ts';
/// ```
pub mod remembered_checkout_record;
/// Remembers and reads the main checkouts in which podman was called.
pub mod remembered_checkouts;
/// The shadow mode that applies the quirks and starts podman.
pub mod shim;
/// Decides whether a call of podman works on the person's own storage.
pub mod storage_of_the_person;
/// Refuses account-wide system commands for an agent while a container runs.
pub mod system_commands;
/// This account's runtime folders and the agent variables.
pub mod this_account;

/// The unit tests of the loop guard.
#[cfg(test)]
mod guard_tests;
