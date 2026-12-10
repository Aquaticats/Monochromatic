//! What:
//!  Internal native monochromatic-git-policy-cli implementation,
//!  not yet the production executable.
//! Why:
//!  The Rust rewrite preserves Git's own argument,
//!  repository and transaction semantics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Internal modules used by the forthcoming native entry point and consumer verification.
//! ```
//!
//! Layout:
//!  Every folder below is one subsystem,
//!  and its `mod.rs` declares the modules inside it.
//!  A file names the folder and the module it reaches (`crate::<folder>::<module>`),
//!  and this root re-exports nothing.
//!  `README.md` ("Source layout") says where a new file belongs.

/// The crate's own name, so a file both this library and the executable's test target compile by
/// `#[path]` can spell a library path once and have it resolve in both crates.
/// Why not `crate::`:
///  the executable's target reads `crate::` as its own crate, and `git_policy_cli::` names the
///  library there; this alias makes the same word name the library here too.
///  An alias is no re-export: it publishes nothing, and no `use` statement joins an index file.
extern crate self as git_policy_cli;

//region What one command and its policies do

/// What one invocation does from arguments to Git:
///  the decision,
///  real Git resolution,
///  forwarding,
///  startup and management words.
pub mod invocation;

/// Reading and validating `monochromatic-git-policy-cli.config.jsonc` and the Git configuration one invocation is judged by.
pub mod config;

/// Per-command handling:
///  the option grammar of each Git command the wrapper understands,
///  and the rules that rewrite,
///  refuse or hint at a command.
pub mod command;

/// The engine that runs the shipped policies,
///  the built-in checks it runs,
///  the version-bump check,
///  and the list of checks every commit runs.
pub mod running_every_check_in_order;

/// What a commit would save,
///  read, scanned,
///  and corrected into the private index.
pub mod reading_what_a_commit_would_save;

/// The words typed after `git`,
///  read the way Git reads them,
///  and the words meant only for this wrapper.
pub mod understanding_the_git_command_you_typed;

/// Exact repository path bytes,
///  the library `safe-file-saving`’s first folder while it still lives here.
pub mod safe_file_saving;

/// The `markdown/autofix` policy and its in-process linter.
pub mod markdown;

/// The dependent-version policy:
///  manifest and import facts,
///  the release plan and the policy over them.
pub mod dependent_version;

/// The standards-review shadow run:
///  its request,
///  the patch it covers,
///  its one HTTPS call and the result it appends.
pub mod standards_review;

//endregion

//region The commit path and the resident commit service

/// The wrapper's commit path:
///  arguments,
///  preparation,
///  convergence,
///  conclusion and timing.
pub mod commit;

/// The shadow repository and the replay of captured changes onto it.
pub mod shadow;

/// Durable transaction state:
///  owner records,
///  journal,
///  phases and recovery.
pub mod transaction;

/// What the commit service does to land a commit:
///  the serialized step,
///  the index lock hold,
///  preparation,
///  replay and after-commit work.
pub mod landing;

/// The resident commit service:
///  protocol,
///  server,
///  client,
///  journal,
///  provisioning and logging.
pub mod service;

/// The references the wrapper keeps commits on,
///  and the pruning that bounds them by age and by size.
pub mod kept_references;

//endregion

//region Pushes, merges and conflicts

/// Pushes:
///  the automatic push after a commit,
///  manual push handling,
///  bounded Git queries,
///  retries and progress watching.
pub mod push;

/// Git LFS support:
///  pre-push planning,
///  pointer scanning and bounded uploads.
pub mod lfs;

/// Merges:
///  the word-level second pass,
///  isolated merges and pull handling.
pub mod merge;

/// Conflict handling around commits and checkouts:
///  side flags,
///  the folder a saved copy goes into and leftover markers.
pub mod conflict;

//endregion

//region Worktrees, filesystems and reports

/// Worktree commands:
///  add,
///  remove,
///  clean,
///  convert,
///  trash,
///  snapshots and the placement ladder.
pub mod worktree;

/// Copying the ignored state of a linked worktree into a new one,
///  with staging,
///  journal and recovery.
pub mod worktree_copying;

/// The descriptor attach of a ZFS worktree clone's mount:
///  the walk,
///  the recorded identities,
///  the post-attach check,
///  the rollback and the parent-adoption decision.
/// It is Linux only,
/// like every module it builds on:
/// `openat2`,
/// `flock` and `/proc/self/fdinfo` are the kernel's own.
#[cfg(target_os = "linux")]
pub mod worktree_clone_mount;

/// The protocol between the account's wrapper and the root-run clone-mount
/// handler:
///  the durable mount intent,
///  the clone-local sweep nudge,
///  the receipts under `/run`,
///  the readiness record,
///  and the wrapper's wait for a matching receipt.
/// The wrapper and the root modes it carries both read it,
///  so the two read one grammar,
///  and it is Linux only,
///  like the directory-relative calls its receipts use.
#[cfg(target_os = "linux")]
pub mod worktree_clone_mount_protocol;

/// The clone-mount route's event filter,
/// which plan step 19 builds ahead of the dispatch that calls it:
///  the pool and dataset one ZED delivery carries,
///  the two names the route's clone parent has,
///  and the decision that drops every history event which is not about the
///  parent or a dataset below it.
/// No command reaches it in this release:
///  step 19's wiring calls it at the head of the handler's dispatch.
#[cfg(target_os = "linux")]
pub mod worktree_clone_mount_event_filter;

/// The clone-mount route's merge device,
/// which plan step 19 builds ahead of the sweep entry that would call it:
///  the one root-owned folder under `/run`,
///  the route-wide run claim of one event-driven pass,
///  the mark a trigger writes when it asked for a pass,
///  the one extra pass that mark buys,
///  and every line the device answers with.
/// The pass budget and its number are plan step 22's,
/// so nothing here reads or writes one.
/// No command reaches it in this release:
///  step 19's wiring calls its taker at the entry of the default sweep.
#[cfg(target_os = "linux")]
pub mod worktree_clone_mount_sweep_merge;

/// The unmount half of the ZFS worktree clone route:
///  one removal's staging folder under the account's `~/.cache`,
///  the record beside it,
///  the `user-cache` pin,
///  the identity comparisons,
///  the rollback and the checked reattach.
/// It is Linux only,
/// like the mount calls it makes.
#[cfg(target_os = "linux")]
pub mod worktree_clone_unmount;

/// The snapshot half of a ZFS worktree clone's removal:
///  the verified set submitted as one `ZFS_IOC_DESTROY_SNAPS` request that
///  names no `defer` key,
///  the kernel's per-name outcome kept,
///  the skip for an empty set,
///  and the split by largest fitting prefix against a budget the caller passes
///  in.
/// It is Linux only,
/// like the `/dev/zfs` requests it sends,
/// and the removal a person's `git worktree remove` runs calls it
/// (`removal_command_path.rs`).
#[cfg(target_os = "linux")]
pub mod worktree_clone_snapshot_batch;

/// The registration half of the ZFS add route:
///  the add's claim and durable binding record,
///  the two snapshot inventories,
///  the managed Git lock's sentence,
///  the finder and the recipe for what a kill inside Git's add left,
///  the add's read of a removal's plan,
///  and the command each resume state names.
/// It is Linux only,
/// like the `worktrees` scan and the descriptor-relative removals it makes.
#[cfg(target_os = "linux")]
pub mod worktree_clone_binding_record;

/// The execution half of the ZFS add route:
///  the gate,
///  the preflight,
///  the claim,
///  Git's locked add,
///  the scan,
///  the snapshot and clone,
///  the mount,
///  the frozen proof,
///  the fill and the resume a later add makes.
/// It is Linux only,
/// like the descriptor walks and the pool calls it makes.
#[cfg(target_os = "linux")]
pub mod worktree_clone_add_route;

/// The account companion's group drop as `doctor` reports it:
///  one probe of this host and the line a skipped drop prints.
/// It is Linux only,
///  like the user namespace it makes.
#[cfg(target_os = "linux")]
pub mod group_drop_report;

/// The deferred-origin checks of a ZFS worktree clone's removal:
///  the one verdict function a removal calls before the first snapshot request and
///  again before the head destroy,
///  the look the lineage proof makes before anything is taken down,
///  and the words a refusal prints.
/// Plan step 15's piece,
/// and the removal a person's `git worktree remove` runs calls it before each
/// destroy.
/// It is Linux only,
///  like the two reads it makes through the binding.
#[cfg(target_os = "linux")]
pub mod worktree_removal_deferred_origin_check;

/// The managed Git lock's life after the add wrote it:
///  the states `doctor` and the removal tell apart,
///  the write that puts a lost lock back,
///  and the release the registration-cleanup step makes after the clone is proven gone.
/// The add,
///  the removal's own settle and `doctor`'s checks read it;
///  the registration-cleanup step plan step 13 describes is not built.
/// It is Linux only,
///  like the descriptor-relative release it makes.
#[cfg(target_os = "linux")]
pub mod worktree_clone_managed_lock;

/// The removal-side half of the ZFS worktree route:
///  the lineage proof a removal makes before its first delete,
///  the clone inventory and the decided bookmark rule,
///  the persisted destruction plan with its two-stage reader,
///  the removal's `unmount` intent and verified answer,
///  and the names it prints as lost.
/// Plan step 14's piece,
/// and the order it holds is what a person's `git worktree remove` runs
/// (`removal_command_path.rs`).
/// It is Linux only,
/// like the pool reads and the folder modes it checks.
#[cfg(target_os = "linux")]
pub mod worktree_clone_removal_proof_and_plan;

/// Plan step 17's piece,
/// reached two ways in this release:
/// the management grammar's `cancel-worktree-removal` word,
/// and the removal's own stop points,
/// which ask it through the removal's seam.
/// It is Linux only,
/// like the mount table and the claim it reads.
#[cfg(target_os = "linux")]
pub mod worktree_clone_removal_cancel;

/// The management grammar's two ZFS route words,
/// `cancel-worktree-removal <slot>` and `settle-worktree-clone-record`,
/// and the answer each prints:
/// the place an invocation runs in,
/// the pool a command reads when a read first needs one,
/// the reversing request a cancellation files,
/// and each command's statuses and streams.
/// The grammar of the `invocation` module parses the words and dispatches them here,
/// and the two commands are reached through no other path in this release.
/// It is deliberately not `pub mod`:
/// these are the wrapper's own two commands,
/// and nothing here is a name a release owes another crate,
/// so the published surface and its list of names stay as they were.
/// It is Linux only,
/// like the pool and the mount table both commands read.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_clone_cancel_and_settle_commands;

/// The record that carries an origin snapshot's cleanup past the clone and the registration:
/// its folder,
/// its name grammar,
/// its lines and states,
/// its bound,
/// the identity proof one attempt makes,
/// and the look the worktree commands make at it.
/// Built ahead of the plan's order:
/// the removal's own origin step publishes and attempts the record,
/// and the look the five worktree commands make is reached from no command yet.
/// It is Linux only,
/// like the pool reads and the folder modes it checks.
#[cfg(target_os = "linux")]
pub mod worktree_clone_origin_cleanup;

/// The finish pass that removes a destruction plan whose head is `gone`,
///  settles the Git registration it names,
///  removes the binding's files and then the plan,
///  and releases the slot's claim last.
/// Plan step 16's piece,
///  and a forwarded command runs it before its own work
///  (`wrapped_command_notices_snapshots_and_manual_push.rs`).
/// It is Linux only,
///  like the claim,
/// the pool reads and the folder modes it checks.
#[cfg(target_os = "linux")]
pub mod worktree_clone_removal_finish_pass;

/// The programs a machine's start and shutdown run to reconnect worktree clones, the dataset the checkout sits on,
/// and what a program reads from a machine or writes to one: the per-person service manager over the session bus,
/// the errno and reason words a status line carries, a Git settings file's text,
/// the directory a `.git` pointer file names, a review's credential, the limits of the saved copies,
/// and the name a worktree's commit helper answers to.
#[cfg(target_os = "linux")]
pub mod the_programs_a_machine_start_runs_and_the_dataset_it_reads;

/// What one root run does about the checkout's mount propagation:
///  the check that the mount passes no mounts on,
///  the set that makes it private through the descriptor it verified,
///  the read that proves the set,
///  the report of the shared mounts beneath the checkout,
///  and the root-owned record of the answer.
/// Plan step 19's piece,
/// reached by the two modes that decide about attaches:
/// `boot-reconcile` and the default sweep call it at their head,
/// after each reads the configuration and before either reads a clone's intent.
/// It is Linux only,
/// like the `statmount(2)`,
/// `mount_setattr(2)` and `/proc/self/mountinfo` calls it makes.
#[cfg(target_os = "linux")]
pub mod checkout_propagation;

/// The immutable covered entry of the checkout's underlay:
///  what the kernel says about the entry at the checkout path and its parent,
///  why a reading is refused,
///  and the protected,
///  unprotected or unproven answer a boot takes before it
///  attaches a clone or trusts a reimported or rolled-back checkout.
/// Plan step 19's piece,
/// read by the sweep's head before its first attach:
/// `sweep_covered_entry.rs`'s verdict,
/// called from `sweep_preconditions.rs`'s `complete_with_entry` after the facts admit.
/// It is Linux only,
/// like the `statx(2)` attributes it reads.
#[cfg(target_os = "linux")]
pub mod the_dataset_the_checkout_sits_on;

/// The settling command a state a resume meets names,
/// which this release's management grammar admits:
///  its grammar and the two values a person confirms,
///  its six reads in the design's order,
///  its two modes over the records and the registration,
///  and its refusal.
/// The grammar's `settle-worktree-clone-record` word runs it,
/// and no other path does.
/// It is Linux only,
/// like the record modes and the pool reads it makes.
#[cfg(target_os = "linux")]
pub mod worktree_clone_record_settling;

/// What one worktree-clone slot is,
///  read without changing anything:
///  a known unmounted clone,
///  a pending add,
///  a pending removal,
///  a mounted managed clone,
///  a slot the route holds nothing in,
///  or a state no reading proves,
///  and the report of the slot,
///  its dataset and the one next safe action.
/// It reads the add's binding record,
///  the removal's plan folder,
///  the clone's mount intent and this process's mount table,
///  and it is Linux only,
///  like the mount table it reads.
#[cfg(target_os = "linux")]
pub mod worktree_clone_slot_state;

/// The refusal of `git worktree move` for a slot a managed clone is bound to,
///  mounted or not,
///  and the sentence that says why the slot is fixed.
/// The step that wires `worktree move` calls it;
///  no wrapper command reaches it yet,
///  and it is Linux only,
///  like the record it reads.
#[cfg(target_os = "linux")]
/// Makes a worktree as a ZFS clone of the checkout, mounts and unmounts the clone's folder, and keeps the slot records, receipts and mount-table reads every step of that route goes through.
pub mod making_and_mounting_a_worktree_clone;

/// The underlay pointer the add keeps for `git worktree prune`,
///  independent of the clone's own pointer:
///  what it says against the bytes the record holds,
///  the one write that puts it back,
///  and the pass a prune runs before Git starts.
/// It is Linux only,
///  like the record and the mount table it reads.
#[cfg(target_os = "linux")]
pub mod worktree_clone_prune_pointer;

/// The watches a clone's mount leaves blind:
///  whether the slot still names the directory its registration recorded,
///  and the sentence that names the editor watcher and the fsmonitor daemon a
///  person must reopen.
/// Plan step 21 builds it,
///  and the add's end calls it once the clone's fill is verified.
/// It is Linux only,
///  like the identity it reads.
#[cfg(target_os = "linux")]
pub mod worktree_clone_watch_rebinding;

/// The report of a damaged link between a worktree and its Git registration:
///  what was found,
///  what is kept,
///  what a repair can and cannot restore,
///  and the one next safe command,
///  read live for one slot.
/// It is Linux only,
///  like the record and the mount table it reads.
#[cfg(target_os = "linux")]
pub mod worktree_clone_link_repair;

/// The ZFS datasets this process's own mount table shows mounted,
///  and the design names the route finds the checkout,
///  its container and the probe dataset by when the configuration leaves an
///  entry out.
/// The wrapper and the root modes both read it,
///  and neither may read the other's folder,
///  so it sits above both,
///  and it is Linux only,
///  like the table it reads.
#[cfg(target_os = "linux")]
pub mod zfs_mounted_dataset;

/// The ZFS route's root modes:
///  the one start name and the group word,
///  the mode grammar,
///  the paths one root-owned build serves,
///  the modes whose plan steps have not landed,
///  the administrator's parent adoption,
///  the checkout record and the nested dataset placed under it.
/// They are modes of this one executable,
///  so they are named through this path rather than a glob re-export:
///  the modes' words (`root_modes_name`,
/// `run`,
/// the install paths) belong to the handler,
///  and no old flat path of the wrapper names them.
/// It is Linux only,
/// like the module it builds on.
#[cfg(target_os = "linux")]
pub mod worktree_clone_mount_handler;

/// Plan step 19's shutdown pass over the managed clone mounts,
///  run from the installed places:
///  withdraw this boot's readiness,
///  close admission to new attaches,
///  and unmount only the mounts this boot verified,
///  without changing durable intent.
/// `zfs-root shutdown-unmount` runs it
///  (`worktree_clone_mount_handler/shutdown_unmount_mode.rs` calls `run_the_pass` with the installed places,
///  the live store and the pool),
///  and the gate's `ExecStopPost` runs that mode.
/// It is Linux only,
/// like the mounts and `/proc` files it reads.
#[cfg(target_os = "linux")]
pub mod worktree_clone_shutdown_unmount_pass;

/// The root handler's all-namespace holder scan of one ZFS clone:
///  the live tasks grouped by mount namespace,
///  one mount table read per namespace,
///  the exact ZFS source match,
///  the managed attach a standing `unmount` intent sets aside,
///  and the result that names the holders,
///  the reads it could not complete,
///  and the GUID and nonce it answers under.
/// The plan's step 16 consumes the result before each snapshot-destroy request
///  and before the head destroy,
///  and step 18 reports its holders,
/// and it is Linux only,
/// like the `/proc` files it reads.
#[cfg(target_os = "linux")]
pub mod clone_holder_scan;

/// The forced arm of a ZFS worktree clone's removal:
///  who the command's caller and its session are,
///  the protected set a forced removal never ends,
///  what it may do to each kind of holder and what it refuses,
///  the reads it makes before its first act and change,
///  and every word it answers with.
/// Plan step 17 builds it ahead of the removal's cut,
///  and its table has one caller of its own
///  (`the_holders_a_force_ends.rs`),
///  which asks it what each holder's kind owes and makes no ending.
/// A person's command reaches that caller:
///  the executable builds the arm and threads it down every frame of the removal's own command path,
///  and the seam it is threaded through lives in `foundation`
///  (`the_parts_that_run_as_root_and_the_scans_they_make/the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam/the_holders_a_forced_removal_hands_over.rs`),
///  because the removal's folder may not use this one,
///  which already uses the removal's folder for its plan's shapes.
/// Two forces are the count that reaches the arm and one force or none never does,
///  so a person's two-force command stops at the arm's sentence,
///  no sentence offers the flag as a way to end what holds a clone,
///  and the endings themselves are the rounds still owed.
/// Its waits have values,
///  and no signal,
///  no stop of a unit and no unmount is asked from one.
/// It is Linux only,
/// like the `/proc` reads,
///  the pidfds and the mount calls it would make.
#[cfg(target_os = "linux")]
pub mod worktree_clone_forced_removal;

/// The mount-namespace read two of the wrapper's scans share:
///  every live task grouped by the kernel's own namespace identity,
///  one mount table read per namespace,
///  and the exact ZFS source match.
/// It is shared by the root start probe and the root handler's holder scan,
///  so the two cannot disagree about what a mount of one dataset is,
/// and it is Linux only,
/// like the `/proc` files it reads.
#[cfg(target_os = "linux")]
pub mod mount_namespace_scan;

/// The root start probe the kernel-release answer asks for:
/// the private namespace and the scratch tmpfs,
/// the exclusive attach,
/// the holder in a second namespace,
/// the move and the unmount from a second process,
/// the record under `/run` and the mode's one deadline.
/// It sits beside the gate and replaces none of it,
/// and it is Linux only,
/// like the mount calls it makes.
#[cfg(target_os = "linux")]
pub mod start_probe;

/// The start-time ZFS compatibility gate the root-run handler runs before its
///  first ioctl:
/// the qualified target,
/// the device,
/// the module's identity,
/// the binding's layout comparison,
/// the per-process verdict and the words a person reads.
/// It is Linux only,
/// like the binding it calls.
#[cfg(target_os = "linux")]
pub mod the_zfs_kernel_gate;

/// btrfs is a kind of disk that can copy a whole folder instantly; this converts the main project folder so it can be
/// copied that way.
pub mod converting_the_main_checkout;
/// The extra working folders (worktrees) of one project: making, filling, converting, cleaning and removing them,
/// refusing a move that would rename a clone's slot, the copies the helper makes ahead of an add,
/// the attributes and the state each look is judged by,
/// the locks cleared and the words read before a command reaches one,
/// and the doctor report with the ZFS route section it prints.
pub mod extra_working_folders_for_one_project;
/// The Linux calls the program makes on files, folders and disks: copies that never follow a link,
/// instant copies and swaps, which disk a folder sits on, the failure one call answers with,
/// the two files that join a worktree to its registration, and the names a trash and its manifest share.
pub mod linux_file_and_disk_calls;
/// Git keeps commits and settings as files in the hidden `.git` folder; this reads them directly and writes the index
/// file back as Git writes it, which is faster than starting Git,
/// and asks real Git which system settings and attribute files it compiles in.
pub mod reading_what_git_saved_on_disk;

/// Whether the repository path is a usable link to the 860 drive,
/// and the gate that asks it before a command touches the repository.
pub mod repository_link_check;

/// Package-manager and toolchain repair after a worktree is created.
pub mod repair;

/// The `doctor` report and the checks of hooks and configuration it runs.
pub mod health;

/// Every fact of this machine the ZFS route's `doctor` checks read.
///  The folder names modules this crate compiles only on Linux:
///  `health::doctor_zfs_route`,
///  `worktree_clone_mount`,
///  `worktree_clone_mount_protocol`,
///  `worktree_clone_add_route::add_grants` and `the_zfs_kernel_gate`.
///  So its own declaration carries the same gate,
///  because without it a build for another target names a module that target never had,
///  and nothing here reports that
///  (`doc/how-to-write-this-packages-code-and-tests.md`,
///  "A split keeps each item's reach and its platform gate").
#[cfg(target_os = "linux")]
pub mod machine_route_facts;

//endregion

//region Reading and locking the repository, processes and shared building blocks

/// In-process repository reads:
///  objects,
///  packs,
///  refs,
///  layout and configuration without starting Git.
pub mod repo_read;

/// In-process reading and writing of the Git index file and its extensions.
pub mod index;

/// Locks and their owners:
///  the index lock,
///  stale reference locks,
///  and the claims that let one command work on a worktree.
pub mod lock;

/// Processes:
///  identities,
///  trees,
///  sockets,
///  signals and quiet-time ledgers.
pub mod process;

/// Moves files kept under the old program name to the new name,
/// checks whether the old commit helper still runs by reading one process's command line and retires the units and
/// socket it left, and holds the one provider that asks real Git for a repository fact.
pub mod names_kept_from_the_earlier_release;
/// This wrapper only pretends to be git; this finds the real one, starts it,
/// and answers some questions without starting it: which Git a typed line names,
/// the words of one step and the settings read once,
/// the questions asked of a repository and the layout built from an answer Git gave,
/// whether a worktree is clean enough to copy, a marker's absence decided from the ref files, a merge's values,
/// a push run and stopped when it stalls, what a finished command hands back, and the plans a worktree command carries.
pub mod running_the_real_git_program;
/// The parts of the program that run as the machine's administrator (root) for the clone route,
/// the start probe and the kernel gate they begin with,
/// the requests a mount handler reads and the live state of one clone slot, the origin mark a removal checks,
/// and the scans of this machine's mounts and other mount namespaces they make.
pub mod the_parts_that_run_as_root_and_the_scans_they_make;
/// How long the program waits for a Git step and where that time went, the log lines and journal entries it writes,
/// the names of this release and of what it keeps on disk, the times,
/// the text and the byte questions other programs read, checksums, a path kept as exact or hexadecimal bytes,
/// saving a file so a crash leaves no half of it, the arguments that switch hooks off,
/// the marker that proves who holds a lock, the words of one Git step,
/// the hidden Git folder a request runs in and the Git folder a worktree shares, one read of a test-only switch,
/// the values both ends of the commit protocol check, what a start carries so the wrapper cannot start itself,
/// and the other small things every other entry may use.
pub mod waits_logs_names_and_checksums_used_everywhere;
/// The messages, log lines and saved still-to-do notes that pass between a command and the background commit helper:
/// the protocol lines and the sentence of each failure, the note of a held commit and the scratch an open batch keeps,
/// the socket paths and unit names of one instance, how a command reaches, starts and ends a helper,
/// how a control ends or holds it, and how a commit's records reach the disk.
pub mod what_the_wrapper_and_the_commit_helper_say_to_each_other;
/// Reads the settings file where checks are turned on and off, and the hooks a repository sets.
pub mod your_settings_for_this_wrapper;

//endregion

//region Test-only code, never part of the release executable

/// Test-only fixtures shared by many unit tests,
///  never part of the release executable.
#[cfg(test)]
pub mod testing;

/// Controls that read the crate's own source text.
#[cfg(test)]
pub mod source_guard;

//endregion
