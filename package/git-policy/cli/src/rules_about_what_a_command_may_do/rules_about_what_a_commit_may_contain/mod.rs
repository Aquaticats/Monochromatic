//! Rules about what a commit may contain and why a push scope is unknown.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `is_a_merge_or_rebase_in_progress.rs`:
//!   pure core of the merge,
//!   cherry-pick and revert conclusion check.
//! - `is_the_index_the_same_as_head.rs`:
//!   pure core of the index-against-`HEAD` check.
//! - `messages_of_the_commit_only_rule.rs`:
//!   user-facing diagnostics of the commit-only transform.
//! - `rule_commit_only_what_was_named.rs`:
//!   pure decision of the commit-only transform.
//! - `commit_message_closing_keyword_reference.rs`:
//!   the byte readers of the closing-keyword rule,
//!   its word boundaries and three reference forms.
//! - `rule_commit_message_closing_keyword.rs`:
//!   pure rule that warns about a closing keyword before an issue reference in a commit or merge message.
//! - `rule_commit_region_git_refuses.rs`:
//!   which forms of `git commit` real Git refuses,
//!   read from the options the person wrote.
//! - `why_a_push_scope_is_unknown.rs`:
//!   why a manual push's scope could not be established,
//!   as the cause its hint is chosen by.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rules_about_what_a_commit_may_contain/index.ts: one `export * from './file'` per module below.
//! ```
/// Which forms of `git commit` real Git refuses,
///  read from the options the person wrote.
pub mod rule_commit_region_git_refuses;

/// Pure core of the index-against-`HEAD` check.
pub mod is_the_index_the_same_as_head;

/// Pure decision of the commit-only transform.
pub mod rule_commit_only_what_was_named;

/// The byte readers of the closing-keyword rule,
/// its word boundaries and three reference forms.
pub mod commit_message_closing_keyword_reference;

/// Pure rule that warns about a closing keyword before an issue reference in a commit or merge message.
pub mod rule_commit_message_closing_keyword;

/// User-facing diagnostics of the commit-only transform.
pub mod messages_of_the_commit_only_rule;

/// Pure core of the merge,
///  cherry-pick and revert conclusion check.
pub mod is_a_merge_or_rebase_in_progress;

/// Why a manual push's scope could not be established,
/// as the cause its hint is chosen by.
pub mod why_a_push_scope_is_unknown;
