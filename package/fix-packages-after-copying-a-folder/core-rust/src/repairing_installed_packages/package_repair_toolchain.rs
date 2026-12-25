//! What:
//!  The toolchain repair:
//! when the launchers copied into a new worktree's `.cache/chromapm-launchers` still name another
//!  checkout's toolchain lock,
//! rebuild the worktree's own links and launchers with an install
//!  (`chromapm install --frozen-lockfile`).
//! Why:
//!  `chromapm` owns `chromapm.plan.jsonc`,
//! `chromapm.lock.json` and the pinned tools,
//! and one program reads that lock,
//! so the worktree's own lock says which program installs it.
//! Its exposed links and launcher records hold absolute paths,
//! so a copy would run the source checkout's tool versions and guard,
//! and a branch that changes the lock would silently use the source's.
//! The install is lock-constrained:
//! it relinks what is installed and,
//! when this worktree's lock names tools that are not installed,
//! downloads them.
//! The owner chose that on 2026-11-03 ("Install online during the add"),
//! knowing an add can then download and can retire tool copies another checkout still links.
//! The summary line the program prints says what was installed.
//! A failed install never fails the add:
//! it prints the reason and the command (`pants --no-pantsd run //:chromapm.install`).
//! A launcher record whose name the worktree's own lock declares nowhere is a copy of a layout an earlier release had:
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
//!   the lock file's name and the program's name,
//!   the keys that name a lock and a program in a record,
//!   the directory of the worktree's own link,
//!   the root variable,
//!   the summary prefix,
//!   the log tag,
//!   the two byte bounds and the controls' slots.
//! - `the_commands_a_repair_prints.rs`:
//!   the command a person runs to finish the repair.
//! - `package_repair_toolchain_object_identity.rs`:
//!   the object a name holds,
//!   and whether a record names another lock or another object.
//! - `package_repair_toolchain_launcher_records.rs`:
//!   the one reading of the launcher directory:
//!   what is stale,
//!   and what no install rewrites.
//! - `package_repair_toolchain_record_set_aside.rs`:
//!   a record taken aside,
//!   put back,
//!   and recovered after a killed pass.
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
/// The words and bounds this module reads and prints with.
#[path = "package_repair_toolchain_names_and_bounds.rs"]
pub mod names_and_bounds;
/// The objects a launcher record names.
#[path = "package_repair_toolchain_object_identity.rs"]
pub mod object_identity;
/// A record taken aside while the removal looks at it,
/// and put back.
#[path = "package_repair_toolchain_record_set_aside.rs"]
mod record_set_aside;
