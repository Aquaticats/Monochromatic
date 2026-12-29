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
//! - `package_repair_cargo_lock_names.rs`:
//!   the names a displaced lock's bytes are kept under.
//! - `package_repair_cargo_lock_keeping_the_bytes.rs`:
//!   the copy that survives the clean,
//!   and the staging of the checked-out bytes beside them.
//! - `package_repair_cargo_lock_never_replacing.rs`:
//!   putting the checked-out lock back without replacing a file nobody kept.
//! - `package_repair_cargo_lock.rs`:
//!   the reading of `Cargo.lock` before a clean and its restoring afterwards.
//! - `package_repair_prewarm_entry.rs`:
//!   one workspace whose build state the service fills or cleans,
//!   and the one text a record carries its entries in.
//! - `package_repair_prewarm_job_names.rs`:
//!   the names one filling of a workspace works in,
//!   the two variables a clean is given,
//!   and the marker that proves them this job's,
//! - `package_repair_prewarm_job_staged_state.rs`:
//!   the answers package repair prewarm job staged state holds.
//! - `package_repair_start_gate.rs`:
//!   the gate a started child waits at before its own `exec`,
//!   its report,
//!   and the stop of the group it leads.
//! - `package_repair_start.rs`:
//!   the bounded start of one package-manager program for a worktree repair,
//!   run off the runtime's workers,
//!   and the stop of a child that appears after the bound.
//! - `package_repair_command_answers.rs`:
//!   the command one tool run is asked for,
//!   the two bounds it runs under,
//!   how it ended,
//!   and what it left.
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
//! - `package_repair_cargo_build_dir_config_reading.rs`:
//!   one Cargo configuration file's two build-directory path values.
//! - `package_repair_cargo_build_dir_config.rs`:
//!   where Cargo's configuration files and environment say its build directory is.
//! - `package_repair_cargo_build_dir_placement.rs`:
//!   whether one workspace's build directory lies inside the new worktree,
//!   read without starting Cargo.
//! - `package_repair_cargo_look_request.rs`:
//!   the request a prewarm record carries when its work is a Cargo look before any filling.
//! - `package_repair_tree_clone_open_files.rs`:
//!   the share of the process open-file limit every tree clone holds together.
//! - `package_repair_tree_clone_entries_and_places.rs`:
//!   what a walk of the source finds,
//!   what a clone made,
//!   and which places its steps take.
//! - `package_repair_prewarm_job_lock_packages.rs`:
//!   the package names and name-version pairs a worktree's `Cargo.lock` lists.
//! - `package_repair_prewarm_job_unit_fingerprint.rs`:
//!   the fingerprint fields that identify a unit and those that make an older result unusable.
//! - `package_repair_prewarm_job_newest_unit_folders.rs`:
//!   the choice of the unit folders a filling leaves out for every profile and package.
//! - `package_repair_prewarm_job_what_the_clone_leaves_out.rs`:
//!   which folders of a source build directory a filling does not clone.
//! - `package_repair_tree_clone_walk.rs`:
//!   the walk,
//!   the destination's directories,
//!   and the modes they take last.
//! - `package_repair_tree_clone_cmake_cache.rs`:
//!   removing from a clone a CMake cache that names another folder.
//! - `package_repair_tree_clone_placing.rs`:
//!   placing one entry of a clone and one slice of its entries.
//! - `package_repair_tree_clone.rs`:
//!   cloning one directory tree with its modes,
//!   times and links,
//!   for the build state Cargo keeps outside a worktree.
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
//! - `what_pwsh_reads_differently_and_the_note_about_it.rs`:
//!   which characters pwsh takes for quotes,
//!   and the sentence a printed command gets that is not for pwsh.
//! - `quoting_bytes_for_a_shell_command.rs`:
//!   the one spelling of a path or a word inside a command a person reads,
//!   which every file of this folder that prints a command asks for.
//! - `package_repair_cargo_clean_arguments.rs`:
//!   the arguments of the clean,
//!   and the command a person can run instead.
//! - `package_repair_prewarm_job_what_a_filling_answers.rs`:
//!   what the filling of a build directory answers,
//!   and the words about a clean that stopped.
//! - `package_repair_prewarm_job_filling.rs`:
//!   the answers package repair prewarm job filling holds.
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
//!   what the Cargo repair asks the source checkout when a copied package's metadata fails,
//!   and the notice or journal line it answers.
//! - `package_repair_cargo_directories.rs`:
//!   repairs or plans the workspaces in one list of manifest directories.
//! - `package_repair_cargo.rs`:
//!   the Cargo repair of a new worktree:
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

/// The steps one repair measures,
/// with how long each of them took.
#[cfg(target_os = "linux")]
pub mod package_repair_step_times;

/// The runner that does one job for every item of a list on several threads.
pub mod package_repair_cargo_concurrent;

/// The names a displaced lock's bytes are kept under.
pub mod package_repair_cargo_lock_names;

/// The copy that survives the clean,
/// and the staging of the checked-out bytes beside them.
pub mod package_repair_cargo_lock_keeping_the_bytes;

/// Putting the checked-out lock back without replacing a file nobody kept.
pub mod package_repair_cargo_lock_never_replacing;

/// The reading of `Cargo.lock` before a clean and its restoring afterwards.
pub mod package_repair_cargo_lock;

/// One workspace whose build state the service fills or cleans,
/// and the one text a record carries its entries in.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_entry;

/// The names one filling of a workspace works in,
/// the two variables a clean is given,
/// and the marker that proves them this job's.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_names;

/// The add's own move of the worktree's copied build state,
/// under that marker.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_staged_state;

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

/// The command one tool run is asked for,
/// the two bounds it runs under,
/// how it ended,
/// and what it left.
#[cfg(target_os = "linux")]
pub mod package_repair_command_answers;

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

/// One Cargo configuration file's two build-directory path values.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_cargo_build_dir_config_reading;

/// Where Cargo's configuration files and environment say its build directory is.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_build_dir_config;

/// Whether one workspace's build directory lies inside the new worktree,
/// read without starting Cargo.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_build_dir_placement;

/// The request a prewarm record carries when its work is a Cargo look before any filling.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_look_request;

/// The share of the process open-file limit every tree clone holds together.
pub mod package_repair_tree_clone_open_files;

/// What a walk of the source finds,
/// what a clone made,
/// and which places its steps take.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_entries_and_places;

/// The package names and name-version pairs a worktree's `Cargo.lock` lists.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_lock_packages;

/// The fingerprint fields that identify a unit and those that make an older result unusable.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_unit_fingerprint;

/// The choice of the unit folders a filling leaves out for every profile and package.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_newest_unit_folders;

/// Which folders of a source build directory a filling does not clone,
/// because no build in the new worktree could use them.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_what_the_clone_leaves_out;

/// The walk,
/// the destination's directories,
/// and the modes they take last.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_walk;

/// Removing from a clone a CMake cache that names another folder.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_cmake_cache;

/// Placing one entry of a clone and one slice of its entries.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_placing;

/// Cloning one directory tree with its modes,
/// times and links,
/// for the build state Cargo keeps outside a worktree.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone;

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

/// What pwsh reads differently in a printed command,
/// and the sentence about it.
#[cfg(target_os = "linux")]
pub mod what_pwsh_reads_differently_and_the_note_about_it;

/// Quoting of bytes printed inside a shell command for a person to run.
#[cfg(target_os = "linux")]
pub mod quoting_bytes_for_a_shell_command;

/// The arguments of the clean the Cargo repair runs,
/// and the command a person can run instead of one that failed.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_clean_arguments;

/// What the filling of one new worktree's build directory answers.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_what_a_filling_answers;

/// The clone,
/// the clean and the publish of one workspace's build directory.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_filling;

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
/// ask the source checkout once,
/// pass the package over when it fails the same way there,
/// and keep the notice with a real member when the source reads it.
#[cfg(target_os = "linux")]
pub(super) mod package_repair_cargo_source_failure;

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
