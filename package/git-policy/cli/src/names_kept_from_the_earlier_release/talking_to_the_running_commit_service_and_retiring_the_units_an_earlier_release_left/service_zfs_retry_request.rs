//! What:
//! Offer a winning retry to this worktree's commit server without waiting for it to accept,
//! greet or answer.
//! Why:
//! A busy or missing server cannot make a Git command wait for a ZFS transaction.
//! A partial frame lacks its final newline,
//! so the server declines it and the next gap can recover.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const connection = tryConnectNow(address);
//! if (connection?.sameAccount) connection.tryWrite(line + "\\n");
//! ```

/// The same socket as a commit,
/// including the kernel name when a pathname would be too long.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::{service_address_of_a_worktree::socket_address_of,service_server_socket_binding::Bind};
/// A zero wait offers the socket a single nonblocking connection.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::{
    service_client_connect_within_a_bound::connect_within_for,
    service_client_listen_and_ask_to_retire::connection_is_this_account,
    service_host_of_a_worktree::runtime_directory_of_this_session,
};
/// The service owns both the version and the line format.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client;
/// A retry never carries a Git command.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage;
/// Do not guess a worktree if its directory cannot be looked up.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::try_instance_of;
/// Send only as much as one nonblocking write takes.
use std::io::Write;
/// An account's worktree selects the server.
use std::path::Path;
/// No retry of a full socket queue on the command path.
use std::time::Duration;

/// What:
/// Deliver one framed request only to this account's listener.
/// Why:
/// Any failure,
/// including a short write,
/// loses this handoff alone.
/// The claim is already in the Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return stream.sameAccount && stream.tryWrite(frame) === frame.length;
/// ```
fn send_to(
    address: &Bind,
    git_dir: &Path,
    attempt: String,
    claim: String,
) -> bool {
    let Ok(mut stream) = connect_within_for(address, Duration::ZERO) else {
        return false;
    };
    if !connection_is_this_account(&stream) || stream.set_nonblocking(true).is_err() {
        return false;
    }
    let mut line = encode_client(&ClientMessage::RetryZfs {
        git_dir: git_dir.to_path_buf(),
        attempt,
        claim,
    });
    line.push('\n');
    return match stream.write(line.as_bytes()) {
        Ok(count) => count == line.len(),
        Err(_) => false,
    };
}

/// What:
/// Offer the claim to a running instance,
/// silently leaving the request on disk if there is none.
/// Why:
/// A retry on an unrelated forwarded command has no authority to launch another process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const address = socketOf(runtimeDir(), instanceOf(gitDir));
/// if (address) sendTo(address, gitDir, attempt, claim);
/// ```
pub(crate) fn offer(
    git_dir: &Path,
    attempt: String,
    claim: String,
) {
    let Some(runtime) = runtime_directory_of_this_session() else {
        return;
    };
    let Ok(instance) = try_instance_of(git_dir) else {
        return;
    };
    let address = socket_address_of(&runtime, &instance);
    let _offered = send_to(&address, git_dir, attempt, claim);
}

/// Real sockets with an absent and a deliberately silent listener.
#[cfg(test)]
#[path = "service_zfs_retry_request_tests.rs"]
mod tests;
