//! Declares the facts a policy may ask a repository through, with the shapes the answer about an abort's discarded work comes back in, and holds what the rules that refuse a command need for the work it would throw away: the paths an abort discards and the ways forward, the arguments that keep a clean's nested repositories, and the sentences for work an index mark or a submodule hides.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `rule_clean_interactive_nested_repositories.rs`:
//!   the transform that keeps a nested Git repository out of an interactive clean's menu.
//! - `rule_linked_worktree_marks_messages.rs`:
//!   the texts for a form that would write over work an index mark or a submodule hides from the status.
//! - `rule_abort_messages.rs`:
//!   the plain-language texts of the abort carve-out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_facts_a_policy_asks_and_the_work_a_command_would_throw_away/index.ts: one `export * from './file'` per module below.
//! ```
/// The texts for a form that would write over work an index mark or a submodule hides from the status.
pub(crate) mod rule_linked_worktree_marks_messages;

/// The plain-language texts of the abort carve-out.
pub mod rule_abort_messages;

/// The transform that keeps a nested Git repository out of an interactive clean's menu.
pub mod rule_clean_interactive_nested_repositories;
