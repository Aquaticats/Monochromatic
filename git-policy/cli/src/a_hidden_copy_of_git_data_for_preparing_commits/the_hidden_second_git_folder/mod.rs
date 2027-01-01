//! Creates the hidden second Git folder and copies merge state into it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `capture_invocation_git_questions.rs`:
//!   the Git questions one invocation capture asks,
//!   and the words a question that could not start is reported with.
//! - `capture_invocation_head_and_conclusion.rs`:
//!   the symbolic `HEAD` of the owning worktree,
//!   and the conclusion kind an amend or a sequencer marker decides.
//! - `capture_invocation_layout_report.rs`:
//!   the repository layout of one invocation:
//!   the one report that answers every pathname,
//!   and the questions asked one pathname at a time when that report cannot be split.
//! - `conclusion_cleanup.rs`:
//!   native conclusion cleanup reproduced in the owning worktree.
//! - `conclusion_copy.rs`:
//!   the shadow conclusion copies at preparation.
//! - `empty_tree.rs`:
//!   the empty tree's object name under each known object format.
//! - `capture_invocation_ref_storage_and_base.rs`:
//!   the ref storage backend,
//!   the commit a ref names at invocation,
//!   and the empty tree an unborn ref starts from.
//! - `capture_invocation.rs`:
//!   the invocation capture:
//!   the facts it records,
//!   and the two steps that record them.
//! - `shadow_config.rs`:
//!   the shadow repository `config` file and the copied repository format.
//! - `shadow_create_private_storage.rs`:
//!   the shadow's own directories and files,
//!   made private to the account.
//! - `shadow_create_template.rs`:
//!   the facts a shadow repository is made from,
//!   and the bytes of its `config` and alternates.
//! - `shadow_drawn_renewal_reading.rs`:
//!   the reading a renewal of a drawn tree writes beside it,
//!   and the rule that judges a tree by it.
//! - `shadow_init_attempts.rs`:
//!   how many times one thread's shadow creations started `init`,
//!   counted for the controls.
//! - `shadow_create_init.rs`:
//!   the `git init` that makes a reftable shadow,
//!   and the starts made again after one was cut or refused.
//! - `shadow_links.rs`:
//!   the shadow repository links to the real shared entries.
//! - `shadow_pool_sweeps.rs`:
//!   where a worktree's pool folder is named from,
//!   what proves a name on its path is this wrapper's own,
//!   and the two sweeps of pools and half-made members nothing can claim.
//! - `shadow_refs.rs`:
//!   the real refs the shadow's ref store is written from:
//!   the ref files when they can be read,
//!   and one `git for-each-ref` otherwise.
//! - `shadow_ref_write.rs`:
//!   the shadow ref store:
//!   snapshot,
//!   private target,
//!   symbolic refs and `HEAD`.
//! - `shadow_create_for_one_commit.rs`:
//!   the tree one commit was handed and the hold that keeps it,
//!   whether a finished tree may be handed to it,
//!   whether its worktree holds a conclusion,
//!   and the parts the commit adds to its shadow.
//! - `shadow_skeleton.rs`:
//!   the entries of an empty bare repository,
//!   created in-process instead of by `git init`.
//! - `shadow_create_the_commit_free_parts.rs`:
//!   everything of a shadow that no commit decides:
//!   the skeleton,
//!   the config,
//!   the alternates and the links.
//! - `shadow_pool_member.rs`:
//!   what a member of that pool must be for one invocation to take it.
//! - `shadow_pool.rs`:
//!   the pool of finished shadows a commit can take instead of making one.
//! - `shadow_drawn_refusal.rs`:
//!   the diagnostic line that says why a drawn member was refused.
//! - `shadow_drawn_nothing_holds.rs`:
//!   whether a drawn tree has gone longer than any commit holds one without being renewed.
//! - `shadow_drawn.rs`:
//!   the finished shadows the service draws out of the pool ahead of the commits that ask for one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_hidden_second_git_folder/index.ts: one `export * from './file'` per module below.
//! ```
/// Native conclusion cleanup reproduced in the owning worktree.
pub mod conclusion_cleanup;

/// The Git questions one invocation capture asks,
/// and the words a question that could not start is reported with.
pub mod capture_invocation_git_questions;

/// The repository layout of one invocation:
/// the one report that answers every pathname,
/// and the questions asked one pathname at a time when that report cannot be split.
pub mod capture_invocation_layout_report;

/// The symbolic `HEAD` of the owning worktree,
/// and the conclusion kind an amend or a sequencer marker decides.
pub mod capture_invocation_head_and_conclusion;

/// The ref storage backend,
/// the commit a ref names at invocation,
/// and the empty tree an unborn ref starts from.
pub mod capture_invocation_ref_storage_and_base;

/// The invocation capture:
///  the facts it records,
///  and the two steps that record them.
pub mod capture_invocation;

/// The shadow conclusion copies at preparation.
pub mod conclusion_copy;

/// The empty tree's object name under each known object format.
pub mod empty_tree;

/// The shadow repository `config` file and the copied repository format.
pub mod shadow_config;

/// The shadow repository links to the real shared entries.
pub mod shadow_links;

/// The real refs the shadow's ref store is written from:
/// the ref files when they can be read,
/// and one `git for-each-ref` otherwise.
pub mod shadow_refs;

/// The shadow ref store:
/// snapshot,
/// private target,
/// symbolic refs and `HEAD`.
pub mod shadow_ref_write;

/// The shadow's own directories and files,
/// made private to the account.
pub mod shadow_create_private_storage;

/// The facts a shadow repository is made from,
/// and the bytes of its `config` and alternates.
pub mod shadow_create_template;

/// The `git init` that makes a reftable shadow,
/// and the starts made again after one was cut or refused.
pub mod shadow_create_init;

/// The tree one commit was handed,
/// whether a finished tree may be handed to it,
/// whether it concludes,
/// and the parts the commit adds to its shadow.
pub mod shadow_create_for_one_commit;

/// How many times one thread's shadow creations started `init`,
/// counted for the controls.
pub mod shadow_init_attempts;

/// The pool of finished shadows a commit can take instead of making one.
pub mod shadow_pool;

/// What a member of that pool must be for one invocation to take it.
pub mod shadow_pool_member;

/// Where a worktree's pool folder is named from,
/// what proves a name on its path is this wrapper's own,
/// and the two sweeps.
pub mod shadow_pool_sweeps;

/// The reading a renewal of a drawn tree writes beside it,
/// and the rule that judges a tree by it.
pub mod shadow_drawn_renewal_reading;

/// The diagnostic line that says why a drawn member was refused.
pub mod shadow_drawn_refusal;

/// Whether a drawn tree has gone longer than any commit holds one without being renewed.
pub mod shadow_drawn_nothing_holds;

/// The finished shadows the service draws out of the pool ahead of the commits that ask for one.
pub mod shadow_drawn;

/// The entries of an empty bare repository,
/// created in-process instead of by `git init`.
pub mod shadow_skeleton;

/// Everything of a shadow that no commit decides:
/// the skeleton,
/// the config,
/// the alternates and the links.
pub mod shadow_create_the_commit_free_parts;
