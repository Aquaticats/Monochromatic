//! What:
//!  The relay a typed network command gets when ssh or HTTP(S) carries its remote,
//!  and a typed fetch gets whatever transport carries it:
//!  read the remote first,
//!  run Git as this process's child with its error stream on a pseudo-terminal or a pipe,
//!  relay those bytes as they arrive,
//!  retry a fetch whose every failure is a reference race,
//!  and print the sentence that names the next step after a refusal.
//! Why:
//!  `doc/decision/cli-git-typed-network-command-relays-at-a-new-host-key.md` decides it:
//!  a command ssh or HTTP(S) carries is relayed,
//!  an HTTP(S) connection refused or reset before data moved is tried again,
//!  and a `git` or `file` remote keeps the process replacement it has today,
//!  except for a typed fetch,
//!  whose reference race asks again,
//!  the child is published to the existing signal relay,
//!  and the person reads one sentence after OpenSSH's refusal at a new host key or a key no agent holds.
//!  The four readers are Git's own answers,
//!  so `insteadOf` and a push URL are applied exactly as the command applies them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_remote_url_s_words_a_sentence_may_print.rs`
//! - `a_target_the_sentence_may_name.rs`
//! - `a_terminal_the_child_writes_its_error_stream_to.rs`
//! - `the_ending_of_a_typed_network_command.rs`
//! - `the_options_before_the_remote.rs`
//! - `the_relayed_bytes.rs`
//! - `git_error_stream_relayed_as_it_arrives.rs`
//! - `the_remote_a_typed_command_names.rs`
//! - `the_sentence_after_the_refusal.rs`
//! - `the_retry_of_a_lost_connection.rs`
//! - `the_relay_for_a_typed_network_command.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // relayWhenSshCarries(git, argv, env) : { outcome, code } | undefined  // undefined = keep today's process replacement
//! ```

/// Where a remote URL's host ends,
/// whether a number after it is a port,
/// and the bytes a host name or a user name may hold.
pub mod a_remote_url_s_words_a_sentence_may_print;
/// The host a remote names as the person typed it,
/// and the words an `ssh` command needs to connect there.
pub mod a_target_the_sentence_may_name;
/// The pseudo-terminal a child writes its error stream to when this process's standard error is a terminal.
pub mod a_terminal_the_child_writes_its_error_stream_to;
/// The child started with its error stream on a terminal or a pipe,
/// and the wait that reads it to the child's end.
pub mod git_error_stream_relayed_as_it_arrives;
/// How a typed network command ended when the wrapper kept Git as its child.
pub mod the_ending_of_a_typed_network_command;
/// The six commands a typed network command covers,
/// and the first of one's words that is not an option.
pub mod the_options_before_the_remote;
/// The relay a typed network command gets when ssh or HTTP(S) carries its remote.
pub mod the_relay_for_a_typed_network_command;
/// The relayed bytes:
/// read as they arrive,
/// written on,
/// and kept as a bounded tail of the size the file holds.
pub mod the_relayed_bytes;
/// The remote URL Git would use for the command the person wrote,
/// and whether ssh or HTTP(S) carries it.
pub mod the_remote_a_typed_command_names;
/// The line and wait between tries of a typed network command whose HTTP(S) connection was lost.
pub mod the_retry_of_a_lost_connection;
/// The sentence printed after a refusal,
/// and the record that one was printed.
pub mod the_sentence_after_the_refusal;

// What: The ending of a typed network command, published here so a caller names it at its folder's door.
// Why:  Every caller that runs the relay matches on this answer, and the folder keeps one name for it.
pub use the_ending_of_a_typed_network_command::TypedNetworkCommandEnding;
// What: The relay a typed network command gets when ssh or HTTP(S) carries its remote.
// Why:  Every caller asks this before it replaces the process or starts a child.
pub use the_relay_for_a_typed_network_command::relay_when_a_transport_carries;
// What: The command, its remote read and the host the sentence names, plus whether ssh carries the remote.
pub use the_remote_a_typed_command_names::{
    RemoteRead,
    remote_read_for,
    remote_url,
    ssh_carries,
    typed_command,
};
// What: The command the options before the remote spell, published here so a caller names it here.
// Why:  The folder's index holds no private `use`, and a caller outside it reads this name at the door.
pub use crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::the_options_before_the_remote::TypedNetworkCommand;
// What: The sentence the wrapper's own probe of a typed push answers when ssh refused it.
// Why:  The probe runs in this process, which is the one that can name the next step.
pub use the_sentence_after_the_refusal::sentence_after_a_refused_probe_of_a_push;

/// The controls that this folder's index holds only its top doc,
/// `mod` lines and public re-exports.
#[cfg(test)]
#[path = "the_index_holds_only_its_top_doc_mod_lines_and_public_re_exports_tests.rs"]
mod the_index_holds_only_its_top_doc_mod_lines_and_public_re_exports_tests;

/// The control that this folder's top doc lists its files in dependency order.
#[cfg(test)]
#[path = "the_folder_lists_its_files_in_dependency_order_tests.rs"]
mod the_folder_lists_its_files_in_dependency_order_tests;

/// The controls that the relay still answers from its own file.
#[cfg(test)]
#[path = "the_relay_for_a_typed_network_command_tests.rs"]
mod the_relay_for_a_typed_network_command_tests;

/// The controls that an HTTP(S) remote's lost connection is tried again by the wrapper with real Git.
#[cfg(test)]
#[path = "the_relay_for_a_typed_network_command_retries_a_lost_connection_tests.rs"]
mod the_relay_for_a_typed_network_command_retries_a_lost_connection_tests;
