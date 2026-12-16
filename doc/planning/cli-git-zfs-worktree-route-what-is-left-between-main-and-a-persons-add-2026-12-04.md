# What stands between `main` today and a person's `git worktree add` taking the ZFS route on this machine

Surveyed 2026-12-04T07:51:24-05:00 by a read-only round.
`main` is read at `origin/main` `ba698c8bf6faa05749e271d743988a49dfbb310e` (2026-12-04T07:49:28-05:00);
the worktree this round was given holds `35df1c135f8b7b955df52e62e94becefde7fab72` (2026-12-04T06:38:43-05:00),
and the 49 commits between the two change none of the route's code,
its `SPEC.md` above line 12012,
its plan,
its design,
its runbook or its handover section
(the commands and their output are in `measurements.md` beside this file).

UNAPPROVED AND NON-FINAL.
The owner declares completion.
Nothing here was verified by running the route:
this machine's pool was not opened,
no `doctor` and no `zfs` or `zpool` command ran,
no build and no test ran,
and no file of the repository was changed.

Every claim below names the file and line it rests on,
at that base.
Where a record and the code disagree,
the code on `main` holds and the disagreement is listed with both texts.

## The check on the current kernel at 2026-12-11T17:39:40-05:00

Codex ran the ZFS startup probe and recovery in a disposable guest with the workstation's kernel build.
The [guest record](../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
covers `7.3.8-1-cachyos` with OpenZFS userspace `2.4.4-1` and the `2.4.5-1` module.
The [setup runbook](../runbook/zfs-checkout-migration-and-boot-setup.md)
includes the probe dataset and snapshot the startup check needs.
The owner still chooses the migration window.
This evidence does not qualify a release or measure storage on a migrated checkout.

On 2026-12-11T20:23:48-05:00,
Codex also exercised the migration and rollback in a separate Ubuntu guest.
The guest record includes the checkout record,
the comparison with the live pool GUID and the loaded boot plan on return.
The link check covers the installed file.
Live event delivery and backup coverage remain unproved by this run.

## The answer in five lines

- The route is reachable by a person's command in a release,
  for removal:
  `git worktree remove` of a
  slot the route bound runs the whole order since `monochromatic-git-policy-cli-v0.6.1-alpha.53`,
  and `-f` and `-f -f` reach the forced arm since alpha.54,
  alpha.56 and alpha.58.
- For the add,
  the code holds no cut left:
  the one gate that keeps a person's `git worktree add` off the route is the checkout's own dataset name,
  which only the migration makes.
- What is left in code is six pieces,
  none of them that gate:
  four root and sweep pieces that make the route survive a boot and refuse a swapped checkout,
  `doctor`'s report,
  and the watch comparison after a clone fill.
- What is left on the host is the whole of `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
  unrun:
  the runbook says of itself that nothing in it has been applied to this machine.
- The first act of the shortest order is a round's:
  it builds the six pieces,
  which need no host act and no owner decision;
  the owner's word is what the migration itself waits for.

Note added 2026-12-04T19:18:20-05:00:
the six pieces are on `main` now,
each a merge of 2026-12-04:
the watches comparison after a clone fill (`2c049fcbce`),
`zfs-root write-boot-units` (`1c060d6a13`),
the sweep's check of the checkout's immutable covered entry (`6b957824ed`),
`doctor`'s report of the route's checks (`2a0a2933ec`),
`zfs-root shutdown-unmount`'s pass (`efe6496e4f`),
and the sweep's private propagation first (`0902097df3`).
So nothing of the route is left in code
but the skip of the separate ignored-file copy after a successful clone fill,
which `package/git-policy/cli/SPEC.md` line 9446
and `package/git-policy/cli/README.md` line 4633 record as not built;
and every paragraph below that says a piece is built and reached by no command
is the survey's state at 2026-12-04T07:51:24-05:00.

Note added 2026-12-11T12:37:28-05:00:
the claim above that the separate ignored-file copy is not skipped after a clone fill is wrong,
and so are the `SPEC.md` and `README.md` sentences it quotes,
which both documents carried until this round corrected them.
`run_served` asks `run_a_zfs_add` first and returns its answer
(`src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/worktree_copy_forward.rs`),
so an add the route serves never reaches `run_settled`,
the ladder it builds,
or the `synchronize_after` copy that ladder performs;
the forward's controls pin that order,
and a control of the route pins that it still calls `finish_the_add` after the fill
(`add_route_run_tests.rs`).
An add the route declines still copies its ignored files,
which is every add on a checkout the route does not serve.

## 1. The plan's 23 steps, one by one

The plan is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
accepted 2026-11-19.
The release tags are `monochromatic-git-policy-cli-v*`;
each tag below is the first one that contains the commit named,
measured with `git tag --contains <commit>` and sorted with `sort -V`.

Steps 1 to 17 and the code of 18,
19,
20 and 21 are on `main`.
Two of them,
18 and 19,
have code that no command reaches,
and step 19's runbook has not been run.

### Step 1: The binding package, its names and its codec

Built and reached.
The crate `package/zfs/request-to-openzfs-kernel-device` (`Cargo.toml` version `0.1.0-alpha.1`)
sends every raw request the route makes:
the add opens the device behind the gate at
`package/git-policy/cli/src/native/worktree_clone_add_route/add_zfs.rs:145` and asks for the snapshot,
the clone and the mount intent there and at `add_zfs.rs:288`,
and a removal opens the same device at
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:192`
and `:200`.
The first commit is `0b62cf7c674bab3bc8fb6ca4060ee1152dd3a2c9` (2026-11-19T18:19:30-05:00),
first carried by wrapper tag `monochromatic-git-policy-cli-v0.6.1-alpha.45`.
The crate is never published to crates.io,
by the plan's own decision for it.

### Step 2: Live requests, the layout comparison and the guest fixture

Built and reached.
The live calls are the same device calls step 1 names,
and the guest fixture is `package/git-policy/cli/e2e/` with the `mvm` recipes the plan asks for;
a fixture is reached by a guest run and never by a person's command.
The add's later request,
the mount intent at `add_zfs.rs:288`,
is the one a person's add reaches.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.45`.

### Step 3: ZFS recognition in the reflink rung and the ladder's refusals

Built and reached by every person's add on a ZFS checkout today.
`package/git-policy/cli/src/native/worktree/worktree_clone_domain.rs:229` sends a ZFS pair to `one_zfs_dataset`,
and `:324` and `:340` are the refusals a cross-dataset pair meets,
which is why the wrapper's copy of the ignored files clones on this machine today
(`package/git-policy/cli/src/native/health/doctor_filesystem.rs:316` to `:333` prints exactly that).
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.45`.

### Step 4: The descriptor attach, its identity checks and its rollback

Built;
reached by a person's add only on a checkout that is the design's dataset,
which this machine is not yet.
The attach is `package/git-policy/cli/src/native/worktree_clone_mount/`,
and the add waits on it through the mount the slot shows at
`package/git-policy/cli/src/native/worktree_clone_add_route/add_mount.rs:83`.
The first attach that records a slot's identity is
`package/git-policy/cli/src/native/worktree_clone_mount/clone_slot_walk_to_the_slot.rs:287`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.45`.

### Step 5: The root modes in the one executable, and what the release ships

Built and reached.
`package/git-policy/cli/src/native/main.rs:62` hands the words to `git_policy_cli::worktree_clone_mount_handler::run`,
and the installed release answers `monochromatic-git-policy-cli zfs-root --version` with `0.6.1-alpha.61`.
The mode words are `package/git-policy/cli/src/native/worktree_clone_mount_handler/handler_mode_words.rs:35`,
and the dispatch is `handler_mode_dispatch.rs:434` to `:470`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46` (`f0bc59fccc`,
2026-11-25T00:53:29-05:00).

### Step 6: The start-time compatibility gate and the start probe

Built and reached.
Every root mode runs behind the gate (`handler_mode_dispatch.rs:442` to `:465`,
`behind_the_gate`),
the add runs it at `add_zfs.rs:158` (`LiveGate.verdict()`) before its first request,
and the boot unit's `ExecStartPre` runs the probe
(`package/git-policy/cli/src/native/checkout_boot_units/boot_gate_unit_text.rs:119`).
The probe's arms are `package/git-policy/cli/src/native/start_probe/`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.45`.

### Step 7: The intent property, the receipts and the readiness record

Built and reached.
The add writes the intent at `add_zfs.rs:288` and records the unanswered request at
`package/git-policy/cli/src/native/worktree_clone_add_route/add_route_steps.rs:291`,
and the handler publishes this boot's readiness at
`package/git-policy/cli/src/native/worktree_clone_mount_handler/boot_reconcile_mode.rs:175`.
The wait's deadline is `PROVISIONAL_MOUNT_REQUEST_DEADLINE` at
`package/git-policy/cli/src/native/worktree_clone_mount_protocol/mount_request_wait.rs:66`,
still provisional.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.45`.

### Step 8: The attaching sweep for a clone that carries a mount request

Built and reached by the ZED event's own start and by the boot unit.
`HandlerMode::AttachingSweep` is `handler_mode_dispatch.rs:442`,
`boot-reconcile` is `:445`,
and the sweep itself is `boot_reconcile_mode.rs:160` over
`package/git-policy/cli/src/native/worktree_clone_mount_handler/sweep_run.rs`.
Nothing reaches it on this machine,
because no unit and no zedlet is installed here.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.45`.

### Step 9: Unmount from a fresh process, the staging folder and reattach

Built and reached for the unmount a removal asks for;
the all-namespace holder scan is built and reached too.
The removal's unmount request is
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/unmount_request.rs:265`,
and the live holder scan is `removal_command_path.rs`'s `TheLiveHolderScan`
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs`).
Its shutdown half,
`shutdown-unmount`,
still refuses:
see step 19.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46` (`5d93d9cfd7`,
merged `dfcfa3ef8b`).

### Step 10: The add route from registration to verified fill

Built and reached by a person's `git worktree add`,
but only on a checkout that is the design's dataset.
`package/git-policy/cli/src/native/worktree_copying/worktree_copy_forward.rs:330` calls `run_a_zfs_add`,
and the gate that decides is `package/git-policy/cli/src/native/worktree_clone_add_route/add_route_gate.rs:196`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46` (`b01af8c3bd`,
merged `bee6531780`).

### Step 11: The dirty-main restore and the frozen proof

Built and reached inside the add route.
The restore is `package/git-policy/cli/src/native/worktree_clone_add_route/add_fill_restore.rs`
and the proof `add_frozen_proof.rs`,
both first carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46`;
the restore's file landed with `monochromatic-git-policy-cli-v0.6.1-alpha.48`.
Two halves of this step are still not built and are listed in `SPEC.md`'s "What this release does not yet do":
the post-restore check and the `.gitattributes` fence's own write
(`package/git-policy/cli/SPEC.md:5904` to `:5941`).

### Step 12: Unmounted, pruned and moved worktrees

Built and reached.
A prune restores the pointer instead of removing the registration at
`package/git-policy/cli/src/native/invocation/entry_zfs_slot_commands.rs:110`,
and the move refusal
and the slot report are in the same file's module `worktree_clone_move_refusal`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46` (`3f9a4af62c` for the pointer,
`3553f6701c` for the refusal).

### Step 13: The managed Git lock at registration

Built and reached:
the add takes the lock and a removal distinguishes it from a person's and releases it
after the clone's destruction is proved
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_settle.rs:42` to `:51`).
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46`.

### Step 14: Removal: the lineage proof, the plan and the removal intent

Built and reached.
`package/git-policy/cli/src/native/worktree_copying/worktree_removal_of_a_bound_clone.rs:430` calls
`complete_the_bound_clones_removal`
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:163`),
which runs `removal_completion::complete_the_removal`.
The per-slot claim is taken inside that order.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46` for the code and
`monochromatic-git-policy-cli-v0.6.1-alpha.53` for the command path (`a07142defe`,
merged `e8943319b7`).

### Step 15: The deferred-origin checks

Built and reached:
the check before every snapshot request and before the head destroy reads
`package/git-policy/cli/src/native/worktree_removal_deferred_origin_check/` from
`.../worktree_clone_removal_proof_and_plan/removal_destruction.rs:78` to `:82`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46`.

### Step 16: The snapshot batch, the head destroy, origin cleanup and the Git settle

Built and reached,
with the request budget the owner decided.
The batch is `package/git-policy/cli/src/native/worktree_clone_snapshot_batch/` and the budget is
`request_budget.rs:66`,
`THE_REMOVALS_REQUEST_BUDGET_BYTES: usize = 65_536`.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46` for the batch and
`monochromatic-git-policy-cli-v0.6.1-alpha.53` for the whole order.

### Step 17: Cancellation, the cancel command and the forced arm

Built and reached,
including `--force`.
The cancel command is in the management grammar at
`package/git-policy/cli/src/native/invocation/management_arguments.rs:38` and `:215`,
the forced arm is built at `package/git-policy/cli/src/native/main.rs:115` and handed down
`worktree_copy_forward.rs:356`,
and the three waits hold values:
`TERMINATION_WAIT` at `package/git-policy/cli/src/native/worktree_clone_forced_removal/forced_arm_numbers.rs:66`,
`HEARTBEAT_PERIOD` at `:89`,
`STOP_WAIT` at `:163`,
`RELEASE_WAIT` at `:195`.
The count that reaches the arm is two forces:
`.../removal_completion_holder_scan.rs:82` stops a removal with fewer.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.47` for the cancel command,
alpha.54 for the force count (`3316dea634`,
merged `a829e7d09c`),
alpha.56 for the arm threaded from the crate root and its waits (`2688a3e8a4`,
merged `7380197af6`),
and alpha.58 for the destroy's re-ask (`22658f613b`).

### Step 18: `doctor`

Note added 2026-12-04T19:18:20-05:00:
`doctor` reaches the checks and the gather now
(merge `2a0a2933ec`;
`health/doctor.rs`,
`host_route_section`,
which `invocation/entry.rs` hands to the report,
and `machine_route_facts/the_route_section.rs`,
which calls `gather_the_machine_route_facts` and `route_checks` once a run),
so the sentences below are the survey's state and not `main`'s.

Built and reached by no command.
The checks are `package/git-policy/cli/src/native/health/doctor_zfs_route/`,
`route_checks.rs:276`,
and the gather of this machine's facts is `package/git-policy/cli/src/native/machine_route_facts/`.
What would call them is `doctor`'s own report;
nothing does:
`package/git-policy/cli/src/native/health/doctor.rs` names no folder of `health/doctor_zfs_route`,
and the only route-flavoured line `doctor` prints today is the filesystem
section's ZFS paragraph (`health/doctor_filesystem.rs:316` to `:333`) and the group-drop verdict at
`package/git-policy/cli/src/native/invocation/management.rs:421`.
`SPEC.md:967` to `:1005` states the same thing and the owner's V7 answer requires the lines.
The checks first carried by `monochromatic-git-policy-cli-v0.6.1-alpha.46`,
the checks that steps 19 and 20 owe by alpha.53 (`729ff872a8`),
and the gather by alpha.55
(`9ae533a7fb`).

### Step 19: The one-time migration, the immutable entry and the boot and shutdown units

Note added 2026-12-04T19:18:20-05:00:
the code of this step is reached now:
`zfs-root write-boot-units` builds every text with `install_plan` and writes or
prints the plan's files (merge `1c060d6a13`),
`zfs-root shutdown-unmount` runs the pass
(`worktree_clone_mount_handler/shutdown_unmount_mode.rs:123`,
merge `efe6496e4f`),
the sweep checks the checkout's covered entry before its first attach
(`sweep_preconditions.rs`,
`complete_with_entry`,
merge `6b957824ed`),
and both sweeps run the propagation step at their head
(`propagation_step_before_a_sweep.rs`,
merge `0902097df3`).
The migration still has not been run.

Built and reached by no command,
and the migration has not been run.
`checkout_boot_units::install_plan`
(`package/git-policy/cli/src/native/checkout_boot_units/boot_unit_install_plan.rs:74`) builds every unit
file and is called only from tests and from
`package/git-policy/cli/src/native/machine_route_facts/the_facts_a_later_step_owns.rs:159`,
which no command reaches;
the runbook says the same at its "Write the units" section.
`shutdown-unmount` refuses at
`package/git-policy/cli/src/native/worktree_clone_mount_handler/shutdown_unmount_mode.rs:40`,
while the pass it would run is built in `package/git-policy/cli/src/native/worktree_clone_shutdown_unmount_pass/`.
The propagation step is built in `package/git-policy/cli/src/native/checkout_propagation/` and called by nothing,
so the gate's `ExecReload=` and the propagation service's request
(`propagation_unit_text.rs:74` to `:76`) reach a `boot-reconcile` that never sets the checkout private.
The immutable entry's verdict is built (`package/git-policy/cli/src/native/checkout_underlay_entry/`)
and read by no attach:
no file under `package/git-policy/cli/src/native/worktree_clone_mount/`,
`.../worktree_clone_mount_handler/` or `.../start_probe/` names it.
The `record-checkout` mode is reached and writes
`/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json`
(`package/git-policy/cli/src/native/worktree_clone_mount_handler/handler_install_paths.rs:72`).
The migration itself is `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
which says of itself
that nothing in it has been applied to this machine.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.47` for the units,
the entry and the 2026-11-27 guest run,
alpha.54 for the shutdown pass (`b446bea7ab`),
alpha.54 for the propagation step
(`0bcbd08a06`).

### Step 20: Sanoid coverage, the exclusions and the guard's report

Built and reached by no command.
`package/git-policy/cli/src/native/health/sanoid_coverage/` holds the comparison,
and its only caller is `health/doctor_zfs_route/sanoid_report.rs:22`,
which no command reaches.
Writing `sanoid.conf` is a host set the runbook does not cover and the owner's answer of 2026-11-26 makes
the agent's act.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.47` (`82c49229bc`).

### Step 21: Dependency repair and watchers after a clone fill

Note added 2026-12-04T19:18:20-05:00:
both halves of this step's code are built,
and the add's finish calls the comparison
(`worktree_clone_add_route/add_route_run_end.rs`,
`finish_the_add` at line 44,
whose line 96 calls `the_line_about_the_watches`,
merge `2c049fcbce`),
while the skip of the separate ignored-file copy is still not built
(the note added 2026-12-11T12:37:28-05:00 after this section states what is true instead).

Half reached,
half built and reached by nothing.
The repair at the add's end is the copy route's own and runs where the route serves the add
(`package/git-policy/cli/SPEC.md:9349` to `:9351`).
The watch comparison is `package/git-policy/cli/src/native/worktree_clone_watch_rebinding/` and is
called by no command;
the skip of the separate ignored-file copy is not built at all.

Note added 2026-12-11T12:37:28-05:00:
both sentences above about the copy are wrong.
An add the route serves never reaches the ladder's separate ignored-file copy,
because `run_served` asks `run_a_zfs_add` first and returns its answer,
and `SPEC.md` and `README.md` now say that instead of the sentences this section quotes.
First carried by `monochromatic-git-policy-cli-v0.6.1-alpha.47` (`8bec27e461`).

### Step 22: The measurements that size waits and retention

A record,
not code,
and two of its values are in code.
The guest half is `doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`;
the request budget is the owner's `doc/decision/cli-git-zfs-removal-batch-request-budget-is-65536-bytes.md`
and is set at `request_budget.rs:66`.
The three forced waits are set as the session's picks with the owner's veto open
(`forced_arm_numbers.rs:66` to `:195`).
The mount and unmount waits are not sized:
the add's and the removal's both take `PROVISIONAL_MOUNT_REQUEST_DEADLINE` (`mount_request_wait.rs:66`,
30,000 ms),
and step 9's unmount has no constant of its own (`doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
"The values this measurement would support":
"Step 9's unmount deadline has no constant yet").
The storage half has not run.

### Step 23: The host-kernel qualification run

A record,
not code,
and it has run:
its merge is `0c4064831d`
(`doc/planning/cli-git-zfs-step-23-host-kernel-qualification-run.md`),
first carried by `monochromatic-git-policy-cli-v0.6.1-alpha.47`.
What is left is the owner's sentence that the release is qualified.

### Where a record and the code disagree

Each entry gives the record's text and line,
then the code,
then which one holds.

- The design says the forced arm's waits have no value and that therefore no person's command reaches the arm.
  `doc/decision/cli-git-zfs-worktree-design.md:127` to `:132` reads "The waits still have no value (`TERMINATION_WAIT`,
  `HEARTBEAT_PERIOD` and `STOP_WAIT` in `forced_arm_numbers.rs`,
  each an `Option` that is `None`),
  so no person's command reaches the arm."
  The code holds values (`forced_arm_numbers.rs:66`,
  `:89`,
  `:163`,
  `:195`) and the arm is built and threaded (`main.rs:115`,
  `worktree_copy_forward.rs:356`).
  The code holds.
- The design says the forced arm's kernel half "is not" built,
  at `doc/decision/cli-git-zfs-worktree-design.md:114` to `:116`
  ("the half that ends holders and unmounts (the kernel calls) is not").
  `package/git-policy/cli/src/native/worktree_clone_forced_removal/` holds that half and its guest arms,
  and alpha.47 carries it.
  The code holds.
- `SPEC.md:7189` reads "which no command reaches in this release" of `holder_preflight.rs`'s `plan_the_forced_removal`,
  and `:7824` reads "No sentence of this release offers `--force` as a way to end a holder."
  The reading is right about the preflight,
  which has no caller outside its folder,
  and wrong as a reader would take it about `--force`:
  two forces reach the arm,
  and the refusal a removal with fewer prints names them
  (`.../worktree_clone_removal_proof_and_plan/removal_stop_sentences_for_the_holders.rs:79` to `:84`).
  The code holds for the preflight and the sentences;
  the SPEC's second sentence is about printed offers
  and not about the command,
  and reads as a cut it no longer is.
- `SPEC.md:10528` to `:10530` reads of the immutable covered entry
  "which an attach verifies before it serves a clone."
  No attach names it;
  the verdict is reached by the doctor checks and the machine gather only.
  The record's sentence is false on `main`.
  The same claim sits in `doc/planning/cli-git-zfs-worktree-implementation-plan.md:2719` to `:2721`
  ("verified before automated attach") and in
  `package/git-policy/cli/src/native/checkout_underlay_entry/underlay_entry_verdict.rs:8`
  ("the project's answers make the flag a prerequisite of automated attach").
- The plan's step 18 says `doctor` reports the deferred-origin check "as not yet designed until step 15
  lands" in an earlier revision and the passage is amended at
  `doc/planning/cli-git-zfs-worktree-implementation-plan.md:2624` to `:2638`;
  the code's `clone-origin` line exists (`health/doctor_zfs_route/route_checks.rs:276`).
  No disagreement stands after the amendment;
  it is listed because the amendment is easy to miss.
- The design's "What still gates shipping" says the two owed VM measurements "still gate shipping"
  (`doc/decision/cli-git-zfs-worktree-design.md:72` to `:78`).
  Both are shown:
  the deferred-destroy
  refusal by step 15's guest arm (`00ade823e5`) and the forced arm by the guest arm of 2026-11-25 and 2026-11-26.
  The code shipped past the sentence (`alpha.53` to `alpha.58`).
- The plan's status at `doc/planning/cli-git-zfs-worktree-implementation-plan.md:31` to `:35` reads
  "the removal command path stays cut (`df15f27a7a`,
  `64a71a4c9b`,
  and `3ebc78c3dc`".
  The cut's guard file was deleted and the command path wired by `0bb79636df`
  (2026-11-27T22:25:06-05:00,
  first carried by alpha.53).
  The code holds.

## 2. The switches

Every constant,
cut,
refusal or guard in release code that still keeps a person's `git worktree add` or
`git worktree remove` off the route on a machine that has been migrated.
"The route" here is the add route and the removal route the plan builds.

- **The checkout's dataset name**,
  and it is the only structural one.
  `package/git-policy/cli/src/native/worktree_clone_add_route/add_route_gate.rs:209` to `:214`:
  an add whose checkout mount is not the design's dataset returns `Ok(None)` and the ladder serves it.
  `:284` is the read that decides:
  `Err(_another_dataset) => CheckoutMount::OtherDataset`.
  The dataset must be mounted at the checkout path with the leaf name `monochromatic-git-checkout`
  (`package/git-policy/cli/src/native/zfs_mounted_dataset/the_dataset_names_the_design_fixes.rs`),
  because `the_checkout_dataset_at` refuses another leaf at
  `.../the_designs_datasets_in_the_mount_table.rs:316` to `:321`.
  What lifts it:
  the migration of runbook step "Create the two datasets" and "Switch the mounts at the same path",
  and nothing else.
  Measured today:
  `/home/user/Monochromatic` is a folder of `zpcachyos/ROOT/cos/home`,
  and no mount has it as its mount point.
- **The destination's shape.**
  `add_route_gate.rs:171` to `:179`:
  the destination must be a direct child of `<checkout>/.claude/worktrees` with a file name.
  What lifts it:
  nothing but the words a person types;
  this is a shape,
  not a cut.
- **The account companion's refusal.**
  `package/git-policy/cli/src/native/account_companion/companion_parent.rs:71`
  (`the_managed_attach_may_go_ahead`),
  called at `package/git-policy/cli/src/native/worktree_clone_add_route/add_route_run.rs:155`;
  a refusal answers `None` and Git's own checkout serves the add.
  What lifts it:
  a kernel that allows an unprivileged user namespace;
  the refusal prints `user.max_user_namespaces`,
  `kernel.unprivileged_userns_clone` and `kernel.apparmor_restrict_unprivileged_userns` (SPEC `:5430` to `:5470`).
  Not measured here:
  reading the three settings is a host read this round did not need and did not make.
- **A person's own lock words.**
  `add_route_gate.rs`'s route refuses an add that names `--lock`,
  `--reason`,
  `--checkout` or `--no-checkout`
  (`package/git-policy/cli/src/native/worktree_clone_add_route/add_preflight.rs:215` to `:221`).
  What lifts it:
  not typing them;
  the route takes the managed lock itself.
- **A missing clone container.**
  `add_preflight.rs:226` to `:232` refuses an add whose container dataset the pool does not answer.
  What lifts it:
  the runbook's second `zfs create`.
  The sentence's way forward ("mount the container's dataset as setup does") is wrong for a container
  the design makes `mountpoint=legacy` and `canmount=off`;
  it is listed under "Seen on the way".
- **A source the restore cannot prove.**
  `package/git-policy/cli/src/native/worktree_clone_add_route/add_route_decline.rs:97`
  declines the add to the ladder for an untracked nested repository and for a directory where the index records a file.
  What lifts it:
  the settle SPEC names at `package/git-policy/cli/SPEC.md:5923` to `:5939`.
- **A removal of a slot the route did not bind.**
  `package/git-policy/cli/src/native/worktree_copying/worktree_removal_of_a_bound_clone.rs:343` to `:350`:
  only a slot in `MountedManagedClone`,
  `KnownUnmountedClone` or `PendingRemoval`,
  or one forced past a proof that cannot pass,
  runs the route's removal.
  What lifts it:
  a binding record,
  which only the route's add writes.
  On a migrated machine this is not a cut:
  there is nothing else to remove.
- **The wait that ends an add before its mount is proved.**
  `package/git-policy/cli/src/native/worktree_clone_mount_protocol/mount_request_wait.rs:66`:
  `PROVISIONAL_MOUNT_REQUEST_DEADLINE` is 30,000 ms and its own doc says step 22 replaces it.
  The add reads it at `add_mount.rs:45` and the removal at `unmount_request.rs:265`.
  What lifts it:
  the owner's acceptance of a measured value,
  which step 22's record leaves open.
- **The nudge,
  which is off in the build.**
  `package/git-policy/cli/src/native/worktree_clone_mount_protocol/unanswered_requests_folder.rs:99`
  compiles the nudge's path reader only under the feature `zfs-lost-event-nudge`,
  and `.../unanswered_requests_nudge.rs:90` to `:92` answers `None` while the gaps are unmeasured.
  This keeps no add off the route:
  the check before a command is wired and pays one `stat`
  (`SPEC.md:10900` to `:10930`).

Two guards are not switches and should be read apart from them:
`package/git-policy/cli/src/native/source_guard/add_route_issues_no_destroy_tests.rs` fails the day the
add's folder names a destroying entry,
which is the add's failure path keeping its clone;
and the compile-time switch above,
which is a feature and not a refusal.

The guard the brief expected to find,
`source_guard/removal_command_path_writes_nothing_tests.rs`,
is gone:
`git log --diff-filter=D` answers one commit,
`0bb79636df` (2026-11-27T22:25:06-05:00),
"the removal's cut is removed and both documents say what runs",
first carried by alpha.53.
The listing of `source_guard/` on `main` holds no file of that name.

## 3. The host

The page is `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
and it says of itself that nothing in it has been applied to this machine.
Each act below is marked one of three ways:
**(password or root)** for an act the page writes `sudo` on,
**(an agent's act)** for one that needs no root,
and **(the owner chooses)** for the moments only the owner picks.

Whether the account's `sudo` asks for the password is not measured here:
`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md` records that the agent
has passwordless sudo,
and this round ran no `sudo` to test it.
So "password or root" means:
root,
and the account's password only if the account's sudo asks.

### What the page asks, step by step

"Before anything".

1. `sudo lsof +D /home/user/Monochromatic > /dev/null && echo 'a process holds the checkout'`,
   expecting no output:
   **(password or root)**,
   and the test the page gives for the migration's precondition.
2. `git worktree list --porcelain`,
   `findmnt --list ... --submounts /home/user/Monochromatic`,
   `zfs list -H -o name,mountpoint,used,avail -r zpcachyos/ROOT/cos/home`:
   **(an agent's act)**,
   all three are reads,
   and the `zfs list` is a read this round did not make.
3. `du --one-file-system --summarize --block-size=1 /home/user/Monochromatic`:
   **(an agent's act)**.
4. `sudo zfs snapshot "zpcachyos/ROOT/cos/home@before-checkout-migration-$(date --iso-8601=date)"`
   and the snapshot listing:
   **(password or root)**,
   and it changes the pool.
5. `zfs list -H -o name,avail zpcachyos/ROOT/cos/home`:
   **(an agent's act)**.

"Create the two datasets":
two `sudo zfs create` lines,
one with `mountpoint=/mnt/checkout-migration`,
one with `mountpoint=legacy`,
`canmount=off`,
`setuid=off`,
`devices=off`,
both `snapdir=disabled`:
**(password or root)**,
and they change the pool.

"Copy the checkout":
one `sudo rsync --archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse`:
**(password or root)**,
because the destination is root's.

"Verify before the switch":
three `sudo git -C /mnt/checkout-migration` reads and a comparison with the source's own output:
**(password or root)** as written,
because the destination is root's,
and **(an agent's act)** once the folder's permissions allow it.

"Switch the mounts at the same path":
`sudo zfs set mountpoint=/home/user/Monochromatic`,
`sudo zfs mount ...`,
`sudo mount --make-rprivate /home/user/Monochromatic`:
**(password or root)**,
and they change the pool and the mount table.

"Roll back,
if a check fails":
`sudo zfs unmount`,
`sudo zfs set mountpoint`,
`sudo zfs destroy`,
`sudo chattr -i`:
**(password or root)**.

"Protect the covered entry":
`sudo umount /home/user/Monochromatic`,
`sudo chattr +i`,
`sudo lsattr -d`:
**(password or root)**,
and the `chattr` is the only thing that makes the covered entry immutable.

"The key provider the boot needs":
`systemctl list-unit-files 'zfs-load-key*'` and `systemctl list-units --all ...`:
**(an agent's act)**,
both are reads,
and neither needs `--user` because neither names a unit to change.

"Write the route's root-owned files":
`sudo install -D --mode=0755 ... /usr/libexec/...`,
`sudo ln --symbolic --force ... /etc/zfs/zed.d/...`,
`sudo <the file> monochromatic-git-policy-cli zfs-root record-checkout --checkout /home/user/Monochromatic`,
and the `--version` read:
**(password or root)** for the four that write;
the `--version` read is **(an agent's act)**.
The install takes the binary from `package/git-policy/cli/target/release/`,
which is a build this round did not make and the page does not build.

"Write the units":
writing the six files under `/etc/systemd/system` **(password or root)**,
`sudo systemctl daemon-reload` and `sudo systemctl enable --now reconcile-git-worktree-clone-mounts.service`
**(password or root)**,
`systemctl show --property=...` and `systemd-analyze verify` **(an agent's act)**.

"After the boot":
`journalctl --boot --unit=...` and `cat /run/git-worktree-clone-mount-readiness/result`
and `.../propagation/result`:
**(an agent's act)**,
and the reboot above them is **(the owner chooses)**.

Where the page's texts come from,
and the gap:
the page says "Where no program writes the plan yet,
the texts are the ones the release code builds and the host controls assert;
this build reaches the plan from no command and prints it nowhere,
which is the gap the wiring step closes."
That is still true:
`install_plan` has no caller in release code,
and no root mode prints a unit text.
So a person following the page today has the six file names and no text to write into them,
and this is the first of the six pieces in section 5.

### What must be true before the migration starts

No process holds the checkout open,
and every session on this machine is stopped.
The page tests the first with `sudo lsof +D /home/user/Monochromatic` expecting no output,
and states the second in its own words:
"Every Claude Code and Pi session works inside the checkout this page moves."
The owner's answer goes further and says the same:
`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md` reads
"The migration runs while no process has the checkout open,
which means every Claude Code and Pi session is stopped".

What that test does and does not catch,
so a reader can weigh it:

- `lsof +D` descends the tree and lists an open file,
  an open folder and a process's working directory inside it,
  for every account,
  when it runs as root.
  It does not list a process that holds nothing open there and whose working directory is elsewhere,
  which is why the page's second sentence is the real requirement:
  a count of sessions,
  stopped.
- On this machine that count is large.
  `git worktree list --porcelain | grep -c '^worktree '` answered 59 and
  `ls -A /home/user/Monochromatic/.claude/worktrees | wc --lines` answered 61 at 2026-12-04T07:31:32-05:00,
  so every one of those worktrees is a session's place to work and each must be ended first.
- A pool with a nested mount under the checkout would also have to be read first,
  and the page's own inventory (`findmnt --submounts`) is the check:
  `awk` over `/proc/self/mountinfo` for a mount point
  beginning `/home/user/Monochromatic/` answered 0 rows at the same time,
  so this host has none.

### What `doctor` reports on the route, and what answers unknown

Read from the code,
with no `doctor` run.

- `doctor` prints no line of the route's own.
  `package/git-policy/cli/src/native/health/doctor.rs` names no folder of `health/doctor_zfs_route`,
  and `SPEC.md:967` to `:1005` states the same:
  "`doctor` reaches none of them in this release,
  except the add route's own call to the delegation and the dataset checks".
- What it does print about ZFS is two things,
  and neither is the route:
  the filesystem section's three sentences about the reflink and the clone copy
  (`health/doctor_filesystem.rs:316` to `:333`),
  which a checkout on a ZFS dataset gets today,
  and the group-drop report's line where the checkout stands on ZFS
  (`invocation/management.rs:421` to `:425`).
- The checks that exist and answer unknown:
  `backup_coverage_checks.rs:49` answers `unknown` always,
  and says so in its own doc ("the arm that reads it is not built");
  and any check whose fact the machine refuses to give answers unknown with the read's own words,
  through `machine_route_facts/the_unknown_a_failed_read_answers.rs`.
  Every other check answers pass or a finding that names the failing field,
  once a gather hands it facts.
- So on this machine the immutable entry,
  the boot plan,
  the propagation,
  the holders,
  the readiness,
  the store and the delegation are all reported by nothing at all,
  and the runbook's step "Protect the covered entry" says as much:
  "`doctor` reports it once plan step 18's wiring adds the line."

### Do the runbook's five corrections still match the code?

The page marks five corrections **Corrected 2026-11-27** and adds one section **Added 2026-11-27**.
Each is a shell act;
the only one with code behind it is the fourth,
and the added section is the one the code answers most tightly.

- The snapshot's name carrying the day the operator runs it (step 4 of "Before anything"):
  no code names that snapshot,
  so nothing contradicts it.
  Matches.
- The checkout dataset made once,
  at the staging mount point (step "Create the two datasets"):
  the page now has one `zfs create` for it and "Copy the checkout" has none.
  No code names a mount point for the dataset,
  so nothing contradicts it.
  Matches.
- The `rsync` block no longer creating the dataset a second time:
  matches the page's own text.
- The switch block no longer unmounting a path that is not a mount,
  and adding `mount --make-rprivate`:
  this one is the code's.
  The decision `doc/decision/cli-git-zfs-checkout-propagation-repair.md` says a mount that replaces the
  checkout's own comes up shared,
  and the code that would set it private is built and called by nothing
  (`checkout_propagation`,
  `SPEC.md:10608` to `:10626`).
  So the page's hand-typed `--make-rprivate` is still the only thing that makes the checkout private at
  that moment,
  and the correction matches the code exactly:
  it is needed until the wiring lands.
  Note added 2026-12-04T19:18:20-05:00:
  the wiring has landed (merge `0902097df3`),
  so a hand-typed `--make-rprivate` is the way until the boot units are installed,
  and every root run after that sets the checkout private first
  (`worktree_clone_mount_handler/propagation_step_before_a_sweep.rs`).
  The page says as much:
  "until the boot units exist nothing else makes the checkout private."
- The rollback block's `zfs unmount` by dataset and its `chattr -i`:
  the verdict's sentences read the flag only while the path is unmounted and name
  `chattr +i <checkout path>` as the way back
  (`checkout_underlay_entry/underlay_entry_verdict.rs:69` to `:75`),
  and the page's step says to verify the flag after every reimport,
  restore or rollback.
  Matches.
- Added 2026-11-27,
  the key provider:
  the boot gate's key lines are conditional on a unit the fact names
  (`checkout_boot_units/boot_gate_unit_text.rs:103` to `:106`),
  which is what the page describes,
  and the page's `systemctl list-unit-files` reads are the way to learn whether this machine has one.
  Matches.

Two more of the page's claims that a reader would check against the code,
both still true:
the gate's bounds are `5min` and `1min` (`checkout_boot_units/boot_unit_names.rs:66` and `:73`),
and `zfs-root shutdown-unmount` "still refuses in this build"
(`worktree_clone_mount_handler/shutdown_unmount_mode.rs:40`).

## 4. What the owner still decides

- Whether the release is qualified:
  the plan's step 23 asks the owner to declare it after the run that merged as `0c4064831d`
  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
  step 23,
  and the handover's "Step 23's host-kernel qualification run merged as `0c4064831d` ... the owner declares the release
  qualified or not").
- The moment of the migration:
  `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
  "The moments everything stops",
  "You pick,
  I prepare (Recommended)".
- Whether this machine is rebooted,
  and when:
  the same section,
  which says a reboot "stays the owner's to choose,
  because it ends every session and the desktop,
  and because a reboot on this machine's SSD can make uncommitted data unreadable".
- The mount and unmount waits,
  and step 22's other values:
  the record leaves each unset until the owner
  accepts one (`PROVISIONAL_MOUNT_REQUEST_DEADLINE`'s own doc at `mount_request_wait.rs:44` to `:63`,
  and `doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
  "The values this measurement would support":
  "None is set,
  and the constant in code stays as it is until the owner accepts one").
  The handover already holds this:
  "the values of step 22 in code,
  the mount and unmount deadlines and the forced waits:
  the owner's acceptance,
  by the step 22 record's own sentence".
- Whether the three forced waits,
  set as the session's picks,
  stand:
  they are "this session's picks with the owner's veto open,
  not the owner's answers" (`forced_arm_numbers.rs:13` to `:20`,
  citing `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "The three waits,
  which are the session's picks with the veto open").
- Whether the propagation service and its drop-in stay:
  the accepted decision takes that pair "provisionally:
  it is dropped if the guest measurement shows that it misses a replacement typed by hand
  or that it loops" (`doc/decision/cli-git-zfs-checkout-propagation-repair.md`,
  "Which triggers the route adds"),
  and the measurement is the guest arm in `checkout_propagation/propagation_guest_arms_tests.rs`.
- Whether step 22's storage measurement runs on the real pool:
  the owner's answer makes the agent's act,
  "You run both (Recommended)",
  and the plan's step 22 still says the half "names its method before it runs".

## 5. The shortest order from today to a person's add taking the route on this machine

Each line names who acts and what it waits for.
"The coordinator" is the session that merges the rounds;
"a round" is one Pi run with its own worktree.

1. A round builds the six pieces of section 2's list that are code,
   in the order of `briefs.json`
   (the setup mode,
   then the shutdown mode,
   then the sweep's underlay check and its propagation,
   then `doctor`,
   then the watch comparison).
   It waits for nothing that is not merged:
   all six build on `main` today,
   and the second waits for the first because both change the mode grammar's own files.
2. The coordinator merges those branches as they end,
   and checks that the release job carries them.
   It waits for each round's green run on a rented machine.
3. The coordinator cuts a release that carries them and installs it on this machine,
   with the root-owned file at `/usr/libexec/monochromatic-git-policy-cli/` and its ZED link.
   It waits for step 2,
   and for the owner's word if the owner wants to choose the moment.
4. A round runs step 22's storage half,
   read-only first,
   on this machine's pool after the migration.
   It waits for step 5,
   and its numbers are what the owner accepts before the mount and unmount waits are sized.
5. The owner,
   on the coordinator's word that everything is committed and pushed,
   chooses the moment and every session on this machine stops;
   then the migration of the runbook runs,
   as the agent's act with sudo:
   the two datasets,
   the copy,
   the verification,
   the switch,
   the immutable entry,
   the key provider,
   the root-owned configuration,
   the record,
   the units,
   and the enable.
   It waits for steps 2,
   3 and 5,
   and for removal to exist,
   which it does.
6. The owner chooses a reboot,
   if the boot arm is to be run on this machine,
   and the coordinator reads the two records on the other side.
   It waits for step 5.
7. A round runs step 23's qualification on the host kernel,
   and the owner declares the release qualified.
   It waits for step 5 and for the owner's sentence.
8. Any person's `git worktree add` in the checkout then takes the route.
   It waits for steps 5 to 7,
   and for nothing in code:
   the add route's one gate is the dataset step 5 creates.

The order is the plan's own order for steps 19,
22 and 23,
with the code pieces pulled before the migration because the migration installs the units the first piece writes.

## 6. What is held behind the route

The label `blockedBy:zfs-route` is the record,
and its description reads "Waits for the Git wrapper ZFS worktree route (owner hold on heavy worktree use,
2026-11-18)".
`gh issue list --label 'blockedBy:zfs-route' --state open` answered 20 at 2026-12-04T07:44-05:00.

- 6367,
  "Wipe the old SATA and NVMe drives once the ZFS route is released (held by the owner)":
  the body holds it "by the owner's order:
  the old drives stay locked,
  read-only and untouched until the migration is done and the ZFS route is released".
- 6377,
  "Find how many agents this machine can run at once on the new drive (held for the ZFS route)":
  held "by the owner's order of 2026-11-18:
  the search waits for the Git wrapper's ZFS route",
  and it carries no label today,
  so the record is its body alone.
  The owner's answer of 2026-12-02,
  "Hold is over (Recommended)",
  took the hold off 6377 and three others
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The hold of 2026-11-18 on heavy worktree use is over"),
  and 6377 still reads as held in its body.
- 6387,
  "Retry a finished worktree the automatic removal kept at every later sweep":
  the label,
  and the body's own note that "the run for this was not queued".
- The other 17 open issues carrying the label:
  6316,
  6358,
  6370,
  6373,
  6376,
  6378,
  6381,
  6383,
  6385,
  6391,
  6392,
  6426,
  6428,
  6431,
  6435,
  6439,
  6445, 6446.
  One of them is stale:
  6370's work merged as
  `1be5690f056fe588a7104f1d22f0ff72100a8260` (2026-12-04T06:34:53-05:00) and the label stays on it,
  which is listed under "Seen on the way".

## Seen on the way

- `package/git-policy/cli/src/native/worktree_clone_add_route/add_preflight.rs:230` advises
  "mount the container's dataset as setup does" for a container dataset the design creates with
  `mountpoint=legacy` and `canmount=off`,
  which is never mounted;
  the act that answers the refusal is the runbook's second `zfs create`.
- Issue 6370's work is merged on `main` (`1be5690f05`) and its `blockedBy:zfs-route` label still stands.
