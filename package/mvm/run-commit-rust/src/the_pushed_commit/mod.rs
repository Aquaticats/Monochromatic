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
//! A remote that is not a plain address is answered
//! `NotPlainAddress` here;
//! the caller then hands the whole call to today's program.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `text_and_hashes.rs`:
//!   the full-hash test,
//!   the leading-slash and first-word cuts,
//!   and the quoting of a long command output.
//!   JavaScript trimming comes from the
//!   `monochromatic-javascript-text` crate.
//! - `git_answer.rs`:
//!   one Git answer,
//!   the two time limits,
//!   `ask_git`,
//!   and the failure words.
//! - `remote_url.rs`:
//!   the anonymous remote URL for a plain address,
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

/// The commit source,
/// its answer and the full machine name.
pub use commit_source::{
    CommitSource,
    CommitSourceOutcome,
    commit_source_of,
    full_machine_name_of,
};
/// The folder a scan's Git reads run in.
pub use folder_git_reads_run_in::folder_git_reads_run_in;
/// One Git answer,
/// its limits,
/// its runner and its failure words.
pub use git_answer::{
    AskGit,
    GIT_QUERY_TIMEOUT_MS,
    GIT_STATUS_TIMEOUT_MS,
    GitAnswer,
    git_failure_words_of,
};
/// The remote questions and whether a commit is published.
pub use remote_questions::{
    PublishedAtRemote,
    RemoteRefs,
    branch_holding_of,
    is_published_at_remote_of,
    remote_name_of,
    remote_refs_of,
    remote_url_of,
};
/// The anonymous remote URL and the push command.
pub use remote_url::{
    AnonymousRemoteUrl,
    anonymous_remote_url_of,
    push_command_of,
};
/// Whether one text is a full Git commit hash.
pub use text_and_hashes::is_full_commit_hash_of;
