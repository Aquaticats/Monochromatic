//! What:
//!  Repairs the packages and tools installed in a copied folder,
//!  without a network,
//!  so they work at its new place,
//!  and prints each command it runs.
//! Why:
//!  One folder of the copied-folder repair library,
//!  holding the three repairs a copied folder gets and the words they print,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `package_repair_step_times.rs`:
//!   the steps one repair measures,
//!   with how long each of them took.
//! - `package_repair_cargo_concurrent.rs`:
//!   the runner that does one job for every item of a list on several threads.
//! - `package_repair_prewarm_entry.rs`:
//!   one workspace whose build state the service fills or cleans,
//!   and the one text a record carries its entries in.
//! - `package_repair_start_gate.rs`:
//!   the gate a started child waits at before its own `exec`,
//!   its report,
//!   and the stop of the group it leads.
//! - `package_repair_start.rs`:
//!   the bounded start of one package-manager program for a worktree repair,
//!   run off the runtime's workers,
//!   and the stop of a child that appears after the bound.
//! - `package_repair_command_finding_the_program.rs`:
//!   the first executable file the person's search path holds under a tool's name.
//! - `package_repair_command_words.rs`:
//!   the words a tool's run is reported in,
//!   and the quiet gap's name.
//! - `package_repair_command_the_childs_end.rs`:
//!   the wait that reads a child's end,
//!   and the reaping of a leader a stop left behind.
//! - `package_repair_command.rs`:
//!   starting one package-manager program for a worktree repair:
//!   finding it,
//!   running it with a limit,
//!   saying how it ended.
//! - `package_repair_cargo_workspaces.rs`:
//!   the Cargo workspaces of a new worktree and the manifests that lead to them.
//! - `package_repair_report.rs`:
//!   what a worktree repair prints:
//!   one line for success,
//!   one plain line per repair that could not finish.
//! - `package_repair_request.rs`:
//!   what a repair reads and is asked:
//!   the person's switches,
//!   what the process offers,
//!   and the request that holds both.
//! - `package_repair_cargo_look_request.rs`:
//!   the request a prewarm record carries when its work is a Cargo look before any filling.
//! - `package_repair_toolchain_names_and_bounds.rs`:
//!   the words and size bounds the toolchain repair reads,
//! - `the_commands_a_repair_prints.rs`:
//!   the command a person runs to finish a toolchain repair,
//!   which the repair and the notice of a relink given up on both print.
//! - `package_repair_toolchain_object_identity.rs`:
//!   the object a name holds,
//!   as device,
//!   inode,
//!   size and write time,
//! - `package_repair_touches_only_its_own_worktree.rs`:
//!   whether a directory a repair deletes from or writes in is inside the worktree it serves,
//!   once its links are followed.
//! - `package_repair_cargo_build_state_plan.rs`:
//!   what one workspace's build state needs in the new worktree,
//!   decided from what the disk holds.
//! - `package_repair_the_programs_own_part.rs`:
//!   the part of a repair that only the program can do:
//!   the commit service's hand-over of a relink record,
//!   its hand-over of the filling of a new worktree's build directories,
//!   and the notice a given-up relink leaves.
//! - `package_repair_toolchain.rs`:
//!   the toolchain repair of a new worktree:
//!   rebuild the links and launchers that name another checkout's lock.
//! - `package_repair_toolchain_launcher_records.rs`:
//!   the launcher records of a worktree's launcher directory,
//! - `package_repair_cargo_one_workspace.rs`:
//!   the repair of one Cargo workspace:
//!   plan,
//!   hand the filling over,
//!   clean what is already here.
//! - `package_repair_cargo_jobs.rs`:
//!   the answers package repair cargo jobs holds.
//! - `package_repair_cargo_source_failure.rs`:
//!   what the Cargo repair does with a copied package's failed metadata read:
//!   pass it over from the file system's answer for the source manifest,
//!   ask the source checkout once when that cannot be told,
//!   and answer the notice or journal line.
//! - `package_repair_cargo_look_split.rs`:
//!   which manifest directories are settled before the answer and which configuration groups go to the service.
//! - `package_repair_cargo_directories.rs`:
//!   repairs or plans the workspaces in one list of manifest directories.
//! - `package_repair_cargo.rs`:
//!   the Cargo repair of a new worktree:
//!   group the manifest directories by their ancestor Cargo configuration files,
//!   ask Cargo about one workspace of each group,
//!   clone external build state,
//!   then clean the worktree's own crates.
//! - `package_repair_pnpm.rs`:
//!   the pnpm repair of a new worktree:
//!   relink the copied `node_modules` offline against the frozen lockfile.
//! - `package_repair_toolchain_record_set_aside.rs`:
//!   a launcher record taken aside,
//!   put back,
//!   and recovered after a killed pass.
//! - `package_repair_toolchain_copy_removal.rs`:
//!   the removal of the launcher records,
//!   and the launchers beside them,
//! - `package_repair_toolchain_install.rs`:
//!   the answers package repair toolchain install holds.
//! - `package_repair_relink_here.rs`:
//!   the relink of a worktree's copied package state as the add itself runs it.
//! - `package_repair_relink_words.rs`:
//!   the words a person reads about a relink that was given up on,
//!   and the commands that finish the job by hand.
//! - `package_repair.rs`:
//!   the repair of a new worktree's package-manager state after a rung filled it and the ignored files were copied.
//!
//! The build-folder copy,
//! its clean,
//! its lock handling and the tool command values stand in
//! `package/cargo-build-folder-copy/core-rust` and this library uses them from there.

/// The steps one repair measures,
/// with how long each of them took.
#[cfg(target_os = "linux")]
pub mod package_repair_step_times;

/// The runner that does one job for every item of a list on several threads.
pub mod package_repair_cargo_concurrent;

/// One workspace whose build state the service fills or cleans,
/// and the one text a record carries its entries in.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_entry;

/// The gate a started child waits at before its own `exec`,
/// its report,
/// and the stop of the group it leads.
#[cfg(target_os = "linux")]
pub mod package_repair_start_gate;

/// The bounded start of one package-manager program for a worktree repair,
/// run off the runtime's workers,
/// and the stop of a child that appears after the bound.
#[cfg(target_os = "linux")]
pub mod package_repair_start;

/// The first executable file the person's search path holds under a tool's name.
#[cfg(target_os = "linux")]
pub mod package_repair_command_finding_the_program;

/// The words a tool's run is reported in,
/// and the quiet gap's name.
#[cfg(target_os = "linux")]
pub mod package_repair_command_words;

/// The wait that reads a child's end,
/// and the reaping of a leader a stop left behind.
#[cfg(target_os = "linux")]
pub mod package_repair_command_the_childs_end;

/// Starting one package-manager program for a worktree repair:
/// finding it,
/// running it with a limit,
/// saying how it ended.
#[cfg(target_os = "linux")]
pub mod package_repair_command;

/// The Cargo workspaces of a new worktree:
/// what `cargo metadata --no-deps` says about one,
/// and the order and uniqueness of the workspaces found.
pub mod package_repair_cargo_workspaces;

/// What a worktree repair prints:
/// one line for success,
/// one plain line per repair that could not finish,
/// and the steps it measured for its caller to record.
#[cfg(target_os = "linux")]
pub mod package_repair_report;

/// What a repair reads and is asked:
///  the person's switches,
/// what the process offers,
/// and the request that holds both.
pub mod package_repair_request;

/// The request a prewarm record carries when its work is a Cargo look before any filling.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_look_request;

/// The command a person runs to finish a toolchain repair,
/// which the repair and the notice of a relink given up on both print.
pub mod the_commands_a_repair_prints;

/// Whether a directory a repair deletes from or writes in is inside the worktree it serves,
/// once its links are followed.
pub mod package_repair_touches_only_its_own_worktree;

/// What one workspace's build state needs in the new worktree,
/// decided from what the disk holds.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_build_state_plan;

/// The part of a repair that only the program can do:
/// the commit service's hand-over of a relink record,
/// its hand-over of the filling of a new worktree's build directories,
/// and the notice a given-up relink leaves.
#[cfg(target_os = "linux")]
pub mod package_repair_the_programs_own_part;

/// The toolchain repair of a new worktree:
/// rebuild the links and launchers that name another checkout's lock.
#[cfg(target_os = "linux")]
pub mod package_repair_toolchain;

/// The repair of one Cargo workspace:
/// plan,
/// hand the filling over,
/// clean what is already here.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_one_workspace;

/// The jobs of one workspace's metadata read and repair.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_cargo_jobs;

/// What the Cargo repair does with a package's failed metadata read:
/// pass it over when the file system answers that the source manifest refuses the same way,
/// ask the source checkout once when that cannot be told,
/// and keep the notice with a real member when the source reads it.
#[cfg(target_os = "linux")]
pub(super) mod package_repair_cargo_source_failure;

/// Which manifest directories are settled before the answer and which configuration groups go to the service.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_cargo_look_split;

/// The repair or plan of the workspaces in one list of manifest directories.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_directories;

/// The Cargo repair of a new worktree:
/// clone external build state,
/// then clean the worktree's own crates.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo;

/// The pnpm repair of a new worktree:
/// relink the copied `node_modules` offline against the frozen lockfile.
#[cfg(target_os = "linux")]
pub mod package_repair_pnpm;

/// The relink of a worktree's copied package state as the add itself runs it:
/// which tools it needs,
/// each tool's run here,
/// and the lines the add answers for them.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_here;

/// The words a person reads about a relink that was given up on,
/// and the commands that finish the job by hand.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_words;

/// The repair of a new worktree's package-manager state after a rung filled it and the ignored files were copied.
#[cfg(target_os = "linux")]
pub mod package_repair;
