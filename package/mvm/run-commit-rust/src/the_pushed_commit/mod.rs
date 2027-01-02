//! Which commit a run takes,
//! from what Git answered about the folder and its remote,
//! and why a folder is refused.
//!
//! It replaces `package/mvm/cli/src/backend/run-commit/commit-source.ts` and the files beside it that the plan lists.
//! Piece 6 of the plan.
//! This folder starts no program and reads no file:
//! it takes `ask_git`,
//! the resolved folder spelling for the checkout-top
//! walk,
//! and a fresh empty bare folder for the commit fetch,
//! all handed in by the caller.
//! The only provider-named word of the TypeScript files,
//! the `mvm-` prefix `fullBeamNameOf` joins in front of a name,
//! is an argument of `full_machine_name_of` here,
//! so the provider side hands its prefix in.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `text_and_hashes.rs`:
//!   JavaScript-style trimming,
//!   the full-hash test,
//!   and the quoting of a long command output.
//! - `git_answer.rs`:
//!   one Git answer,
//!   the two time limits,
//!   `ask_git`,
//!   and the failure words.
//! - `url_host_punycode.rs`:
//!   one hex digit and one domain label in punycode.
//! - `url_host_address.rs`:
//!   one host as the URL standard writes it,
//!   IPv4 and IPv6 addresses,
//!   and one authority's host and port.
//! - `remote_url.rs`:
//!   the anonymous remote URL,
//!   the path it is written with,
//!   and the push command.
//! - `remote_questions.rs`:
//!   the configured URL,
//!   the remote name and refs,
//!   the branch holding a commit,
//!   and whether the commit is published.
//! - `commit_source.rs`:
//!   the commit and anonymous URL a run takes,
//!   or the refusal sentence for a dirty folder,
//!   an unreadable folder,
//!   no remote,
//!   an unanswered remote,
//!   or an unpublished commit.
//! - `folder_git_reads_run_in.rs`:
//!   the checkout top found by walking up to the nearest `.git` marker.

/// The commit a run takes,
/// or why its folder is refused.
mod commit_source;
/// The checkout top found without asking Git.
mod folder_git_reads_run_in;
/// One Git answer,
/// its limits and its failure words.
mod git_answer;
/// The Git questions about the remote and one commit.
mod remote_questions;
/// The anonymous remote URL and the push command.
mod remote_url;
/// The text cuts,
/// the full-hash test and the long-output quote.
mod text_and_hashes;
/// Hosts,
/// IPv4 and IPv6 addresses,
/// and one authority's host and port.
mod url_host_address;
/// One hex digit and one punycode host label.
mod url_host_punycode;

/// One commit a machine can fetch from its anonymous remote.
pub use commit_source::CommitSource;
/// Reads the commit and anonymous remote URL a run takes,
/// or refuses.
pub use commit_source::commit_source_of;
/// The full machine name a provider knows one unprefixed name by.
pub use commit_source::full_machine_name_of;
/// The folder a scan's Git reads run in:
/// the checkout top,
/// without asking Git.
pub use folder_git_reads_run_in::folder_git_reads_run_in;
/// Asks Git one question and answers with both of its streams.
pub use git_answer::AskGit;
/// The time limit of one host Git query.
pub use git_answer::GIT_QUERY_TIMEOUT_MS;
/// The time limit of the worktree status query.
pub use git_answer::GIT_STATUS_TIMEOUT_MS;
/// What one host Git query answered.
pub use git_answer::GitAnswer;
/// Why a query gave no answer,
/// in words for a message.
pub use git_answer::git_failure_words_of;
/// Whether one commit is proven published at the remote.
pub use remote_questions::PublishedAtRemote;
/// What the remote listed for its branches and tags,
/// or that it did not answer.
pub use remote_questions::RemoteRefs;
/// A local branch that holds one commit,
/// if one does.
pub use remote_questions::branch_holding_of;
/// Whether the remote proves the commit is published.
pub use remote_questions::is_published_at_remote_of;
/// Reads the remote a plain push of the worktree's branch would use.
pub use remote_questions::remote_name_of;
/// Asks the remote for its refs and answers every full hash it listed.
pub use remote_questions::remote_refs_of;
/// Reads the configured remote URL of one remote name.
pub use remote_questions::remote_url_of;
/// A remote URL the machine can fetch with no credential,
/// or its refusal.
pub use remote_url::AnonymousRemoteUrl;
/// The anonymous URL of a configured remote,
/// with no credential in it.
pub use remote_url::anonymous_remote_url_of;
/// The command a person runs to push the commit.
pub use remote_url::push_command_of;
/// Whether one text is a full Git commit hash.
pub use text_and_hashes::is_full_commit_hash_of;
