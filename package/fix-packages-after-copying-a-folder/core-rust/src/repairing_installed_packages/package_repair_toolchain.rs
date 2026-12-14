//! What:
//!  The toolchain repair:
//! when the launchers copied into a new worktree's `.cache/toolchain-launchers` still name another
//!  checkout's toolchain lock,
//! rebuild the worktree's own links and launchers with an install
//!  (`chromapm install --frozen-lockfile`,
//!  or `mpm-shadow install --frozen-lockfile` in a checkout that
//!  predates the rename).
//! Why:
//!  `chromapm` owns `chromapm.plan.jsonc`,
//! `chromapm.lock.json` and the pinned tools,
//! and the `mpm-shadow` of a checkout older than the rename owns
//! `toolchain.plan.jsonc` and `toolchain.lock.json`.
//! Both layouts are live at once,
//! and the lock a worktree holds is what says which program installs it.
//! Its exposed links and launcher records
//!  hold absolute paths,
//! so a copy would run the source checkout's tool versions and guard,
//! and a branch that changes the
//!  lock would silently use the source's.
//! The install is lock-constrained:
//! it relinks what is installed and,
//! when this
//!  worktree's lock names tools that are not installed,
//! downloads them.
//! The owner chose that on 2026-11-03 ("Install online
//!  during the add"),
//! knowing an add can then download and can retire tool copies another checkout still links.
//! The summary
//!  line the program prints says what was installed,
//! and both the line this release prints and the one an older program prints are read.
//! A failed install never fails the add:
//! it prints the reason and
//!  the task its own layout has (`mise run chromapm:install`,
//!  or `mise run toolchain:install` in an older one).
//! A launcher record whose name the worktree's own lock declares nowhere is a copy of a layout an earlier release
//!  had:
//! no install rewrites it,
//! so the relink removes it instead of reporting a stale record that no install can ever answer,
//! and the success is counted over the records the lock does declare.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finding = await repairToolchain(destination, environment); // undefined when the launchers already name this worktree
//! ```
//!
//! Files in this module,
//! each using only the files listed before it:
//!
//! - `package_repair_toolchain_names_and_bounds.rs`:
//!   the launcher directory,
//!   the record extension,
//!   the two lock file names and the two program names,
//!   the key that names a lock,
//!   the directory of the worktree's own link,
//!   the root variable,
//!   both summary prefixes,
//!   the log tag,
//!   the two byte bounds and the controls' slots.
//! - `package_repair_toolchain_layout.rs`:
//!   which of the two layouts a worktree holds:
//!   the lock names it may have,
//!   the program its layout needs,
//!   the programs to try,
//!   and where its own link to each sits.
//! - `the_commands_a_repair_prints.rs`:
//!   the command a person runs to finish the repair,
//!   in the layout the worktree holds.
//! - `package_repair_toolchain_object_identity.rs`:
//!   the object a name holds,
//!   and whether a record names another lock or another object.
//! - `package_repair_toolchain_launcher_records.rs`:
//!   the one reading of the launcher directory:
//!   what is stale,
//!   and what no install rewrites.
//! - `package_repair_toolchain_copy_removal.rs`:
//!   the removal that proves each record and launcher it deletes.
//! - `package_repair_toolchain_install.rs`:
//!   the install,
//!   its report and the two faces that wait for it.

/// The removal of the records and launchers no install rewrites.
#[path = "package_repair_toolchain_copy_removal.rs"]
mod copy_removal;
/// The install and the two faces that wait for it.
#[path = "package_repair_toolchain_install.rs"]
pub mod install;
/// The one reading of a worktree's launcher directory both faces decide from.
#[path = "package_repair_toolchain_launcher_records.rs"]
pub mod launcher_records;
/// Which of the two toolchain layouts a worktree holds.
#[path = "package_repair_toolchain_layout.rs"]
pub(super) mod layout;
/// The words and bounds this module reads and prints with.
#[path = "package_repair_toolchain_names_and_bounds.rs"]
pub mod names_and_bounds;
/// The objects a launcher record names.
#[path = "package_repair_toolchain_object_identity.rs"]
pub mod object_identity;
