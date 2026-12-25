//! What:
//!  The files a gone instance's service left,
//!  and the removal of the files that name it:
//! its note,
//! its socket file,
//! its log and every generation the cap made of it,
//! and the claim file a takeover of its address left.
//! Why:
//!  A service killed at any instruction leaves its socket file where it was,
//! and a file that stays makes the survey count the instance again and the next sweep end it again.
//! The worktree is gone,
//! so nothing will make that address listen again,
//! and the three files are leftovers nothing reads.
//!  Nothing is removed while a service of the instance is still there,
//! nor while a takeover of its address is in flight:
//! a worktree made again while a survey was worked through is the same instance,
//! and its live address and note are its own
//! (the review of `b896c60d97`,
//!  finding 4).
//!  The takeover's claim is what makes the two removals one step:
//! it is taken before the files go and given back after them,
//! so a service arriving at this address is refused the address and leaves it alone,
//! and a claim file a killed command left is removed as the claim ends
//! (`service_address_takeover_claim.rs`).
//!  This is the removal and not the journal's decision:
//! what a stopped instance's journal comes to is `service_files_of_a_stopped_instance.rs`,
//! and whether a service is there is `service_is_gone_after_a_stop.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (aServiceIsThere(runtimeDir, instance)) return;
//! const claim = claim(socketPath(runtimeDir, instance)); if (!claim.held) return;
//! for (const path of [notePath(runtimeDir, instance), pidNote(socketDir, instance), socketPath(runtimeDir, instance)]) await rm(path);
//! claim.release();
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::{
    TAG,
    note_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
use std::path::PathBuf;

/// What:
///  Removes the files that say an instance has a service once that service is gone:
/// the note that names its worktree,
/// the note that names its process,
/// its socket file,
/// and the claim file a takeover of its address left.
/// Why:
///   A service killed at any instruction leaves its socket file where it was,
/// and a file that stays makes the survey count the instance again and the next sweep end it again.
/// The worktree is gone,
/// so nothing will make that address listen again,
/// and a service removes the note that names its own process only as its run ends.
///  Nothing is removed while a service of the instance is still there,
/// nor while a takeover of its address is in flight:
/// a worktree made again while a survey was worked through is the same instance,
/// and its live address and note are its own
/// (the review of `b896c60d97`,
///  finding 4).
///  The claim is taken before the files go and given back after them,
/// so a service arriving at this address is refused the address and leaves it alone,
/// and the claim file a killed command left is removed as the claim ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (aServiceIsThere(runtimeDir, instance)) return;
/// const claim = claim(socketPath(runtimeDir, instance)); if (!claim.held) return;
/// for (const path of [notePath(runtimeDir, instance), socketPath(runtimeDir, instance)]) await rm(path);
/// claim.release();
/// ```
pub fn forget_stopped_instance(
    runtime_dir: &std::path::Path,
    instance: &str,
) {
    // What: The address of this instance, which the socket file and the claim file are named from.
    // Why:  one path names all three files, so a removal that judged one instance acts on that instance alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const socket = socketPath(runtimeDir, instance);
    // ```
    let socket: PathBuf = socket_path(runtime_dir, instance);
    // What: The note that names the process of this instance's service, beside the address.
    // Why:  it is the one record a service removes only as its own run ends, so a killed service leaves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processNote = pidNote(dirname(socket), instance);
    // ```
    let process_note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        socket.parent().unwrap_or(runtime_dir),
        instance,
    );
    // What: The one look that says whether a service of this instance is there now, with no wait.
    // Why:  a live service's address and note are its own to remove, and a survey is a look taken earlier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (aServiceIsThere(runtimeDir, instance)) { warn(`${instance} is kept: a service of it is there`); return; }
    // ```
    if crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::a_service_is_there(runtime_dir, instance) {
        warn(
            TAG,
            format!("the files of {instance} are kept: a service of it is there and was not ended, so its address and note are its own").as_str(),
        );
        return;
    }
    // What: The claim on this address, held while the files go.
    // Why:  a takeover that starts now answers that another process takes the address over, and removes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = claim(socket);
    // ```
    match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::claim(socket.as_path()) {
        // What: A claim this call holds: the files may go, and the claim file goes as the value is dropped.
        // Why:  a leftover claim file held no claim, so this call removes it by taking it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'held': for (const path of [notePath(...), processNote, socket]) await rm(path); drop(taken);
        // ```
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::Held(taken)) => {
            for path in [note_path(runtime_dir, instance), process_note, socket.clone()] {
                if let Err(error) = std::fs::remove_file(path.as_path())
                    && error.kind() != std::io::ErrorKind::NotFound
                {
                    warn(
                        TAG,
                        format!(
                            "{} could not be removed after the service of {instance} was ended ({error})",
                            path.display()
                        )
                        .as_str(),
                    );
                }
            }
            // What: the log the service wrote beside its socket, with every generation the cap made.
            // Why:  nothing removed the log of an ended service, so it stayed in the runtime folder or the fallback
            //       folder under the home directory for ever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removeLogAndGenerations(join(socket.parent(), `${instance}.log`));
            // ```
            let log_directory: &std::path::Path = socket.parent().unwrap_or(runtime_dir);
            let log: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance::path(log_directory, instance);
            if let Err(error) = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::remove_a_log_and_its_generations(log.as_path()) {
                warn(
                    TAG,
                    format!(
                        "the log {} of {instance} could not be removed after its service was ended ({error})",
                        log.display()
                    )
                    .as_str(),
                );
            }
            // The claim's own file goes with the address: the worktree it was made for is gone.
            drop(taken);
        }
        // What: Another process is taking the address over, or the claim could not be made.
        // Why:  either way a service may be arriving, and the files stay for the sweep that follows it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'anotherProcessTakesOver': default: warn(`${instance} is kept: a takeover of its address is in flight`); return;
        // ```
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::AnotherProcessTakesOver) => warn(
            TAG,
            format!("the files of {instance} are kept: another process is taking its address over, so a service may be arriving").as_str(),
        ),
        Err(error) => warn(
            TAG,
            format!("the files of {instance} are kept: the claim on its address could not be made ({error})").as_str(),
        ),
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_files_a_gone_instance_left_tests.rs"]
mod tests;
