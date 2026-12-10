# The top docs of the folder indexes the move replaced

Unapproved and non-final:
the owner declares completion.

When the folder mover moves a folder whose files go to several target folders,
the folder's one index becomes one index for each of them
(`package/git-policy/cli/doc/the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md`).
No new index carries the old one's `What:`/`Why:` paragraph,
because that paragraph speaks of a folder that no longer stands and would be false in each target folder
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 7:
what the index of a target folder opens with,
and what becomes of an old index's top doc").

So the move appends the paragraph here,
in the same commit as the move:
the old folder's path under `src/`,
the commit the move was made on,
and the paragraph's every line whole and unchanged.
Nothing else edits this page.

## The paragraphs

### `candidate/mod.rs`

The commit `refactor(cli): the source folder 'candidate' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Candidate content:
//!  what a commit or push would add,
//!  read from the index or objects,
//!  and the scanner run over it.
//! Why:
//!  Policies judge candidates,
//!  so the readers and the scanner adapter share a folder.
````

### `foundation/mod.rs`

The commit `refactor(cli): the source folder 'foundation' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Small shared building blocks:
//!  private files,
//!  scratch locations,
//!  JSON,
//!  time,
//!  random ids,
//!  paths and bounded parallelism.
//! Why:
//!  Subsystems depend on these and they depend on no subsystem.
````

### `subvolume/mod.rs`

The commit `refactor(cli): the source folder 'subvolume' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Btrfs subvolume worktrees and the filesystem primitives under them.
//! Why:
//!  Platform-specific code is easier to audit in one folder.
````

### `the_zfs_kernel_gate/mod.rs`

The commit `refactor(cli): the source folder 'the_zfs_kernel_gate' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The start-time ZFS compatibility gate the root-run handler runs before its
//!  first ioctl:
//!  the qualified target,
//!  the device check,
//!  the module's identity read,
//!  the binding's layout comparison,
//!  the second identity read with its one retry,
//!  the verdict remembered per process,
//!  and the words the caller and `doctor` print.
//! Why:
//!  A raw request built for another `zfs_cmd_t` writes another request's bytes
//!  into a kernel that reads them as its own,
//!  so nothing is sent before the loaded module's
//!  declaration matches the one this crate compiles,
//!  and a missing device,
//!  a missing or
//!  unreadable file,
//!  a short read or any difference disables every raw request,
//!  reads
//!  included,
//!  with no force flag and no environment override
//!  (`doc/decision/cli-git-zfs-runtime-layout-checker.md`).
//!  The binding holds the reader,
//!  the expectations and the comparison;
//!  this folder holds the
//!  paths,
//!  the read order,
//!  the module's identity,
//!  the target allowlist,
//!  the per-process
//!  cache and the words,
//!  as the decision record places them.
//!  Nothing about the module's release is a rule:
//!  by the project's answer of
//!  2026-11-19,
//!  "Any version,
//!  layout decides",
//!  the layout comparison and the request
//!  numbers decide,
//!  and the release string is identity and reporting only.
````

### `worktree_clone_mount_protocol/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_mount_protocol' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The protocol between the account's wrapper and the root-run clone-mount
//!  handler:
//!  the durable mount intent and the clone-local sweep nudge,
//!  the receipts the handler publishes under `/run`,
//!  the readiness record for one boot,
//!  and the wrapper's side that writes a request,
//!  reads a receipt or a readiness record and waits for a receipt.
//! Why:
//!  The design keeps the request channel to user properties and the answers to
//!  files under `/run`,
//!  so that a result never creates a second ZFS event
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//! results and ordering",
//!  "Decided defaults";
//!  the build order is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 7).
//!  Both the wrapper and the root modes read the same codecs,
//!  so a value the handler writes is read by exactly the grammar the wrapper
//!  wrote it as.
//!  Nothing here mounts,
//!  unmounts or records on an intent's behalf:
//!  a reading returns a request or a refusal,
//!  and the steps that act on a request are later ones.
````

### `checkout_propagation/mod.rs`

The commit `refactor(cli): the source folder 'checkout_propagation' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The ZFS route's private-propagation step:
//!  the check that the checkout's own mount passes no mounts on,
//!  the set that makes it private through the descriptor the step verified,
//!  the read that proves the set,
//!  the report of the shared mounts that stand beneath the checkout,
//!  and the root-owned record the answer is filed in.
//! Why:
//!  A mount that replaces the checkout's mount comes up shared again,
//!  and a clone mounted under a shared checkout is delivered to every other
//!  mount namespace,
//!  so the route repairs the setting before it attaches anything
//!  (`doc/decision/cli-git-zfs-checkout-propagation-repair.md`,
//!  which accepts the design whole with its eight choices).
//!  The step is plan step 19's piece,
//!  and the two modes that decide about attaches call it at their head:
//!  `boot-reconcile`,
//!  after it reads the configuration and resolves the checkout,
//!  and the default sweep.
//!  A refusal from it publishes no readiness and admits no attach,
//!  and its answer is the first line the run reports
//!  (`package/git-policy/cli/SPEC.md`,
//!  "The private-propagation step,
//!  reached by both sweeps").
//!  The guest arm beside these files calls it itself,
//!  and no other command or root mode reaches it
//!  (`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`).
//!  It is Linux only,
//!  like `statmount(2)`,
//! `mount_setattr(2)` and `/proc/self/mountinfo` it
//!  reads.
````

### `clone_holder_scan/mod.rs`

The commit `refactor(cli): the source folder 'clone_holder_scan' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The root handler's answer to "who holds this ZFS clone":
//!  the all-namespace scan,
//!  the holders it found,
//!  every read it could not complete,
//!  and the result that carries those under the dataset's GUID and the
//!  request's nonce,
//!  with its text,
//!  its parse and its reader's freshness check.
//! Why:
//!  "Unmounted" means absent in every mount namespace holding the clone's ZFS
//!  source,
//!  including binds and staging,
//!  and the removal workflow asks this question again immediately before every
//!  snapshot-destroy request and before the head destroy
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Mounts held by other namespaces";
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 9,
//!  whose step 16 consumes the result before each destroy and whose step 18
//!  reports the holders `doctor` names).
//!  This folder only reads:
//!  no mount,
//!  unmount,
//!  destroy or record happens here,
//!  so a scan can run before any decision without changing what it decides.
//!  It sets nothing aside:
//!  the project decided on 2026-11-23 that the scan names every namespace that
//!  holds the clone under every intent,
//!  and that the wrapper names the holders
//!  before each destroy
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`).
//!  The grouping,
//!  the one table per namespace and the exact source match are
//!  `crate::mount_namespace_scan`'s,
//!  which the start probe reads too.
````

### `command/mod.rs`

The commit `refactor(cli): the source folder 'command' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Per-command handling:
//!  the option grammar of each Git command the wrapper understands,
//!  and the rules that rewrite,
//!  refuse or hint at a command.
//! Why:
//!  The wrapper judges commands one by one,
//!  so everything that is about a single Git command lives together.
````

### `commit/mod.rs`

The commit `refactor(cli): the source folder 'commit' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The wrapper's commit path:
//!  arguments,
//!  preparation,
//!  convergence,
//!  conclusion and timing.
//! Why:
//!  A commit is the central transaction of the wrapper.
````

### `config/mod.rs`

The commit `refactor(cli): the source folder 'config' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Reading and validating `monochromatic-git-policy-cli.config.jsonc` and the Git configuration one invocation is judged by.
//! Why:
//!  Settings reach every other subsystem through these modules,
//!  so they are easy to find in one place.
````

### `conflict/mod.rs`

The commit `refactor(cli): the source folder 'conflict' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Conflict handling around commits and checkouts:
//!  side flags,
//!  the folder a save puts a copy in,
//!  and leftover markers.
//! Why:
//!  These modules answer one question,
//!  what happens to a file that has conflict state.
````

### `dependent_version/mod.rs`

The commit `refactor(cli): the source folder 'dependent_version' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The program's half of the dependent-version policy:
//!  the planner's view of a prepared candidate state,
//!  the decision the policy takes over it,
//!  and the commit path's corrections.
//! Why:
//!  These four read the program's own types,
//!  so they stand in the program while the planner itself is the library `monochromatic-dependent-version-bump-check`.
//!  A library's file may name no file of the program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Policy-bound version files stay out").
````

### `group_drop_report/mod.rs`

The commit `refactor(cli): the source folder 'group_drop_report' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The account companion's group drop as `doctor` reports it:
//!  one probe of this host and the report a skipped drop prints,
//!  with the reason it is skipped and what a person can do about it.
//! Why:
//!  The companion's `deny` write is refused on a stock Ubuntu 24.04 before it is
//!  reached,
//!  at the open of `/proc/self/setgroups` for write,
//!  which asks for `CAP_SYS_ADMIN` inside the new user namespace
//!  (`doc/decision/cli-git-zfs-start-probe.md`,
//!  "The account companion's group drop on Ubuntu 24.04").
//!  `doctor` may not write anything,
//!  claim a slot or run an add,
//!  so the fact is measured the way an add measures it and printed here,
//!  and the person reads that the group drop was skipped,
//!  why,
//!  and what to do,
//!  without running an add to find out.
//!  The remedies are measured ones
//!  (`doc/troubleshooting/ubuntu-apparmor-userns-restriction-refuses-the-zfs-account-companion.md`).
//!
//!  Why this folder repeats the companion's two calls instead of using them:
//!  the layout rule finds the companion's folder and `invocation` inside one
//!  loop its allow list tolerates today,
//!  and a tolerated loop may only lose uses,
//!  so a new use between them may not be added
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!  Everything here is therefore one code path of its own,
//!  and the untangling round that takes the companion out of that loop brings
//!  the probe's calls and its words back onto the companion's own
//!  (`group_drop_probe.rs` says which).
````

### `health/mod.rs`

The commit `refactor(cli): the source folder 'health' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The `doctor` report and the checks of hooks and configuration it runs.
//! Why:
//!  A report reads many subsystems but is one feature.
````

### `health/sanoid_coverage/mod.rs`

The commit `refactor(cli): the source folder 'health' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Plan step 20 of the ZFS route,
//!  built ahead and unwired:
//!  the `sanoid.conf` sections that cover home recursively and name the eight
//!  exclusions in the order that takes effect,
//!  the `com.sun:auto-snapshot=false` marker every exclusion carries,
//!  `doctor`'s comparison of the measured dataset tree and store against that
//!  coverage with the concrete correction for confirmed drift,
//!  and the report of what the space guard can actually prune.
//! Why:
//!  Three silences cost space or history:
//!  an exclusion section written before its recursive ancestor is snapshotted
//!  anyway,
//!  `recursive = zfs` cannot leave any child out,
//!  and the guard prunes one dataset's `autosnap_*` names only,
//!  so recursive home snapshots outgrow what it can free
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Snapshots and setup reporting";
//!  `doc/planning/cli-git-zfs-worktree.md`,
//!  lines 355 to 385).
//!  Every check takes its facts as a value,
//!  so the wording and the decision are tested on built facts and a control
//!  never opens this machine's `/dev/zfs`,
//!  its configuration or its datasets,
//!  and nothing here is applied to a machine:
//!  writing `sanoid.conf`,
//!  setting the marker or changing a property is the owner's act on the
//!  owner's authorisation,
//!  printed by `doctor` and never run by this code.
//!  Nothing on a command path,
//!  the mount handler or a boot unit reaches this folder until step 20 is
//!  wired,
//!  which is the project's answer of 2026-11-23
//!  (`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`,
//!  "Building later pieces ahead of the plan's order").
````

### `index/mod.rs`

The commit `refactor(cli): the source folder 'index' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  In-process reading and writing of the Git index file and its extensions.
//! Why:
//!  The index format is one specification with many parts.
````

### `invocation/mod.rs`

The commit `refactor(cli): the source folder 'invocation' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  What one invocation does from arguments to Git:
//!  the decision,
//!  real Git resolution,
//!  forwarding,
//!  startup and management words.
//! Why:
//!  The thin executable calls into this folder first.
````

### `kept_references/mod.rs`

The commit `refactor(cli): the source folder 'kept_references' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The references the wrapper writes to keep a commit reachable,
//!  and the pruning that keeps them from accumulating for ever:
//!  the names that count as one,
//!  the record of when and for which worktree each was written,
//!  the limits,
//!  the one reading of the repository they are judged from,
//!  the pass that removes the ones no longer worth their objects,
//!  the line it leaves for what went,
//!  and the listing a person runs.
//! Why:
//!  A commit the wrapper built and could not put on a branch is kept on
//!  `refs/cli-git/kept/<batch>` (and `refs/cli-git/kept/<batch>-rescue` beside it),
//!  and nothing removed them afterwards,
//!  so the objects they hold grew without end
//!  (the owner's answer of 2026-11-12:
//!  "Keep the reference,
//! auto prune by size and age").
//!  The pass runs where no command waits for it
//!  (`kept_reference_pass.rs`),
//!  and every removal is the same one the runner's own words describe,
//!  which `doc/decision/` never had to name.
````

### `landing/mod.rs`

The commit `refactor(cli): the source folder 'landing' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  What the commit service does to land a commit:
//!  the serialized step,
//!  the index lock hold,
//!  preparation,
//!  replay and after-commit work.
//! Why:
//!  The landing is the service's core and changes together.
````

### `lfs/mod.rs`

The commit `refactor(cli): the source folder 'lfs' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Git LFS support:
//!  pre-push planning,
//!  pointer scanning and bounded uploads.
//! Why:
//!  LFS is an optional feature with its own vocabulary.
````

### `lock/mod.rs`

The commit `refactor(cli): the source folder 'lock' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Locks and their owners:
//!  the index lock,
//!  stale reference locks,
//!  and the claims that let one command work on a worktree.
//! Why:
//!  Every lock question has one answer in one place.
````

### `worktree/mod.rs`

The commit `refactor(cli): the source folder 'worktree' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Worktree commands:
//!  add,
//!  remove,
//!  clean,
//!  convert,
//!  trash,
//!  snapshots and the placement ladder.
//! Why:
//!  Worktree lifecycle code shares plans and journals.
````

### `worktree_clone_add_route/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_add_route' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The execution half of the ZFS add route:
//!  from the claimed slot to a verified
//!  fill.
//! Why:
//!  The registration half beside this folder owns the record family,
//!  the managed lock's words,
//!  the finder,
//!  the recipe and the resume states
//!  (`package/git-policy/cli/src/worktree_clone_binding_record/`).
//!  This folder owns what the wrapper does with them:
//!  the gate that keeps the
//!  route on the design's checkout dataset,
//!  the preflight,
//!  the claim,
//!  Git's own `${git worktree add}` with the managed lock,
//!  the scan,
//!  the snapshot and
//!  clone with their inventories,
//!  the mount request,
//!  the frozen proof,
//!  the leave-outs,
//!  the private index,
//!  the pointer's exchange,
//!  the check of the
//!  result,
//!  and the resume a later add makes
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A0 to A12;
//!  `doc/planning/cli-git-zfs-add-time-git-lock-design.md`).
//!  Plan step 10 builds it;
//!  the fallback that finishes a failed add with Git's
//!  own checkout,
//!  and the conversion fence's writes,
//!  are step 11's.
````

### `start_probe/mod.rs`

The commit `refactor(cli): the source folder 'start_probe' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The root start probe the kernel-release answer asks for:
//!  its nine arms,
//!  the private namespace and the scratch tmpfs they run in,
//!  the holder in a second namespace,
//!  the move and the unmount from a second process,
//!  the record the mode writes under `/run`,
//!  and the one deadline the mode enforces.
//! Why:
//!  A functional probe at start is what the project chose in place of an
//!  allowlist of approved kernel releases,
//!  and the accepted design places it in a new mode of the root handler
//!  (`doc/decision/cli-git-zfs-start-probe.md`;
//!  `doc/planning/cli-git-zfs-start-probe-design.md`,
//!  "The proposed probe").
//!  The module gate stays beside it and replaces nothing:
//!  the gate proves the loaded module's declaration and its request contract,
//!  the probe exercises the attach,
//!  the move,
//!  the unmount and the namespace scan on the running build,
//!  and an arm that could not run keeps the managed route blocked
//!  (`doc/decision/cli-git-zfs-start-probe.md`,
//!  Q4).
//!  The probe never opens `/dev/zfs`,
//!  never runs in the host mount namespace and never writes outside the
//!  record's directory and the tmpfs inside it.
````

### `process/mod.rs`

The commit `refactor(cli): the source folder 'process' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Processes:
//!  identities,
//!  trees,
//!  sockets,
//!  signals and quiet-time ledgers.
//! Why:
//!  The facts about processes are shared by locks and pushes.
````

### `worktree_copying/mod.rs`

The commit `refactor(cli): the source folder 'worktree_copying' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Copying the ignored state of a linked worktree into a new one,
//!  with staging,
//!  journal and recovery.
//! Why:
//!  The copy is a transaction of its own with many small steps.
````

### `worktree_clone_forced_removal/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_forced_removal' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The forced arm of a ZFS worktree clone's removal:
//!  who the command's caller and its session are,
//!  which holders a forced removal spares,
//!  which holders it may end and which it refuses,
//!  what it reads before it ends anything,
//!  and every word it answers with.
//! Why:
//!  Plan step 17 builds,
//!  with `--force`,
//!  "the ending of the holders other than the caller and its session,
//!  once the owed measurement shows it
//!  works;
//!  the identification of the caller and its session among the holders"
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 17").
//!  The design is
//!  `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  accepted with its V10 answer "Stop that unit" by
//!  `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`.
//!  Nothing in this folder ends a holder except the act's own caller and the child it detaches:
//!  `the_holders_a_force_ends.rs` asks the arm the crate root builds,
//!  and that arm's `before_the_removal_acts` weighs the holders a fresh scan named
//!  and ends the ones the table ends by ending their blockers,
//!  here or in a child of the command's own session.
//!  The refusals a read can make come first,
//!  through the same arm's `the_read_and_its_refusals_before_the_locks_answer`:
//!  a holder a read proves the removal cannot finish with refuses it while this removal has unmounted
//!  nothing at the slot and read no mount there,
//!  with a person's lock standing,
//!  no plan written and no process ended,
//!  and the endings come after the last of them,
//!  through that arm's `end_the_holders_the_read_passed`
//!  (`the_holder_refusals_before_the_unmount.rs`,
//!  of the removal's folder).
//!  A person's command reaches that caller,
//!  because the crate root builds the arm and threads it down every frame of the removal's own command path,
//!  and the seam's shapes live in `foundation`
//!  (`the_parts_that_run_as_root_and_the_scans_they_make/the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam/the_holders_a_forced_removal_hands_over.rs`):
//!  the removal's folder may not use this one,
//!  because this one already uses the removal's folder for its plan's shapes,
//!  and the crate's folder-uses rule tolerates that loop,
//!  and lets a round remove a use and never add one.
//!  Two forces are the count that reaches the arm,
//!  one force and none never do.
//!  What a person's two-force removal reaches is a holder ended through its own pin,
//!  a child of the command's own session that ends the holders the command may not and makes the rest of the removal,
//!  or a sentence that names every holder it ended and every one it could not.
//!  The endings the preflight would make are not built into the order:
//!  the structural stage and the unmount stage of one holder namespace answer no caller,
//!  and the guest arms are what shows the act against a real pool.
//!  No sentence of a release offers `--force`,
//!  and the cancelled removal and the `cancel-worktree-removal` command are the sibling design's and not built here.
//!  Every ending this folder would make is gated twice:
//!  by the evidence the probe rounds recorded for that kind of holder
//!  (`holder_endings.rs`),
//!  and by the constant that sizes its wait,
//!  which is set (`forced_arm_numbers.rs`).
//!  A kind the evidence does not show keeps the ending the decision gives it,
//!  and its row names the arm still owed;
//!  a kind the table does not end by ending its blockers is refused whole,
//!  and every other kind is ended through the signal stage.
````

### `worktree_clone_shutdown_unmount_pass/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_shutdown_unmount_pass' moves into the folders the placement data names` moved this folder.

````text
//! What:
//! Plan step 19's shutdown pass,
//!  run by the root mode the gate's stop line names:
//!  withdraw this boot's readiness,
//!  close admission to new attaches,
//!  and unmount only the mounts this boot verified,
//!  without changing durable intent.
//! Why:
//!  The export command unmounts datasets before it issues the export,
//!  and the export event is posted too late to order those unmounts,
//!  so the shutdown pass is a systemd unit and not a ZED event
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Boot and shutdown unit";
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19,
//!  whose `ExecStopPost` runs `zfs-root shutdown-unmount`).
//!  The mode that runs this pass is `crate::worktree_clone_mount_handler::shutdown_unmount_mode`,
//!  which builds this folder's own request from the installed places,
//!  the live store and the pool and answers `run_the_pass`'s outcome as its lines or its refusal.
//!  So the code is proved three ways:
//!  value tests that decide every branch on values a control states,
//!  the mode's own controls over the request it builds,
//!  and one guest arm that calls `run_the_pass` as root against a real
//!  file-backed pool,
//!  its checkout,
//!  its clone and its mounts.
//!  A real boot that reaches the gate's stop line is unshown,
//!  and so is the end-to-end shutdown of an idle clone and of a busy one:
//!  the arm calls the pass itself and is not the mode's own arm.
//!
//!  What the pass reads to know which mounts this boot verified:
//! this boot's readiness record,
//!  which `boot-reconcile` publishes and which
//!  names the boot,
//!  the pool and the checkout it found ready
//!  (`crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness`);
//!  the root-owned configuration the boot unit's own `ExecStart` read;
//! this process's mount table,
//!  whose rows name the dataset each mount shows;
//! the route's own record of the `.claude/worktrees` folder,
//!  which says the
//!  slots still hang where the route put them
//!  (`crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store`);
//! and,
//!  for each mount,
//!  a fresh walk of its slot and the descriptor that walk
//!  opens.
//! A mount no record of this boot proves is not unmounted,
//!  and the line it
//!  answers says which fact was missing.
````

### `worktree_clone_mount_handler/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_mount_handler' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The root modes of the one wrapper executable:
//!  the words `monochromatic-git-policy-cli zfs-root <mode>`,
//!  the name the ZED history event selects,
//!  the paths one root-owned build serves,
//!  the administrator's parent adoption,
//!  the checkout record and the nested dataset the route places under it,
//!  and the refusal both root modes answer a caller that is not root with.
//! Why:
//!  The owner answered "One program only,
//!  ever",
//!  so the release holds one
//!  executable and the root modes are modes of the wrapper
//!  (`doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md`).
//!  A root-owned program the ZED event and the boot and shutdown units start
//!  owns attachment,
//!  unmount and the recorded folder identities,
//!  and it shares the binding and the compatibility gate with the wrapper
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Binding crate and compatibility",
//!  "ZED reconciliation and mount safety";
//!  the build order is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 5,
//!  and how the modes are reached is
//!  `doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`).
//!  Each mode refuses until the plan step that builds it lands,
//!  and every mode the build lists has its step in now:
//!  the default sweep,
//!  `boot-reconcile`,
//!  `start-probe`,
//!  `holder-scan` and the administrator's adoption,
//!  whose decision table is step 4's and whose end-to-end arm is step 5's,
//!  `write-boot-units` and `shutdown-unmount`,
//!  whose boot and shutdown unit files plan step 19 builds.
````

### `worktree_clone_binding_record/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_binding_record' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The registration half of the ZFS add route:
//!  the add's claim and durable binding record,
//!  the two snapshot inventories,
//!  the managed Git lock's sentence and comparison,
//!  the finder that recognises what a kill inside Git's own `worktree add` left,
//!  the recipe that clears an incomplete registration,
//!  the add's read of a removal's plan,
//!  and the one command that is true for a state a resume meets.
//! Why:
//!  Plan step 10 builds the add route from registration to verified fill,
//!  and the two designs the project accepted on 2026-11-23 own its records and its lock:
//!  `doc/planning/cli-git-zfs-add-binding-record-design.md` and
//!  `doc/planning/cli-git-zfs-add-time-git-lock-design.md`.
//!  This folder carries the parts of that build that need no pool:
//!  every record's grammar,
//!  its publication and its refusals,
//!  the words the lock holds,
//!  and the states a resume tells apart.
//!  The route's pool steps,
//!  the snapshot,
//!  the clone,
//!  the mount and the fill,
//!  are the route's own files beside this folder.
````

### `worktree_removal_deferred_origin_check/mod.rs`

The commit `refactor(cli): the source folder 'worktree_removal_deferred_origin_check' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The deferred-origin checks of a ZFS worktree clone's removal:
//!  one verdict function a removal calls before the first snapshot request and again before the
//!  head destroy,
//!  the look the lineage proof makes before anything is taken down,
//!  and the words a refusal at either point prints.
//! Why:
//!  An origin snapshot somebody marked with `zfs destroy -d` is destroyed by ZFS itself once its
//!  last clone is gone,
//!  so destroying the last clone when that mark stands destroys history another program asked to
//!  keep
//!  (`doc/planning/cli-git-zfs-deferred-destroy-checks-design.md`,
//!  "Reading the mark").
//!  The project placed the check before the first snapshot delete as well as before the head
//!  destroy,
//!  and added a look before the unmount
//!  (`doc/decision/cli-git-zfs-deferred-destroy-refusals-and-the-early-look.md`).
//!  This folder is plan step 15's piece,
//!  and the removal a person's `git worktree remove` runs calls it
//!  at the look before the unmount and at each point before a destroy.
````

### `worktree_clone_removal_proof_and_plan/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_removal_proof_and_plan' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The removal-side half of the ZFS worktree plan:
//!  the lineage proof a removal makes before its first delete,
//!  the inventory and bookmark rule that proof applies,
//!  the persisted destruction plan it writes,
//!  the removal's `unmount` intent and the verified answer step 9's code carries,
//!  and the list of names it prints as lost.
//! Why:
//!  Plan step 14 builds steps 1 and 2 of "Removal and recovery":
//! a removal proves the live pool,
//!  clone and origin identities,
//!  proves its lineage in a fixed order,
//!  refuses before its first delete when anything is unproved,
//!  and only then records the removal intent and the destruction plan
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//! "Step 14";
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//! "Removal and recovery").
//!  The record's shapes are the accepted ones:
//!  one `key=value` format for the three removal-side records and one line per attempt
//!  (`doc/decision/cli-git-zfs-removal-side-records-and-the-adds-record-accepted.md`),
//!  the plan in the account-owned Git common directory
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`),
//!  and the decided bookmark rule `A: Live or planned`
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Bookmarks on a clone being removed").
//!  This folder is the removal that a person's `git worktree remove` runs,
//!  over the live seams `removal_command_path.rs` hands in,
//!  and `doctor` reads its records without calling any of it.
````

### `worktree_clone_slot_state/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_slot_state' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  What one worktree-clone slot is,
//!  read without changing anything:
//!  a known unmounted clone,
//!  a pending add,
//!  a pending removal,
//!  a mounted managed clone,
//!  a slot the route holds nothing in,
//!  or a state no reading proves;
//!  the report of the slot,
//!  its dataset and the one next safe action;
//!  and the live reads those two are made from.
//! Why:
//!  Plan step 12 builds the read-only distinction between a known unmounted
//!  clone and a pending add or removal,
//!  and the report of slot,
//!  dataset and next safe action,
//!  so no reader treats an unmounted clone's absent files as deleted tracked
//!  files and none offers an ordinary add over a pending slot
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees";
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 12).
//!  The sources are the add's binding record,
//!  the removal's plan folder,
//!  the clone's mount intent and this process's mount table,
//!  and each source keeps its own refusal,
//!  so a state nothing proves is reported as that rather than as either
//!  neighbour.
//!  Nothing here writes a record,
//!  changes an intent or touches a mount:
//!  the arms that act are other steps',
//!  and this folder's own step wires it in.
````

### `machine_route_facts/mod.rs`

The commit `refactor(cli): the source folder 'machine_route_facts' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Every fact plan step 18's `doctor` checks read of this machine,
//!  gathered once from the live system,
//!  each read behind a place or a seam a control can hand its own:
//!  the device,
//!  the layout gate,
//!  the pool and its datasets,
//!  the caller's mount table,
//!  the identity store and the identities it records,
//!  the delegation,
//!  the handler's installed paths and ZED's wiring,
//!  the readiness record,
//!  this boot,
//!  each clone's request and receipt,
//!  the staging folder and its binds.
//! Why:
//!  The checks were built to take their facts as a value and no code gathered
//!  one
//!  (`crate::health::doctor_zfs_route`,
//!  "The facts themselves are the wiring run's to gather once from the live
//!  system").
//!  This folder is that gather for everything true of the machine,
//!  and the sibling round that gathers each managed clone's removal facts
//!  completes the value:
//!  `MachineRouteFacts::route` is one `RouteFacts` whose clone group is empty
//!  here.
//!  A fact the machine refuses to let this run read does not stop the rest:
//!  the checks that could be answered are,
//!  and each check a failed read leaves unproved answers unknown in
//!  `MachineRouteFacts::unread` with the read's own reason,
//!  which is what the plan asks of a partial read.
//!  Nothing here writes anything,
//!  and nothing here opens `/dev/zfs` outside the live pool:
//!  a control hands in a scripted pool,
//!  so no control of this folder acts on a pool.
//!  The folder sits beside `health/` rather than inside
//!  `health/doctor_zfs_route/`:
//!  a child folder there would make that folder a group,
//!  whose sixty code files the layout rule then reports,
//!  and a use from it of a folder outside the set it already uses joins a
//!  tolerated loop the allow list may only lose
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
````

### `merge/mod.rs`

The commit `refactor(cli): the source folder 'merge' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Merges:
//!  the word-level second pass,
//!  isolated merges and pull handling.
//! Why:
//!  Merge code shares fixtures and a journal,
//!  so it is kept together.
````

### `push/mod.rs`

The commit `refactor(cli): the source folder 'push' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Pushes:
//!  the automatic push after a commit,
//!  manual push handling,
//!  bounded Git queries,
//!  retries and progress watching.
//! Why:
//!  Push has a long lifecycle with many waits.
````

### `repo_read/mod.rs`

The commit `refactor(cli): the source folder 'repo_read' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  In-process repository reads:
//!  objects,
//!  packs,
//!  refs,
//!  layout and configuration without starting Git.
//! Why:
//!  Reading without a Git process is one capability.
````

### `reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index/mod.rs`

The commit `refactor(cli): the source folder 'reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index' moves into the folders the placement data names` moved this folder.

````text
//! What:
//! Installing a direct fix’s corrections into the worktree,
//! all or none:
//! the journal an interrupted install is finished from,
//! the attributes a file carries,
//! and the sentences an install reports.
//! Why:
//! A correction reaches the disk either whole or not at all,
//! so the preparation, the writes and the journal that proves them stand together.
````

### `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/mod.rs`

The commit `refactor(cli): the source folder 'safe_file_saving/saving_files_so_a_crash_leaves_no_half_file' moves into the folders the placement data names` moved this folder.

````text
//! What:
//! Exact repository path bytes as the operating system takes them,
//! and as text for messages.
//! Why:
//! A path that is not UTF-8 keeps its bytes to the last call that writes them,
//! so the two spellings of one path stand together.
````

### `transaction/mod.rs`

The commit `refactor(cli): the source folder 'transaction' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Durable transaction state:
//!  owner records,
//!  journal,
//!  phases and recovery.
//! Why:
//!  Every durable state shares one fail-closed recovery.
````

### `understanding_the_git_command_you_typed/the_words_meant_for_this_wrapper/mod.rs`

The commit `refactor(cli): the source folder 'understanding_the_git_command_you_typed/the_words_meant_for_this_wrapper' moves into the folders the placement data names` moved this folder.

````text
//! What:
//! The names of the built-in policies,
//! and the words this wrapper answers to besides Git’s own.
//! Why:
//! A word only this wrapper understands is read here,
//! beside the names of the policies it can ask for.
````

### `running_every_check_in_order/running_policies_and_settling_their_corrections/mod.rs`

The commit `refactor(cli): the source folder 'running_every_check_in_order/running_policies_and_settling_their_corrections' moves into the folders the placement data names` moved this folder.

````text
//! What:
//! What one lifecycle offers the content policies,
//! the event kinds a pass produces and the points at which policies run,
//! the engine that runs the shipped policies in order
//! and settles the corrections they make,
//! and the scripted facts provider the policies’ own controls hand them.
//! Why:
//! The engine and the pieces every pass speaks are one subject,
//! so a change to what a pass offers a policy is a change here.
````

### `safe_file_saving/mod.rs`

The commit `refactor(cli): the source folder 'safe_file_saving' moves into the folders the placement data names` moved this folder.

````text
//! What:
//! What the library `safe-file-saving` does,
//! in the folders its files take while it still lives inside this crate:
//! a file saved so a crash never leaves half of it,
//! private scratch folders and random names,
//! and paths cleaned up by their text.
//! Why:
//! The plan lifts this library out whole at step 10,
//! so its folders are already the ones it takes with it,
//! and its first folder lands here when a file of this crate leaves for it.
//!
//! Child folders,
//! each using only child folders listed before it:
//!
//! - `waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/`

//! In TS you’d write (pseudocode):
//! ```ts
//! // safe_file_saving/index.ts: one `export * from './child'` per child folder below.
//! ```
````

### `service/mod.rs`

The commit `refactor(cli): the source folder 'service' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The resident commit service:
//!  protocol,
//!  server,
//!  client,
//!  journal and logging.
//! Why:
//!  The service is a mode of the one executable with a life of its own:
//! the operating system starts it on demand.
//!
//! The folder holds no layer that writes a unit file or asks a manager to start the commit service:
//! a command starts the service itself (`service_server_start_by_the_wrapper.rs`),
//! the unit templates and the provisioning that wrote them are deleted
//! (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//! `:134` to `:143`),
//! and what still reads an earlier release's unit files is `service_server_earlier_release_units.rs`
//! over `the_earlier_releases_unit_files_and_their_markers.rs`.
//! What asks a manager at all is a stop of a unit that exists:
//! the two sockets a service stops,
//! over `systemd_dbus_the_calls_a_stop_asks.rs`.
````

### `shadow/mod.rs`

The commit `refactor(cli): the source folder 'shadow' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The shadow repository and the replay of captured changes onto it.
//! Why:
//!  Commit preparation works on a shadow,
//!  so its helpers stay together.
````

### `testing/mod.rs`

The commit `refactor(cli): the source folder 'testing' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Test-only fixtures shared by many unit tests,
//!  never part of the release executable.
//! Why:
//!  Shared fixtures need one obvious home.
````

### `worktree_clone_origin_cleanup/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_origin_cleanup' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The record that carries an origin snapshot's cleanup past the clone and the registration:
//!  its folder,
//!  its name grammar,
//!  its lines and states,
//!  its bound,
//!  the identity proof one attempt makes,
//!  the one single-name destroy it sends,
//!  and the look the worktree commands make at it.
//! Why:
//!  The project decided the origin cleanup runs under the account's descendants-only
//!  `mount,destroy` on the checkout,
//!  that the record is separate and durable,
//!  and that the registration is settled after the clone is destroyed even while the origin
//!  cleanup is blocked
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Project decisions",
//!  "Origin cleanup authority" and "Git registration when origin cleanup is blocked";
//!  `doc/planning/cli-git-zfs-origin-cleanup-record-design.md`).
//!  The record's format is the one the project accepted for the three removal-side records:
//!  `key=value` lines
//!  (`doc/decision/cli-git-zfs-removal-side-records-and-the-adds-record-accepted.md`).
//!  Nothing here reads Git,
//!  takes a claim or waits for a person:
//!  an attempt re-reads the world and a completion is an absence proof,
//!  never an intention.
//!  The look destroys a snapshot,
//!  so it is reached from the removal's own step and from the worktree commands the project
//!  named,
//! and from nothing else.
````

### `worktree_clone_managed_lock/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_managed_lock' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The managed Git lock of a ZFS clone worktree,
//!  after the add wrote it:
//!  the states `doctor` and the removal tell apart,
//!  the write that puts a lost lock back,
//!  and the one release the registration-cleanup step may make.
//! Why:
//!  The add writes the lock with its registration,
//!  and everything that happens to it afterwards is plan step 13's
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 13",
//!  and `doc/planning/cli-git-zfs-add-time-git-lock-design.md`).
//!  Its own step wires it in:
//!  the add's own resume asks the classification before it adopts a
//!  registration and writes a lost lock again
//!  (`making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_registration`).
//!  The release stays unreached until plan step 16's registration-cleanup step
//!  calls it,
//!  and `doctor`'s own lines are plan step 18's.
//!  The sentence a lock holds and the comparison that proves one the wrapper's
//!  landed in step 10 with the write path,
//!  so this folder reads them and restates none of them.
````

### `worktree_clone_link_repair/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_link_repair' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The report of a damaged link between a worktree and its Git registration:
//!  what was found,
//!  which copy of the pointer was read,
//!  what is kept,
//!  what a repair can and cannot restore,
//!  and the one next safe command,
//!  printed live for one slot.
//! Why:
//!  Plan step 12 builds the report that says what a damaged link can and cannot
//!  restore
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 12";
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees").
//!  A surviving registration can have its pointer rebuilt by
//!  `git worktree repair`,
//!  while a registration Git already pruned takes HEAD,
//!  the index and the worktree's lock with it,
//!  and a report that hid the difference would invite a person to trust a
//!  rebuilt pointer that brings nothing back.
````

### `worktree_clone_mount_event_filter/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_mount_event_filter' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The event filter of plan step 19:
//!  the names one ZED delivery carries,
//!  the names the route's clone parent has,
//!  the decision about one delivery,
//!  and the rule that decides it.
//! Why:
//!  ZED forks the installed zedlet for every history event of every pool,
//!  and every such fork would otherwise start a pass over every managed clone,
//!  so the handler reads the delivery it was started for and drops everything
//!  that is not about its own clone parent or a dataset below it
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "The event filter,
//! in brief";
//!  veto entry V2 of the same file,
//!  accepted with the other sixteen choices in
//!  `doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md`,
//!  "The design is accepted").
//!  The filter is cost and never safety:
//!  what it drops could have been the accidental recovery of a clone whose own
//!  event was lost,
//!  which the design states as its price (limitation L5 there).
//!  Nothing here is reached by a command yet:
//!  plan step 19's wiring calls the filter at the head of the handler's
//!  dispatch,
//!  before the compatibility gate and before any mode,
//!  and that wiring is the round of step 19's own
//!  (`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`,
//!  "A piece built ahead merges as code no person's command reaches").
````

### `worktree_clone_mount_sweep_merge/mod.rs`

The commit `refactor(cli): the source folder 'worktree_clone_mount_sweep_merge' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The merge device of plan step 19:
//!  the one root-owned folder under `/run`,
//!  the route-wide run claim of one event-driven pass,
//!  the mark a trigger writes when it asked for a pass,
//!  the one extra pass a mark buys,
//!  and every line the device answers with.
//! Why:
//!  Every event-driven trigger would otherwise start its own pass over every
//!  managed clone,
//!  and two triggers about one clone need one pass that reads the clone after
//!  both writes
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "Merging the nudges pending for one clone";
//!  veto entries V4,
//!  V6,
//!  V7 and V12).
//!  The device decides how many passes run and who runs them;
//!  it never decides what a pass reads or writes,
//!  so its whole dependency on the sweep is the closure a caller hands it.
//!  The pass budget and its number are plan step 22's:
//!  the design's own choice 17 is "The merge device is built in step 19,
//!  the budget's number set in step 22"
//!  (`doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md`,
//!  "The seventeen choices as the project was shown them",
//!  and "What this record does not decide").
//!  Nothing here is reached by a command yet:
//!  step 19's wiring calls the taker at the entry of the default sweep,
//!  after the filter and the gate and after the run's own prerequisite checks,
//!  and that wiring is step 19's own round
//!  (`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`,
//!  "A piece built ahead merges as code no person's command reaches").
````
