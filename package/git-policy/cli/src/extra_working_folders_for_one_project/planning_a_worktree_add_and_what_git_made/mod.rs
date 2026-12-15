//! Plans a `git worktree add` and binds it to what real Git created.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `checkout_workers.rs`:
//!   whether the checkout of a new worktree may be given Git's parallel checkout,
//!   and the option that does it.
//! - `worktree_add_option_table.rs`:
//!   the option table of `git worktree add`,
//! - `worktree_add_plan_copy_destination.rs`:
//!   the destination of a `git worktree add` whose worktree Git's checkout fills,
//!   read from the command line by the grammar of Git's option parser.
//! - `worktree_add_plan.rs`:
//!   the plan for one `git worktree add` that the cheap-worktree ladder serves:
//!   its destination and insertion point.
//! - `worktree_add_binding_record.rs`:
//!   the record that carries an add's binding:
//!   the binding itself,
//!   the text it is written as,
//!   and the ignored-state copy the add still owes.
//! - `worktree_add_binding_registration_owner.rs`:
//!   the proof that this command made one registration.
//! - `worktree_add_binding.rs`:
//!   the binding of a `git worktree add` to the directories Git made for it,
//!   and the check that the binding holds.
//! - `worktree_registration_proof.rs`:
//!   whether a directory is one of this repository's linked worktrees,
//!   proved from the pointer and the registration Git wrote there,
//!   which every command that changes state in a recorded worktree asks for first.
//! - `path_git_resolves_an_operand_to.rs`:
//!   the path Git's own reading resolves one command operand to,
//!   following every symbolic link and allowing the last component to be
//!   missing.
//! - `registered_worktree_paths.rs`:
//!   read the list and match suffixes for repair and removal.
//! - `worktree_added_by_the_wrapper.rs`:
//!   the record that says the wrapper made one linked worktree,
//!   which every automatic removal asks for first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planning_a_worktree_add_and_what_git_made/index.ts: one `export * from './file'` per module below.
//! ```
/// Whether the checkout of a new worktree may be given Git's parallel checkout,
/// and the option that does it.
pub mod checkout_workers;

/// The option table of `git worktree add`,
/// and the rules that read a long word,
/// a bundled short word and a value.
// Its only users are `worktree_add_plan` and `worktree_add_plan_copy_destination`, which are both `#[cfg(unix)]`, so a
// non-Unix build would hold this table's `pub(crate)` items unused and the Windows lint denies that warning.
#[cfg(unix)]
pub mod worktree_add_option_table;

/// The destination of a `git worktree add` whose worktree Git's checkout fills,
/// read from the command line by the grammar of Git's option parser.
#[cfg(unix)]
pub mod worktree_add_plan_copy_destination;

/// The plan for one `git worktree add` that the cheap-worktree ladder serves:
/// its destination and insertion point.
#[cfg(unix)]
pub mod worktree_add_plan;

/// The record that carries an add's binding,
/// the text it is written as,
/// and the ignored-state copy the add still owes.
#[cfg(target_os = "linux")]
pub mod worktree_add_binding_record;

/// The proof that this command made one registration.
#[cfg(target_os = "linux")]
pub mod worktree_add_binding_registration_owner;

/// The binding of a `git worktree add` to the directories Git made for it,
/// and the check that the binding holds.
#[cfg(target_os = "linux")]
pub mod worktree_add_binding;

/// The record that says the wrapper made one linked worktree,
/// which every automatic removal asks for first.
pub mod worktree_added_by_the_wrapper;

/// Whether a directory is one of this repository's linked worktrees,
/// proved from the pointer and the registration Git wrote there,
/// which every command that changes state in a recorded worktree asks for first.
pub mod worktree_registration_proof;

/// The path Git's own reading resolves one command operand to,
/// following every symbolic link and allowing the last component to be missing.
#[cfg(unix)]
pub(crate) mod path_git_resolves_an_operand_to;

/// Read registered paths and identify a unique match for the command operand.
pub(crate) mod registered_worktree_paths;
