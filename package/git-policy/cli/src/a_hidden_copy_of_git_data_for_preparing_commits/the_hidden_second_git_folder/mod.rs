//! Creates the hidden second Git folder and copies merge state into it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `empty_tree.rs`:
//!   the empty tree's object name under each known object format.
//! - `shadow_config.rs`:
//!   the shadow repository `config` file and the copied repository format.
//! - `shadow_create_private_storage.rs`:
//!   the shadow's own directories and files,
//!   made private to the account.
//! - `shadow_create_template.rs`:
//!   the facts a shadow repository is made from,
//!   and the bytes of its `config` and alternates.
//! - `shadow_git.rs`:
//!   git commands run against a transaction's shadow repository.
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
//! - `shadow_drawn_renewal_reading.rs`:
//!   the reading a renewal of a drawn tree writes beside it,
//!   and the rule that judges a tree by it.
//! - `shadow_drawn.rs`:
//!   the finished shadows the service draws out of the pool ahead of the commits that ask for one.
//! - `shadow_create_for_one_commit.rs`:
//!   the tree one commit was handed and the hold that keeps it,
//!   whether a finished tree may be handed to it,
//!   whether its worktree holds a conclusion,
//!   and the parts the commit adds to its shadow.
//! - `shadow_create.rs`:
//!   creation of the shadow repository of one transaction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_hidden_second_git_folder/index.ts: one `export * from './file'` per module below.
//! ```
/// Git commands run against a transaction's shadow repository.
pub mod shadow_git;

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

/// Creation of the shadow repository of one transaction.
pub mod shadow_create;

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
