//! What:
//!  Package-manager and toolchain repair after a worktree is created.
//! Why:
//!  Repair runs after worktree creation and has its own report.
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
//! - `package_repair_prewarm.rs`:
//!   the hand-over of a new worktree's Cargo build directories to the commit service,
//!   so the add does not wait for the clone that fills them.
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
//! - `package_repair_cargo_hand_over.rs`:
//!   the hand-over of the filling of a new worktree's build directories to the commit service,
//!   and the one line the add answers for it.
//! - `package_repair_cargo_clean_arguments.rs`:
//!   the arguments of the clean,
//!   and the command a person can run instead.
//! - `package_repair_tree_clone_entries_and_places.rs`:
//!   what a walk of the source finds,
//!   what a clone made,
//!   and which places its steps take.
//! - `package_repair_tree_clone_walk.rs`:
//!   the walk,
//!   the destination's directories,
//!   and the modes they take last.
//! - `package_repair_tree_clone_placing.rs`:
//!   placing one entry of a clone and one slice of its entries.
//! - `package_repair_tree_clone.rs`:
//!   cloning one directory tree with its modes,
//!   times and links,
//!   for the build state Cargo keeps outside a worktree.
//! - `package_repair_prewarm_job_filling.rs`:
//!   the answers package repair prewarm job filling holds.
//! - `package_repair_prewarm_job.rs`:
//!   the service's drain of one filling record:
//!   the workspaces it names,
//!   and whether the worktree is still one this repository registers.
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
//! - `package_repair_toolchain_launcher_records.rs`:
//!   the launcher records of a worktree's launcher directory,
//! - `package_repair_touches_only_its_own_worktree.rs`:
//!   whether a directory a repair deletes from or writes in is inside the worktree it serves,
//!   once its links are followed.
//! - `package_repair_cargo_build_state_plan.rs`:
//!   what one workspace's build state needs in the new worktree,
//!   decided from what the disk holds.
//! - `package_repair_cargo_one_workspace.rs`:
//!   the repair of one Cargo workspace:
//!   plan,
//!   hand the filling over,
//!   clean what is already here.
//! - `package_repair_cargo_jobs.rs`:
//!   the answers package repair cargo jobs holds.
//! - `package_repair_the_programs_own_part.rs`:
//!   the part of a repair that only the program can do:
//!   the commit service's hand-over of a relink record,
//!   its hand-over of the filling of a new worktree's build directories,
//!   and the notice a given-up relink leaves.
//! - `package_repair_cargo.rs`:
//!   the Cargo repair of a new worktree:
//!   clone external build state,
//!   then clean the worktree's own crates.
//! - `package_repair_pnpm.rs`:
//!   the pnpm repair of a new worktree:
//!   relink the copied `node_modules` offline against the frozen lockfile.
//! - `package_repair_toolchain_copy_removal.rs`:
//!   the removal of the launcher records,
//!   and the launchers beside them,
//! - `package_repair_toolchain_install.rs`:
//!   the answers package repair toolchain install holds.
//! - `package_repair_toolchain.rs`:
//!   the toolchain repair of a new worktree:
//!   rebuild the links and launchers that name another checkout's lock.
//! - `package_repair_relink_here.rs`:
//!   the relink of a worktree's copied package state as the add itself runs it.
//! - `package_repair_relink_words.rs`:
//!   the words a person reads about a relink that was given up on,
//!   and the commands that finish the job by hand.
//! - `package_repair_relink_record.rs`:
//!   the record one worktree's relink is queued as,
//!   and the tools it may ask for.
//! - `package_repair_relink_work_item.rs`:
//!   the work item that record becomes,
//!   its object name,
//!   and the add's own directories a relative search path is read from.
//! - `package_repair_relink.rs`:
//!   the hand-over of a new worktree's copied package state to the commit service,
//!   so the add does not wait for pnpm's relink or the toolchain install.
//! - `package_repair_relink_failure.rs`:
//!   why a relink's last try failed,
//!   kept until the record settles or the notice quotes it.
//! - `package_repair_relink_job_worktree_proof.rs`:
//!   what a delayed relink proves about the worktree its record names,
//!   before that record's first tool and before every tool after it.
//! - `package_repair_relink_notice.rs`:
//!   where the notice a relink given up on leaves waits,
//!   how it is written,
//!   and the lines a later command in that worktree shows of it.
//! - `package_repair_relink_hand_over.rs`:
//!   the program's own part of a worktree's relink:
//!   the record and its wake,
//!   the line for a record the service took,
//!   and the value the library asks it through.
//! - `package_repair_relink_job.rs`:
//!   the service's relinking of that state:
//!   each tool's own frozen install in the worktree,
//!   run after the add returned.
//!
//! - `package_repair.rs`:
//!   the repair of a new worktree's package-manager state after a rung filled it and the ignored files were copied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repair/index.ts: one `export * from './file'` per module below.
//! ```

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

/// The steps one repair measures,
/// with how long each of them took.
#[cfg(target_os = "linux")]
pub mod package_repair_step_times;

/// What a worktree repair prints:
/// one line for success,
/// one plain line per repair that could not finish,
/// and the steps it measured for its caller to record.
#[cfg(target_os = "linux")]
pub mod package_repair_report;

/// What a walk of the source finds,
/// what a clone made,
/// and which places its steps take.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_entries_and_places;

/// The walk,
/// the destination's directories,
/// and the modes they take last.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_walk;

/// Placing one entry of a clone and one slice of its entries.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone_placing;

/// Cloning one directory tree with its modes,
/// times and links,
/// for the build state Cargo keeps outside a worktree.
#[cfg(target_os = "linux")]
pub mod package_repair_tree_clone;

/// The pnpm repair of a new worktree:
/// relink the copied `node_modules` offline against the frozen lockfile.
#[cfg(target_os = "linux")]
pub mod package_repair_pnpm;

/// What one workspace's build state needs in the new worktree,
/// decided from what the disk holds.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_build_state_plan;

/// The arguments of the clean the Cargo repair runs,
/// and the command a person can run instead of one that failed.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_clean_arguments;

/// The repair of one Cargo workspace:
/// plan,
/// hand the filling over,
/// clean what is already here.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo_one_workspace;

/// The part of a repair that only the program can do:
/// the commit service's hand-over of a relink record,
/// its hand-over of the filling of a new worktree's build directories,
/// and the notice a given-up relink leaves.
#[cfg(target_os = "linux")]
pub mod package_repair_the_programs_own_part;

/// The Cargo repair of a new worktree:
/// clone external build state,
/// then clean the worktree's own crates.
#[cfg(target_os = "linux")]
pub mod package_repair_cargo;

/// One workspace whose build state the service fills or cleans,
/// and the one text a record carries its entries in.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_entry;

/// The hand-over of a new worktree's Cargo build directories to the commit service,
/// so the add does not wait for the clone that fills them.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm;

/// The hand-over of the filling of a new worktree's build directories to the commit service,
/// and the one line the add answers for it,
/// which the program's own part of the repair delegates to.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_cargo_hand_over;

/// The names one filling of a workspace works in,
/// the two variables a clean is given,
/// and the marker that proves them this job's.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_names;

/// The add's own move of the worktree's copied build state,
/// under that marker.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_staged_state;

/// The clone,
/// the clean and the publish of one workspace's build directory.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job_filling;

/// The service's drain of one filling record:
/// the workspaces it names,
/// and whether the worktree is still one this repository registers.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job;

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

/// The record one worktree's relink is queued as,
/// and the tools it asks for by name.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_record;

/// The work item that record becomes,
/// its object name,
/// and the add's own directories a relative search path is read from.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_work_item;

/// The hand-over of a new worktree's copied package state to the commit service,
/// so the add does not wait for pnpm's relink or the toolchain install.
#[cfg(target_os = "linux")]
pub mod package_repair_relink;

/// The service's relinking of that state:
/// each tool's own frozen install in the worktree,
/// run after the add returned.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_job;

/// What a delayed relink proves about the worktree its record names,
/// before that record's first tool and before every tool after it.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_job_worktree_proof;

/// Why a relink's last try failed,
/// kept until the record settles or the notice quotes it.
pub mod package_repair_relink_failure;

/// Where the notice a relink given up on leaves waits,
/// how it is written,
/// and the lines a later command in that worktree shows of it.
pub mod package_repair_relink_notice;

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

/// Whether a directory a repair deletes from or writes in is inside the worktree it serves,
/// once its links are followed.
pub mod package_repair_touches_only_its_own_worktree;

/// The Cargo workspaces of a new worktree:
/// what `cargo metadata --no-deps` says about one,
/// and the order and uniqueness of the workspaces found.
pub mod package_repair_cargo_workspaces;

/// The command a person runs to finish a toolchain repair,
/// which the repair and the notice of a relink given up on both print.
pub mod the_commands_a_repair_prints;

/// The toolchain repair of a new worktree:
/// rebuild the links and launchers that name another checkout's lock.
#[cfg(target_os = "linux")]
pub mod package_repair_toolchain;

/// The program's own part of a worktree's relink:
/// the record and its wake,
/// the line for a record the service took,
/// and the value the library asks it through.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_hand_over;

/// The repair of a new worktree's package-manager state after a rung filled it and the ignored files were copied.
#[cfg(target_os = "linux")]
pub mod package_repair;

/// What a repair reads and is asked:
///  the person's switches,
/// what the process offers,
/// and the request that holds both.
pub mod package_repair_request;
