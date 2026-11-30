# A two-force removal ends what stops the clone's own unmount, before the plan: the shapes, and what they were measured to do

## Status

Unapproved and non-final:
the owner declares completion.
Written from commit `91382461befa52598ab6932ac632d64acd0c8bd2` (`git rev-parse HEAD`)
in a round whose first read of the clock was 2026-11-30T17:56:26-05:00
(`date --iso-8601=seconds`),
by a Pi run on a second-vendor model,
not by the project.
It puts a design to the project and changes no source file and no test:
only this page,
its evidence folder and one record of a tool's behaviour are new.
Merged `origin/main` again before the first commit at `16d3943026`,
which moved two passages the page quotes in one record the page cites and nothing it rests on:
the quotations were re-read at the merged tree and the checker reports them matched.

What it establishes:
seven shapes,
six of which would end,
before the destruction plan is written,
the process that stops the clone's own unmount;
for each,
the order of its steps,
what stands on disk and in memory at every point where the removal can die,
what a second run finds,
what the person sees when the holder is their own shell or an ancestor of the command,
and what cannot be undone;
what the kernel and a ZFS pool do at the places the shapes rest on,
measured in a rented guest with a control that can show the opposite;
the refusals a design still makes,
with the sentence each would print;
and one question for the project,
with its options ranked.

What it does not establish:
nothing here was built,
so no shape has run inside the wrapper and no claim about a shape's behaviour rests on an invocation of it.
Every claim about behaviour is marked with what it rests on:
a real invocation in the guest,
the producer's source,
or an inference from reading.

## The sentence a person meets today

A worktree of this repository lives on a ZFS clone,
its own dataset mounted at its slot under `.claude/worktrees/`.
`git worktree remove --force --force <slot>` asks the installed root handler to unmount the clone,
and the handler binds a staging folder in the account's cache,
makes the bind private,
moves the clone onto it,
proves the placement,
and unmounts there.
A process of the command's own mount namespace whose working directory,
open file,
running executable,
mapped file or root lies inside the clone makes that unmount refuse `EBUSY`
(measured,
"A plain unmount refuses while a holder stands").
The handler's busy answer moves the clone back to its slot and files `cancelled`
(`package/git-policy/cli/src/native/worktree_clone_unmount/unmount_pair.rs`,
the `EBUSY` arm,
and `package/git-policy/cli/src/native/worktree_clone_mount_handler/sweep_unmount_answers.rs`,
the `ReattachCause::Busy` arm),
and the wrapper stops with the sentence at
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:305`.
Its own words about this holder:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:305 -->
```text
The commonest holder is a process of this command's own mount namespace whose working directory or open file is inside the clone, such as a shell standing in the slot: no read of this release names one, and no force count ends one, so leaving that folder or ending that job is what frees this unmount.
```

So the commonest holder is named by no read and ended by no count,
and the reason it is not is the order of the removal's steps rather than a missing mechanism:
the enders exist (`the_acts_shapes_and_endings.rs`,
`the_childs_act.rs`,
`the_detached_child.rs`),
and the read that names the holders of a fresh all-namespace scan is made after the unmount.

## What the records decide

### The accepted design ends the holder before the clone's own unmount

`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
accepted on 2026-11-23
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`),
states the rule:

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2132-2134 -->
```text
No forced removal may end a process or change a mount before it knows it can finish with every holder namespace it will meet.
The preflight is read-only and runs over every holder namespace before the first structural act,
the first signal and the first unmount:
```

and its fixed order:

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2247-2255 -->
```text
The order is fixed:
the preflight over every holder namespace;
the holder namespaces are handled in namespace-inode order,
so two runs meet them in the same order;
then the structural stage over every namespace (way 8's open and check,
or way 7's slave change and directory);
then the signal stage over every namespace;
then the unmount stage over every namespace (way 8's unmount,
or way 7's move and unmount).
```

A holder of the second kind,
which the design calls a path holder,
is one of the holders that order covers:

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1468-1474 -->
```text
- a task whose working directory,
  open file,
  running executable,
  mapped file,
  root,
  thread working directory or bound unix socket lies inside a mount of the clone,
  which the scan does not report and which the handler's own walk finds.
```

The design's own one-removal step list puts the read first and the clone's own unmount last but one:

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1708-1710 -->
```text
3.  It scans before it moves anything and publishes the scan file,
    then runs the read-only preflight over every holder namespace ("The preflight").
   A structural refusal there refuses the removal before any signal and any mount change.
```

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1726-1729 -->
```text
6.  It scans again,
    moves the clone to staging,
    unmounts its own mount without force and without lazy detach,
    and files the scan file and then `done`.
```

None of that read or of those stages is reached by a command today:
the read the design calls the preflight,
`plan_the_forced_removal`,
has no caller outside its own folder's tests and the source guard's list
(`rg -n plan_the_forced_removal` over `package/git-policy/cli`,
whose only non-test hit is the re-export at `src/native/worktree_clone_forced_removal/mod.rs:473` and the definition at
`holder_preflight.rs:445`),
and the two stages between the read and the unmount,
`make_the_way_ready` and `take_the_copy_out`,
are imported only inside a `#[cfg(test)]` re-export
(`src/native/worktree_clone_forced_removal/the_copy_taken_out_of_a_namespace.rs:45-52`).

### The answer of 2026-11-28 puts the plan before the fork, and the plan cannot be written before the unmount

<!-- quote-block: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1059-1075 -->
```text
> How:
> after writing the destruction plan the wrapper forks;
> the child starts its own session,
> changes to a directory outside the clone,
> ignores SIGHUP,
> records itself as the requester and makes the act;
> the parent exits.
> What you see:
> the shell dies,
> the clone is gone,
> and the removal's own lines are in its receipt and plan,
> not on the dead terminal.
> Gives up:
> the terminal output and the exit status.
> Leaves open:
> whether a failure in the detached child is also printed by the next command,
> and how long a plan stands when the act never finishes.
```

The plan is written only after the clone has left its slot:

<!-- quote-block: doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:1361-1365 -->
```text
The first write sits at step 4,
after the unmount and the proof,
which is the proposal's order and also the honest
one:
a plan written earlier would name an unmount that never happened.
```

So the answer's fork sits after a step the holder prevents,
which is the whole difficulty:
for the holder in question the plan cannot exist,
and the fork waits for the plan.

### The answer of 2026-11-30 ends it before the plan

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4177-4188 -->
```text
- Which half of the answer of 2026-11-28 gives way for a shell standing in the clone,
  where the unmount refuses,
  the plan waits for the unmount,
  and the fork waits for the plan:
  "End it before the plan (Recommended)".
  The removal ends a process that holds the clone through its working directory,
  an open file,
  its executable or a mapped file,
  so that the unmount can succeed.
  The yes decides only that the words "after writing the destruction plan" do not hold for this holder;
  how the removal gets there is a design still owed,
  and it comes back to the owner.
```

Three things are therefore settled and one is not:
the holder is ended,
it is ended before the plan stands,
and it is ended so that the unmount can succeed;
where the ending sits among the removal's steps,
and what stands if the removal dies beside it,
is this page's question.
The same answer's first half decides what happens to refusals made from reads before the clone leaves its slot,
and that half is another round's build
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4166-4176`).
This page reads that build as a sibling:
the refusals it makes and the endings this page designs both need a read,
and the read is the same read,
but neither waits on the other.

### The build's order, as it stands

The removal reads no holder before its first mount change,
on the wrapper's side and on the handler's:

1.  The entry makes the staging folder and asks the unmount
    (`removal_entry_unmount_and_plan.rs:149` and `:153`),
    and the resumed path repeats that at `removal_resume.rs:310` and `:314`.
2.  It verifies the answer and publishes the plan
    (`removal_entry_unmount_and_plan.rs:154` and `:184`;
    `removal_resume.rs:315` and `:341`).
3.  Only then,
    at two forces,
    the act is asked,
    and its first step is the fresh scan
    (`removal_act_the_order_asks_for.rs:79`).
4.  The handler's unmount turn reads no holder before it moves the clone:
    its documentation lists the checks,
    the staging folder,
    the bind,
    the move,
    the placement proof and the pair's unmounts,
    and no scan
    (`src/native/worktree_clone_unmount/unmount_turn.rs:1-30`),
    and the handler's all-namespace scan mode is reached from the `holder-scan` mode word alone
    (`worktree_clone_mount_handler/handler_mode_dispatch.rs:457`).

The act's own module says what that order costs:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:75-79 -->
```text
///  It runs after the entry's unmount and plan,
///  so a refusal here has already changed the slot,
///  and a holder that holds the clone through its working directory in the command's own namespace is
///  named by no read of this file:
///  an unmount such a holder refuses stops the removal before this act is asked.
```

### The three pieces every shape reuses

Three pieces of the route already exist and every shape below reuses them,
so the page names them once.

The **never-end set** (`src/native/worktree_clone_forced_removal/the_never_end_set.rs`)
is the tasks of the requester's own unit,
not the command's session:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_never_end_set.rs:14-18 -->
```text
//!  The set is the requester's own unit and not the command's session or its ancestors:
//!  a removal started in a scope spares the scope's own tasks,
//!  and the shell that launched that scope is outside the set and is ended like any other task if it holds the clone,
//!  which is the correction "A scope,
//!  and the shell that launched it" makes to the earlier revision.
```

The manager,
the first process and anything above the requester's own unit are never ended by any count.
That set is the design's preflight's,
and shape 1 uses it,
because shape 1 is that preflight.

The set the act weighs today is the other one:
`the_command_may_not_end`
(`the_acts_shapes_and_endings.rs:403-417`) spares the command itself,
its session leader and every ancestor of the command,
and a holder in it is what makes the act fork,
because a command cannot end the session it prints into.
Its own documentation says a later round replaces it with the requester's unit's tasks,
and until then a shell in another terminal is outside it and is ended like any other task.

The **detached child**
(`the_childs_act.rs`,
`the_detached_child.rs`) is the process that may end a holder the set spares:
it starts its own session,
changes to `/`,
ignores `SIGHUP`,
takes the claim over,
rereads the plan it acts for,
and makes the rest of the removal.
It is reached only from the act,
and the act is asked only after the plan.

The **busy answer with its checked reattach**
(`src/native/worktree_clone_unmount/unmount_pair.rs`,
the `EBUSY` arm) is what a refused unmount leaves:
the clone is put back at its slot,
the bind is unbound when it is empty,
and the receipt carries `cancelled`,
the reattached mount's identity,
and the word `bind-gone` or `bind-present`
(`sweep_unmount_answers.rs`,
the `ReattachCause::Busy` arm).
The receipt's own words do not name the cause:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_mount_protocol/clone_mount_receipt.rs:171-173 -->
```text
    /// The unmount stopped short and the clone was put back at its slot,
    /// or the turn refused before it moved anything.
    Cancelled,
```

So today a wrapper cannot tell a busy roll-back from a refusal made before the bind,
and the wrapper's verification refuses both before any plan is written
(`verify_the_answer`,
`unmount_request.rs:375-391`).

### The gate read's two shapes, and which of its findings held

A second pass by a reader of the same vendor
(`/home/user/temp/agent/gate-read-of-the-forced-removals-order-record-2026-11-30/keep/review.md`,
whose own words are "Second pass (same vendor),
not an independent review") named two shapes under its "Way 5":
a fork before the unmount,
and an ending after a first refused unmount followed by a second attempt.
This page designs both,
and six more.

Its findings that held,
each opened at the source before this page used it:

- The build's first mount change precedes its first holder read,
  on the wrapper's side and on the handler's,
  and the design's preflight is called by nothing.
  Held,
  and re-derived above from `rg` over the package and from the two module docs.
- The act forks when one holder is in the set the command may not end,
  and ends the rest here
  (`the_act_the_removal_asks_for.rs:151-157`).
  Held.
- The handler's busy answer reattaches under a check.
  Held,
  at `unmount_pair.rs` and `sweep_unmount_answers.rs`.
- The block at `the_copy_taken_out_of_a_namespace.rs:45-52` is a test-only re-export and not a call,
  so the structural and unmount stages have no live caller.
  Held.
- A built sentence claims nothing changed after the plan:
  "Nothing was changed and nothing was ended:
  the clone,
  its snapshots and the Git registration are as they were."
  That sentence is reached from the act's unit guard,
  which is asked after the unmount
  (`the_refusal_sentences.rs:378`,
  cited by the second pass),
  and it is true of that guard's own subject only if the unmount is put before it.
  Held as a contradiction,
  and it is one of the reasons shape 7 exists.

Other findings of it,
weighed again:

- It calls the never-end set "the caller's session or its ancestors",
  and that held for the set the act weighs with:
  `the_command_may_not_end` spares the command itself,
  its session leader and every ancestor
  (`the_acts_shapes_and_endings.rs:403-417`).
  The unit's set is the design's preflight's (`the_never_end_set.rs`),
  which no command reaches,
  and the act's own note says a later round puts that set in the act's place.
  So a shell in another terminal is ended in place either way,
  and the shell whose session the removal runs in is the one both sets spare.
  The second pass therefore named the act's set and not the preflight's,
  and this page's second revision recorded the finding as one that did not hold,
  which was wrong.
- It says "for the caller's own shell both need the fork before the plan",
  which is right,
  but it does not notice that the receipt cannot distinguish the busy roll-back from a pre-bind refusal,
  so the first step of the second shape is a change to the receipt's vocabulary rather than a read of an existing word.
- Its statement that the wrapper's scan "would refuse every removal" is right only for `the_holder_lines`,
  which merges the reader's own namespace with the others;
  the scan keeps `own_mounts` and `holders` apart
  (`clone_holder_scan/holder_scan.rs:215-217`).
- Its "what was not verified" section says nothing was run,
  so none of its behaviour claims is a measurement,
  and the ones this design rests on are measured in the guest instead.

## What the kernel and the pool do

Each claim below is one arm of one script,
`holders_probe.py`,
run as root in a guest rented for this round,
and kept whole in this page's evidence folder.
Every arm runs a control on the same mount before the action,
so an arm that shows a refusal also shows that the same call succeeds with no holder,
and an arm that ends a holder also shows the same mount unmounting after it.

The guest:
Ubuntu 26.04,
kernel `7.0.0-28-generic`,
OpenZFS `zfs-2.4.1-1ubuntu5.1` with `zfs-kmod-2.4.1-1ubuntu5`,
a 2 GiB file-backed pool `zkpool` at `/zkpool.img` inside the guest,
its dataset `zkpool/clone` mounted at `/slot`.
Nothing here touched a pool of any host,
and no ZFS command ran on this workstation.

### A plain unmount refuses while a holder stands

Each arm makes a bind mount,
shows the same call unmounting it with no holder,
starts one holder that reaches the mount through the mount itself,
and asks for the unmount.

- A working directory inside the mount:
  `umount2` answers errno 16,
  and after the holder is ended the same call answers 0.
- An open file read through the mount:
  16,
  then 0 after the end.
- A file opened and then unlinked through the mount:
  16,
  then 0.
  The path no longer names the file,
  and the holder still holds the mount.
- A `MAP_SHARED` mapping of a file in the mount:
  16,
  then 0.
- A `MAP_PRIVATE` mapping of the same file:
  16,
  then 0.
- A running executable whose file was reached through the mount
  (`/proc/<pid>/exe` reads the mount's path):
  16,
  then 0.
- A process whose root is the mount:
  16,
  then 0.

The control is the first line of each arm,
and it is the arm's own negative:
the same mount,
the same call,
no holder,
errno 0.

### What a signal leaves behind

- A holder stopped with `SIGSTOP` still refuses the unmount (16),
  so a count that stops a job rather than ending it frees nothing.
- A holder killed with `SIGKILL` and never reaped,
  whose parent stayed alive so that `/proc/<pid>/stat` read `Z`,
  no longer holds the mount:
  the unmount answered 0 while the zombie stood.
  The wrapper therefore need not wait for its own children to be reaped before the unmount,
  and the reference a holder keeps goes at exit rather than at reaping.

### An unmount that detaches ends nothing and releases nothing

This is the mechanism of the option the project passed over,
and the arm shows why it cannot be a shape that ends nothing.

Over a bind mount,
with the working-directory holder standing:
a plain unmount answered 16,
`umount2(MNT_DETACH)` answered 0,
the row left `/proc/self/mountinfo`,
a fresh path lookup at the point named the now-empty underlying folder,
and a new mount at the same point was accepted and unmounted again.
The detached copy lived on in the holder,
whose own working directory still listed the copy's own rows,
and whose `/proc/<pid>/cwd` no longer printed a path.

Over the clone's own dataset mount at `/slot`,
with the same holder:
a plain unmount answered 16,
the detach answered 0,
the row left `mountinfo`,
`zfs list -H -o name,mounted,mountpoint` then read `zkpool/clone no /slot`,
and `zfs destroy` refused:

```text
# the-arms-in-the-guest-run-4.txt, arm zfs-lazy-destroy
cannot destroy 'zkpool/clone': dataset is busy
```

With no holder at all,
the same destroy answered 0
(the arm `zfs-control-destroy`,
which is the control that can show the opposite).
After the holder was ended,
the destroy answered 0 on its first attempt,
so the refusal was the detached copy's claim and not a delay.

The pool also allowed the dataset to be mounted again while the detached copy was held
(`zfs mount` answered 0 and a new row appeared at `/slot`),
so the state a lazy detach leaves is one dataset with a mount the namespace no longer lists and a second one it does,
and neither the pool's own `mounted` column nor the mount table names the first.

### The clone's own dataset mount under a holder

With a working-directory holder inside `/slot`:
`zfs unmount zkpool/clone` answered 1 with `cannot unmount '/slot': pool or dataset is busy`,
`umount /slot` answered 16,
and after the holder was ended `zfs unmount` answered 0.
With no holder the same `zfs unmount` answered 0.
The dataset's own mount behaves exactly as the bind does,
which is what lets the shapes be designed over the staging bind.

`zfs unmount -f` is no way past a holder:
with the holder standing it answered 1 with the same message,
the mount table still carried the mount,
`zfs list` still read `mounted=yes`,
and the destroy that followed answered 1 with `cannot unmount '/slot': pool or dataset is busy`.
Whatever the flag does on another filesystem,
on this pool it neither ends nor detaches.

### A session leader's death takes its foreground group with it

The answer of 2026-11-28 has the child start its own session and ignore `SIGHUP`,
and the reason is measurable.
Through `script -q -e -c`,
a command becomes the session leader of a new terminal,
which is the shape of a shell in a terminal.
The leader started a child in its own process group and then killed itself with `SIGKILL`:

- The child that did nothing was gone:
  it wrote nothing,
  which is the terminal hang-up reaching the foreground group.
- The child that ignored `SIGHUP` wrote its file and survived.
- The child that called `setsid` itself wrote its file and survived.

So a wrapper that must end the shell that holds the clone is dead at that moment unless it is
neither in that session nor reachable by the hang-up,
which is what the detached child is for,
and the parent of that child cannot wait to print the outcome:
by the time the shell dies the terminal is gone.

### What these arms do not show

- They do not show the wrapper,
  the handler or the pool's clone hot path:
  every mount is a bind over the guest's own file system or the pool's own dataset,
  and the clone's real dataset has a snapshot lineage and a `zfs clone` parent that none of these mounts has.
  The design's own record says the same about its arms (its `Tier 2` is unrun).
- They do not show two accounts,
  a system unit,
  a user namespace or a locked copy.
- They do not show a second unmount request after a refused one,
  which is the handler's turn machinery and not the kernel's.
- They do not size any wait:
  no timing is reported here,
  because none was measured against a control arm.

## The ground every shape starts from

Every shape keeps the steps a removal already takes and moves one thing among them.
The steps,
by source,
with what each leaves where:

1.  The claim on the slot (`removal_slot_claim`),
    a file under the wrapper's record folder.
2.  The proof:
    the binding record,
    the lineage,
    the bookmark rule.
3.  The staging folder in the account's cache
    (`removal_entry_unmount_and_plan.rs:149`).
4.  The unmount request under a fresh nonce,
    the `unmount` property on the clone,
    and the wait on the receipt (`:153`).
5.  The verification of the receipt (`:154`) and the registration proved again (`:164`).
6.  The plan's first write and its publication (`:184`).
7.  At two forces,
    the act:
    a fresh all-namespace scan,
    the weighing,
    the endings here or in the detached child.
8.  The destroys:
    each snapshot's request and the head destroy,
    each after a fresh scan.
9.  The settle and the claim's release.

The plan's own reader decides whether a standing plan can be resumed:
a plan is adopted only while the clone's `unmount` property still names a request,

```text
# a destruction plan stands for `<clone>`, and the clone's own `unmount` property names no request this run may go on from, so nothing proves the unmount the plan claims.
```
 which is the sentence at `removal_stop_sentences.rs:262`
and the check at `removal_resume.rs:385-410`,
 and a slot whose claim a live process holds is refused with the sentence at `removal_stop_sentences.rs:85`,
which says a claim whose process has gone is taken over by the next command.

Two states follow,
and every shape below is judged by which of them it can leave:

- **A plan with no unmount,
  or an unmount with no plan.**
  The first is a state no reader accepts today,
  so a plan written before the unmount is a new state for every reader of the plan.
  The second is a state no reader accepts either:
  the next run's entry proves the slot and finds no clone there,
  no plan stands to resume,
  and the hand's way back is to mount the clone at its slot again,
  which no sentence says.
- **A claim whose process has gone**,
  which the next run takes over by the claim's own rule,
  and which is the one death state the route already handles with a sentence.

## The shapes

Seven shapes are designed.
Six end the holder and one does not.
Of the six,
one ends it inside the handler (shape 1),
one after the kernel's own refusal (shape 2),
two inside the account's own process before the unmount (shapes 3 and 7),
one by the whole removal re-executing itself (shape 4),
and one with the plan moved before the unmount (shape 5).
The one that does not end it is the option the project passed over,
kept here because the question is asked about a removal that must both unmount and destroy.

### Shape 1: the handler ends the holder inside its own unmount turn

The unmount request already carries the force word and the caller word as clone properties
(`forced_removal_words.rs:32` and `:44`),
and the handler already proves the wrapper's number,
start time and recorded parent and walks the chain
(the design's step 2).
This shape spends that authority on the path holder.

Its steps:

1.  The wrapper writes the caller and force properties and the intent,
    then waits.
2.  The handler verifies the slot and the claim and proves the caller.
3.  Before the bind,
    it runs the design's path-holder read over the caller's mount namespace:
    each task's working directory,
    open descriptors by mount id,
    `exe`,
    `map_files`,
    `root`,
    each thread's working directory,
    and bound unix sockets.
4.  It weighs every holder against the never-end set.
    A holder in the set refuses `caller-protected-holds` here,
    before the bind,
    with nothing moved and nothing ended.
5.  Every other holder is pinned,
    asked with `SIGTERM`,
    waited for,
    and killed with `SIGKILL`.
6.  The turn then runs as it does today:
    bind,
    private,
    move,
    placement proof,
    unmount.
7.  The receipt answers `done`,
    and the wrapper writes the plan and asks the act for the holders of other namespaces.

Where it can die,
and what stands:

- Before the read:
  nothing moved,
  nothing ended.
- Between the read and the first signal:
  nothing moved,
  nothing ended.
- Between the first signal and the unmount:
  the ended jobs are gone for good,
  the clone stands at its slot,
  no plan stands,
  the intent property stands,
  the claim stands.
  A second run is a fresh removal,
  and its unmount succeeds because the holder is gone.
- Between the move and the unmount,
  on a `Retained` answer:
  the clone stands at the staging point and no plan stands,
  which is a state today's route already reaches when a non-`EBUSY` call refuses after the move,
  and it is the one state no reader recovers from without a person.
- After the unmount and before the plan:
  today's window,
  unchanged.

What the person sees:

- A shell of another terminal,
  or a build job that changed into the clone,
  is ended;
  the removal finishes and the receipt and the report name the holder by namespace and task.
- A shell of the removal's own unit,
  which is what holds when the removal is run from a terminal standing in the clone,
  is refused before the bind:

  ```text
  two forces were given, and the holder at <the shell's line> is a task of this command's own unit, so this command may not end it: nothing was ended, nothing was unmounted, and no destruction plan was written.
  ```

  The person's shell survives and the worktree is still at its slot.
- An ancestor,
  such as the agent that started the shell,
  is refused the same way unless it is outside the requester's unit,
  in which case this shape ends it and with it everything below it.

What cannot be undone:
the ended jobs and their unsaved work,
and a `root` read that ended a process of another account,
which no cancellation restores.
What it costs:
a new read in root,
which is the design's matcher (its `L14`) and the largest piece of any shape here,
a channel that carries the force and caller words into the turn,
and endings whose mistakes are root's.
What it gives up:
the caller's own shell,
which is the case the 2026-11-28 fork exists for.

### Shape 2: end what the refused unmount proved holds it, and ask again

The kernel's refusal is the most precise read there is:
the unmount answered `EBUSY` for a reference that exists now,
and the handler's busy answer has already put the clone back at its slot under a check.

Its steps:

1.  Steps 1 to 5 as built:
    claim,
    proof,
    staging folder,
    request 1,
    refusal.
2.  The wrapper reads the path holders of its own mount namespace,
    over the account's own processes:
    a working directory or an open descriptor by the mount id the kernel records
    (the shape `process_use.rs` already walks,
    with a measured two-second ceiling over 1,000 processes and 54,500 descriptors),
    then `exe`,
    `map_files` and `root`.
3.  It weighs them against the set this command may not end:
    its own process,
    its session leader and its ancestors.
4.  With no holder in the set:
    each holder is pinned,
    asked with `SIGTERM`,
    waited for and killed with `SIGKILL`,
    and the wrapper asks request 2 under a fresh nonce.
    The receipt is verified as today,
    the plan is written with request 2's nonce,
    and the act follows.
5.  With a holder in the set,
    the wrapper forks the detached child it already has:
    the child takes the claim,
    records itself,
    ends the holder,
    asks request 2,
    verifies,
    proves the registration,
    writes the plan,
    and makes the rest of the removal,
    and the parent exits.
6.  With no holder found after an `EBUSY`,
    the wrapper refuses `holder-unseen` naming the step and errno,
    and never retries blind,
    which is the design's own rule for an `EBUSY` after an empty search.
7.  With any other failed step,
    the wrapper refuses as it does today.

The one change to a built word sits in the first step:
the receipt's `cancelled` cannot say that the clone came back to its slot,
so the receipt gains a cause word (`reattached-busy`) or the wrapper reads
`cancelled` together with `bind-gone` or `bind-present` and the reattached mount's identity.
Either is a small change to the receipt's grammar and to its parser.

Where it can die,
and what stands:

- Between the refusal and the read:
  the clone is at its slot,
  the bind is unbound when it was empty,
  no plan stands,
  the staging folder stands,
  the intent stands.
  A second run is the same removal again,
  which is the state today's `EBUSY` already leaves.
- Between the first ending and request 2:
  the ended jobs are gone,
  the clone is at its slot,
  no plan stands.
- During request 2:
  the handler's own states,
  which are today's.
- After request 2's unmount and before the plan:
  today's window,
  of the same length as today's,
  because the endings happened before the request and not between them.
- In the detached child:
  the child holds the claim and the parent is gone,
  so the state is the build's own detached state,
  and the next command reads the claim sentence or the receipt's line.

What the person sees:

- A shell of another terminal,
  or a job that changed into the clone:
  it is ended and the removal finishes in the same command,
  with its output and its exit status kept,
  and the receipt and the report name what was ended.
- The removal's own shell:
  the wrapper forks,
  the parent prints the act's line about a child of its own session and exits,
  the child ends the shell,
  and the terminal goes.
  The clone leaves its slot and the plan is written by the child;
  the next command that reads the slot prints the receipt's line
  (`the_failed_acts_receipt_line.rs`,
  which the cancel command already reaches).
- An ancestor:
  the same,
  through the child.
- A holder the read cannot see:
  the removal refuses and names the step and the errno,
  with the clone at its slot and nothing ended.

What cannot be undone:
the ended jobs,
and the exit status and terminal output of the command when the fork happened.
What it costs:
the account's read,
which is smaller than the handler's (no other account's processes,
no other namespaces),
and a second unmount request,
which the handler must accept after a refused turn (assumed,
not measured:
each request is a fresh turn under a fresh nonce,
and no arm here asked twice).
What it gives up:
nothing the removal would otherwise do,
because the first attempt is the same one it makes today,
and a removal with no path holder never reaches the second.

### Shape 3: fork before the unmount

This is the answer's own shape with the plan and the fork swapped,
and it is the one the gate read named.

Its steps:

1.  Claim and proof.
2.  The account's read of step 2 of shape 2,
    made only to decide whether a fork is needed.
3.  The staging folder.
4.  With no path holder:
    the built order,
    inline.
    With a path holder:
    the fork.
    The child starts its own session,
    changes to `/`,
    ignores `SIGHUP`,
    takes the claim,
    records itself,
    ends the holders it weighed,
    asks the unmount,
    verifies,
    proves the registration,
    writes the plan,
    asks the act for the other namespaces,
    makes the destroys,
    and files its receipt.
    The parent exits.

Where it can die,
and what stands:

- Before the fork:
  as today.
- Between the fork and the first signal:
  the child holds the claim and the parent is gone;
  the clone is at its slot,
  no plan stands.
  A second run reads the claim sentence.
- Between the first ending and the unmount:
  the ended jobs are gone,
  the clone at its slot,
  no plan.
- Between the unmount and the plan:
  the clone is unmounted at the staging point and no plan stands,
  and this window now contains the endings as well,
  so a kill in it is far more likely than today's few milliseconds.
  This is the shape's worst state,
  and it is the state no reader recovers from.

What the person sees:
as shape 2's fork case,
for every holder and not only the command's session leader and its ancestors.
What cannot be undone:
the ended jobs,
the terminal output and the exit status.
What it costs:
the plan is written by the child,
so the child must do what the parent would have done,
which is a large body of work after a raw `fork`;
the build's own note says a child that runs the act without an `execve` may call only
async-signal-safe functions until it does one
(`the_detached_child.rs`,
the `Gotcha` paragraph),
and the endings,
the receipt wait,
the plan's write and the destroys are not that.
A fork with `execve` would fix it,
and that is shape 4.
What it gives up:
the common case's terminal,
because without a read before the unmount it must fork every two-force removal,
and with that read it forks only where a holder stands,
which is the gate read's own caveat.

### Shape 4: the whole removal re-executes itself detached before it proves anything

Its steps:

1.  The wrapper reads the same holders as shape 3's step 2.
2.  With no path holder:
    the built order,
    inline.
    With a path holder:
    it runs its own executable again,
    with a hidden argument that says the slot,
    the two forces and the caller's recorded identity,
    in a child that starts its own session,
    changes to `/`,
    ignores `SIGHUP`,
    and is not a copy of the parent's address space.
3.  The parent prints one line saying the removal continues in a process of its own session,
    names the receipt and the plan,
    and exits 0.
4.  The child makes the whole removal:
    claim,
    proof,
    staging folder,
    the path-holder endings,
    the unmount,
    the verification,
    the plan,
    the act for the other namespaces,
    the destroys,
    the settle,
    the claim's release,
    the receipt.

Where it can die,
and what stands:

- Before the re-exec:
  nothing moved.
- In the child before the unmount:
  the clone at its slot,
  no plan,
  and the claim only if the child took it;
  the child takes the claim before its proof,
  so the earliest death leaves nothing but a stale claim.
  A second run takes the claim over and starts again,
  which is the cleanest early death state of any shape here.
- Between the endings and the unmount,
  and between the unmount and the plan:
  as shape 3's,
  and the same warning applies.

What the person sees:
the same as shape 3's fork case,
for the whole removal rather than its last steps,
including the common case when the read is not made.
What cannot be undone:
the ended jobs,
the terminal output and the exit status.
What it costs:
a self-invocation the wrapper must recognise and not repeat (a recursion guard),
and a proof made in the child rather than the parent,
which costs the parent's early refusals:
a run whose proof would refuse prints nothing.
What it gives up:
the terminal for every removal it serves,
and the exit status,
both of which the 2026-11-28 answer gave up for this holder alone.

### Shape 5: write the plan before the unmount, and let the child end the holder

Its steps:

1.  Claim,
    proof,
    staging folder.
2.  The plan's first write,
    with `unmountNonce` naming the request about to be made and a new state word saying the unmount is
    asked and not yet proved.
3.  The fork of shape 3 or the re-exec of shape 4.
4.  The child ends the holders,
    asks the unmount,
    verifies,
    and rewrites the plan with the mount's identity.
5.  The act,
    the destroys and the settle follow.

Where it can die,
and what stands:

- Between the plan's write and the unmount:
  a plan stands with the clone still at its slot,
  and this is the one shape whose early death state a reader could accept,
  because the plan's presence is what makes the next run resume rather than start.
  It needs a reader that accepts a plan whose unmount is asked and unproved,
  which today's `NoLiveIntent` check and the one-absence check do not:
  a plan is adopted only against a live intent,
  so the state needs both a live intent and a state word.
- After the unmount and before the rewrite:
  a plan stands and the clone is unmounted,
  which the next run reads with the intent and resumes.

What the person sees:
as shape 3 or 4,
with one more line in the plan a person may read.
What cannot be undone:
the same,
and the plan's own claim becomes a promise rather than a record,
which is what the plan design's own words refuse:
"a plan written earlier would name an unmount that never happened"
(`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:1365`).
What it costs:
an amendment of that design,
a new plan state that every reader must accept
(the resume,
the cancel,
the settle,
`doctor`),
and the plan's nonce no longer naming a verified receipt at its first write.
What it gives up:
the property that a written plan never names an unmount that did not happen,
unless the state word turns the plan's unmount line into "asked".

### Shape 6: the unmount detaches the copy and ends nothing

This is the shape the project passed over on 2026-11-28,
where the option under the owners' eyes was described as the copy taken out of the caller's own
namespace without ending what holds it,
and it is kept here because it is the only shape that needs no authority to signal anything.

Its steps:
the unmount call becomes `umount2(..., MNT_DETACH)`;
the handler's own transition check answers `Retained`,
so the wrapper stops where it stops today unless the check is taught the detached state too;
and a build that taught it would write the plan over a clone that is still held,
then meet the pool's refusal at the head destroy.

What it meets,
and why it is disqualified:

- The handler cannot even answer `done`.
  `unmount_the_pair` reads the topmost mount after the clone's call and expects the bind
  (`unmount_pair.rs`,
  the `post-unmount` check),
  so a clone whose mount was detached under it leaves the bind on top and the answer is `Retained`.
- Nothing is ended,
  so nothing is freed:
  measured,
  the dataset's copy stays held by the holder,
  `zfs destroy` refuses `dataset is busy`,
  and the removal's own head destroy would meet the same refusal
  (the design's `F22` says it in advance:
  a lazy detach "does not release the dataset").
- The clone's path stops naming the clone while the clone still exists,
  so every later step's reads,
  and the person's own look at the slot,
  see an empty folder over a dataset that is still held.
- The accepted design forbids it outright:
  the step list unmounts "without force and without lazy detach"
  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1728`),
  and the design's list of what it does not cover names "any force or lazy unmount of a staged mount" (`:4740`).

What the person sees:
the removal reports the unmount,
the plan is written,
and the head destroy then refuses with `dataset is busy`;
the shell that held the clone survives,
the slot's path names an empty folder,
and no line says that a detached copy still holds the dataset.
What a second run finds:
a plan standing,
the slot empty,
and the clone neither mounted nor destroyed,
which is the state the destroy refusal already names and no reader settles.

So its death state is the state every removal would end in:
a plan standing,
a clone invisible at its path and undestroyed,
and a pool that refuses every destroy until the holder goes,
with no read in the route that names the holder.
It ends nothing and it finishes nothing,
which is why the two-forces design ranked its option D below the one that ends what holds the clone
(`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2075-2076`).

### Shape 7: end the path holders in place and refuse the holder of the removal's own session

This is the smallest shape that makes today's false sentence true,
and the one a build could finish first.

Its steps:

1.  Claim,
    proof,
    staging folder.
2.  The account's read of shape 2's step 2 over the command's own namespace.
3.  Each holder outside that set is pinned,
    asked,
    waited for and killed,
    in place.
4.  A holder inside the set refuses here,
    with the clone at its slot and no plan.
5.  The unmount runs as built,
    then the plan,
    the act and the destroys.

Where it can die,
and what stands:
before the unmount,
the states are the build's own and the clone is at its slot;
the endings are the only thing that cannot be undone.
After the unmount,
the window is today's.

What the person sees:

- A shell of another terminal:
  ended,
  and the removal finishes with its output and exit status.
- The removal's own shell:
  refused,
  with a sentence that names the process and gives the two ways out:

  ```text
  two forces were given, and the only thing that holds the clone of `<slot>` is the session leader of this command's own session, or one of its ancestors (`<the shell's line>`), so this command may not end it: the shell that started this removal stands in the clone. Nothing was unmounted, nothing was destroyed and no destruction plan was written. Ways forward: leave that folder, or run the removal from a terminal that does not stand in the clone, and run it again.
  ```

- An ancestor:
  the same sentence with that row.
- A holder the read cannot see:
  the unmount refuses and the removal stops with today's sentence,
  which by then is true of this shape's own read only if the shape says which reads it made.

What cannot be undone:
the ended jobs.
What it costs:
the account's read and nothing else.
What it gives up:
the answered case,
which is the removal run from the shell that stands in the clone,
and it leaves the person a second command to run,
which is the state the 2026-11-30 answer was given to end.

### The shapes side by side, in one sentence each

- Shape 1 puts the endings in root and refuses the removal's own unit.
- Shape 2 ends only what the kernel's refusal proved holds the clone,
  and asks again.
- Shape 3 forks before the unmount and lets the child end,
  unmount and write.
- Shape 4 re-executes the whole removal detached,
  before it proves anything.
- Shape 5 moves the plan before the unmount,
  so the plan is the way back from every death.
- Shape 6 detaches the copy,
  ends nothing,
  and is disqualified by the pool.
- Shape 7 ends the other terminals' holders in place and refuses the removal's own session leader and ancestors.

## The refusals the design still makes

The recommended combination is shape 2,
whose fork is the detached child the build already has,
with shape 1 as the later stage that rides on the refuse-first build.
What it still refuses,
where,
and what each sentence would read.

**A holder the preflight proves and no count may end**,
refused before the bind by shape 1's read once it exists,
and refused by no read until then:

```text
two forces were given, and the holder at <the holder's line> is the manager, the first process, or a task above this command's own unit, which no count of this removal ends: the clone stands at its slot again and nothing was destroyed. Ways forward: release what holds the clone, and run the removal again.
```

**An `EBUSY` with no holder the read found**,
refused after the refused unmount,
with the clone back at its slot:

```text
the unmount of `<slot>` was refused with `EBUSY` again, and the reads this removal made over the working directories, open files, running executables, mapped files and roots of this account's own processes in this mount namespace named no holder. Nothing was ended and nothing was destroyed: the clone stands at its slot. Ways forward: read `<the receipt's path>` for the step and errno the handler answered, and run the removal again once what holds the clone is released; this removal does not retry blind.
```

**A read of the holder's own records the account may not make**,
refused before any signal:

```text
the process records of `<the read's subject>` could not be read (`<the errno's own words>`), so what holds the clone could not be proved and nothing was ended. The clone stands at its slot. Ways forward: run this removal as the account that owns the process, or release what holds the clone, and run it again.
```

**A second unmount refused after the endings**,
refused with the clone back at its slot:

```text
the holders this removal ended are gone, and the unmount of `<slot>` was refused again (`<the step and errno>`), so the clone stands at its slot again and nothing was destroyed. Ways forward: read `<the receipt's path>` for what the handler's turn answered, then run the removal again.
```

**The detach's own refusals**,
unchanged from the act today:
a claim the child could not take,
a child that could not record itself as the requester,
and a manager's child whose control-group line names no unit.
Their sentences are the act's own
(`the_refusal_sentences.rs`,
`the_units_a_two_force_removal_keeps`),
and this design does not change them.

**The plan's write refused after the unmount**,
unchanged:
the clone is unmounted,
no plan stands,
and the sentence names the plan's file and says the clone stands where the step left it
(`RemovalStop::PlanUnreadable`).
No reader recovers from that state,
and it is the one state every shape that ends before the plan shares with today's build.

## The question for the project

### The context a person needs

`git worktree remove --force --force <slot>` takes a worktree whose files live on their own ZFS clone.
Something can still hold that clone:
a shell of yours standing in it,
a build job that changed into it,
or a service or sandbox with its own mounted copy.
A process whose working directory or open file is inside the clone makes the clone's own unmount refuse,
and today the removal stops there with the sentence quoted at the top of this page,
which says that no read of this release names such a process and no force count ends one.

You answered on 2026-11-30 that two forces end it,
before the destruction plan is written,
so that the unmount can succeed.
Three things follow from your answer and from the records:
the plan cannot be written until the clone has left its slot,
a process that ends the shell it was started from dies with that shell unless it has left the shell's session,
and every later step reads a plan that has to exist.
So the way there is a choice,
and what each choice costs is where the ending's steps sit and what stands if the removal dies beside them.

Every option below keeps the steps a removal takes today and moves one thing among them.
No option ends a job that the reads found and no count may end;
those stay refusals,
listed above.

### Question 1. How does a two-force removal end the process that stops the clone's own unmount?

**Option A (Recommended):
end what the refused unmount proved holds it,
and ask again.**

- How it works:
  the removal asks the unmount as it does today.
  When the handler answers `EBUSY` and puts the clone back at its slot,
  the removal reads the working directories,
  open files,
  running executables,
  mapped files and roots of this account's own processes in its own mount namespace,
  ends those no count spares,
  and asks the unmount a second time.
  A holder that is the command's own session leader or one of its ancestors,
  such as the shell the removal was started from in a terminal,
  is ended by the child the removal already detaches;
  the parent exits and the child asks the second unmount and writes the plan.
- What it changes for good:
  the receipt gains a word for the busy roll-back,
  because its `cancelled` today cannot say that the clone came back to its slot;
  a removal may ask the handler's unmount twice;
  and a job the kernel proved holds the clone is ended.
- What it gives up:
  nothing for a removal that no path holder holds,
  which never reaches the second request;
  the terminal output and the exit status where the holder is the removal's own shell,
  which your 2026-11-28 answer already gave up;
  and the ended jobs' unsaved work,
  which no cancellation restores.
- Example:
  in one terminal,
  `cd .claude/worktrees/one/target`.
  In another,
  `git worktree remove --force --force .claude/worktrees/one`.
  The removal asks the unmount,
  reads the refusal,
  finds the first terminal's shell,
  ends it,
  asks again,
  writes the plan and destroys the clone.
  The second terminal prints the ordinary removal report plus the line naming the shell it ended,
  and keeps its exit status;
  the first terminal's shell is gone.

**Option B:
re-execute the whole removal in a session of its own before it proves anything.**

- How it works:
  with two forces,
  the removal reads the same holders,
  and where one stands it runs itself again in a child of its own session that changes to `/` and ignores `SIGHUP`;
  the child makes the whole removal,
  from the proof to the settle,
  and the parent prints one line naming the receipt and the plan and exits.
- What it changes for good:
  every removal it serves continues in a process the terminal cannot take with it,
  and the wrapper gains a hidden way of being started that it must refuse to repeat.
- What it gives up:
  the terminal output and the exit status for every removal it serves,
  and the parent's early refusals,
  because a removal whose proof would refuse now prints one line and says nothing about why.
- Example:
  `cd .claude/worktrees/one/target && git worktree remove --force --force .claude/worktrees/one` in one terminal.
  The command prints one line saying the removal continues in a process of its own session and names
  the receipt and the plan,
  and returns status 0;
  the terminal then closes with the shell;
  the removal finishes in the child,
  and the next command that reads the slot prints the receipt's line.

**Option C:
the root handler ends the holder inside its own unmount turn.**

- How it works:
  the unmount request already carries the force word and the caller word,
  and the handler already proves the caller and walks its chain.
  Before the bind,
  it reads the path holders of the caller's namespace and ends the ones no count spares;
  a holder of the caller's own unit,
  and the manager,
  the first process and anything above that unit,
  refuse before the bind with nothing moved.
- What it changes for good:
  a read inside root,
  which the design's matcher already describes,
  and endings made by the account with the widest authority on the machine.
- What it gives up:
  the removal's own shell,
  which stays refused;
  and it is the largest piece of work of the four,
  because the read is the design's own and no release code makes it today.
- Example:
  a root job of yours holds the clone,
  for instance a `sudo -u other` shell left standing in it.
  `git worktree remove --force --force .claude/worktrees/one` ends it inside the handler's turn and finishes;
  the report names the holder by namespace and task.
  The same command run from a terminal standing in the clone refuses,
  and the person reads the refusal naming that shell.

**Option D:
end the other terminals' holders in place and refuse the removal's own.**

- How it works:
  before asking the unmount,
  the removal reads the same holders as Option A and ends the ones outside its own session and ancestry,
  in place,
  with no fork and no second request;
  a holder that is its session leader or an ancestor refuses before the unmount.
- What it changes for good:
  nothing;
  the read and the endings are the only change,
  and the sentence above becomes true.
- What it gives up:
  your 2026-11-30 answer for the case it was written about,
  because the removal run from the shell that stands in the clone still stops,
  with a refusal that names the shell and gives the two ways out.
- Example:
  the same two terminals as Option A.
  The first terminal's shell is ended and the removal finishes in the second,
  with its output and exit status.
  Run from the first terminal instead
  (`cd .claude/worktrees/one && git worktree remove --force --force .claude/worktrees/one`),
  the removal refuses and prints the sentence naming that shell;
  the worktree is still at its slot and nothing was destroyed.

### Question 2. Does the handler end the holders only it can read?

This is separable from Question 1,
because it changes who ends a holder and not where the ending sits:
a build of Question 1's answer works without it,
and the handler's read is the same read the refuse-first build owes.

**Option A:
yes,
as a later stage.**
The handler ends the path holders of the caller's namespace,
including other accounts' processes,
once its read exists.
What it gives up:
a second place where endings happen,
and the larger authority that comes with root.
**Option B:
no,
the account's read only.**
The handler keeps making refusals and never a signal.
What it gives up:
a holder of another account,
which stays a refusal and leaves the person a hand to free it,
until the handler's read is built for the refusals of the refuse-first round.

### Question 3. May the plan's first write move before the verified unmount?

This is separable too,
because it changes the record and not the endings,
and it would let your 2026-11-28 words hold exactly as written:
plan,
then fork,
then the ending,
then the unmount.

**Option A:
no,
the plan stays after the verified unmount (Recommended).**
The plan keeps saying what happened and never what was asked.
What it gives up:
the one shape whose death states are all recoverable (shape 5).

**Option B:
yes,
with a state word.**
The plan's first write records the unmount as asked,
and the child rewrites it with the mount's identity once the unmount is proved.
What it stores for good:
a plan state every reader must accept,
and an `unmountNonce` that names a receipt not yet filed.
What it gives up:
the rule that a written plan never names an unmount that did not happen.

### Ranking

**Question 1:
A,
then B,
then C,
then D.**

A over B because A ends a job only when the kernel's own refusal has proved it holds the clone,
and it keeps the terminal and the exit status for every removal that does not need to end the removal's own shell,
while B gives both up for every removal it serves and ends holders on a read that can miss one;
both end the removal's own shell in a child,
so B's extra detachment buys nothing A does not have.
B over C because B finishes for the holder that matters here,
the shell in the clone,
in one command,
where C refuses exactly that holder and leaves the removal run from the clone still stopped.
C over D because C ends other accounts' holders as well as the account's own,
which D leaves to the person;
both refuse the removal's own shell,
so on that case they deliver the same nothing,
and C's extra is the holders the account cannot see.
The ranking is not by effort:
C is the largest piece of work and the smallest deliverable for this holder.

**Question 2:
A,
then B.**
A ends the holders the account cannot see,
which is the whole reason a root channel exists,
and B leaves them to the person;
A is only available once the handler's read is built,
so it is a later stage either way.

**Question 3:
A,
then B.**
A keeps the plan a record of what happened,
and every reader of the plan today assumes it;
B buys recoverable death states at the cost of a state every reader must learn and a plan that can be
wrong about the unmount it names.
B becomes the better answer only if the project wants the 2026-11-28 words kept exactly,
and then it pairs with Question 1's B or C shape rather than with A.

### What an answer unlocks

- Question 1,
  A:
  the receipt's busy cause,
  the account's holder read,
  the endings,
  the second request,
  and the fork for a holder that is the command's session leader or an ancestor.
  One build round,
  and the sentence at `removal_stop_sentences.rs:305` is replaced by the report's own lines.
- Question 1,
  B:
  the self-invocation,
  the same read,
  and the same endings.
- Question 1,
  C:
  the handler's read,
  the endings inside the turn,
  and the receipt's words for what was ended.
  It waits on the read the refuse-first round builds.
- Question 1,
  D:
  the account's read and the endings,
  and the sentence for the refused shell.
- Question 2,
  A:
  the endings move into the handler's read when it exists.
- Question 3,
  B:
  the plan's order and every reader of the plan.

## What this page did not verify

- **No shape was built or run.**
  Every step order and death state is read from the source at the commit above,
  and no wrapper,
  handler or clone was exercised.
  What was measured is the kernel's and the pool's answers,
  in the guest.
- **The second unmount request after a refused one is assumed to work.**
  Each request is a fresh turn under a fresh nonce and a receipt per dataset GUID,
  and no arm asked the handler twice;
  a build must show it,
  and a refusal there would leave shape 2 with a single attempt.
- **The account's holder read was not written.**
  `process_use.rs` walks working directories and open descriptors with a measured ceiling,
  and the reads for `exe`,
  `map_files` and `root` are the design's own and unbuilt.
  How often those reads meet a blind spot on a real account is not measured here;
  the build's own bound says a machine refuses more refused thread links than it lists,
  and `clone_holder_scan/holder_scan.rs:107-115` records 1,182 at rest on 2026-11-30's account.
- **The handler's turn was not read whole.**
  What it does before the bind,
  and whether it accepts a second turn for one dataset,
  were read at its documentation and its first calls,
  not at every function it reaches.
- **The plan's resume path was read at its decisions and not run.**
  That a standing plan is adopted only against a live intent,
  and that a plan whose head stands with no live intent is refused,
  are read from `removal_resume.rs` and the sentence at `removal_stop_sentences.rs:262`.
- **No timing is claimed.**
  The wait between `SIGTERM` and `SIGKILL` is a constant the design leaves unvalued,
  and nothing here sizes it.
- **No other account,
  system unit,
  user namespace or locked copy was measured.**
  The guest had one account and no sandbox,
  so shape 1's and shape 2's behaviour for those holders is read from the design and not measured.
- **The repository's linter was run on this page and its evidence folder**,
  and the page was rendered with `pandoc` and read;
  neither proves any claim in it.

## What this page chose that the brief did not decide

- **The page's home and name**,
  per rule `DPL` and `DL1`.
  Way not taken:
  a record under `doc/troubleshooting/`,
  which is where the order's diagnosis lives.
  Cost of what was taken:
  the diagnosis and the design are two records,
  and the design cites the diagnosis for the order.
- **The guest's size and image**:
  the size the brief named,
  and the image the backend offered
  (Ubuntu 26.04),
  which brought kernel `7.0.0-28-generic` and OpenZFS `2.4.1`.
  Way not taken:
  a guest matching the design's own `7.0.0-28` measurement guest exactly.
  Cost:
  the pool's version differs from the host's `2.4.4`,
  and the arms say which guest they ran on.
- **The pool is a file inside the guest and not an encrypted one**:
  the arms ask what a mount and a destroy do,
  not what an encryption root does,
  and a file-backed pool is what the design's own Tier 1 uses.
- **`script` for the session-leader arm**:
  it gives a command a controlling terminal and the session leadership in one call.
  Way not taken:
  a hand-built `setsid` plus a pseudo-terminal pair.
  Cost:
  the arm's result is stated in `script`'s terms.
- **The bind mount as the stand-in for the clone's staging point**,
  with the clone's own dataset measured beside it for the two arms that need the pool.
  Way not taken:
  a real clone with a snapshot lineage.
  Cost:
  no arm exercises the clone's lineage or the handler's bind.

## What this page did not run, and that nothing of it is left

`mise run`,
`cargo`,
`cargo nextest`,
`pnpm`,
and every container were not run:
the round compiled nothing and changed no source.
What ran was `git`,
`rg`,
`sed`,
`grep`,
`nl`,
`wc`,
`date`,
`mkdir`,
`cp`,
`rm`,
`systemd-run --user` for every command that was not a read,
`mise exec -- mvm` for the machine,
its one push and the calls made in it,
`python3` in the guest and on this workstation for the quotation checker,
the repository's linter,
and `pandoc`.

Every command that was not a read ran in a transient
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set,
and `--expand-environment=no`,
so each ended with its command and left no unit behind.

The machine was destroyed by this round,
and the listing for this round's prefix read `no VM begins this round's prefix`
at 2026-11-30T18:05:34-05:00 (`date --iso-8601=seconds`).
No machine stood when the round began either.

## Revisions

- First revision,
  read from commit `91382461be` with the guest's arms:
  unapproved and non-final.
- Second revision,
  after the merge of `origin/main` at `16d3943026`,
  moved two citation ranges in the 2026-11-29 answers record,
  and corrected what the page says about the receipt's missing cause word
  and the plan's first write under the detach shape.
- Third revision,
  after the first commit and before the round ended:
  the page named the act's spared set as the requester's own unit's tasks,
  and the act spares the command itself,
  its session leader and its ancestors
  (`the_acts_shapes_and_endings.rs:403-417`);
  the unit's set is the design's preflight's,
  which shape 1 uses.
  Every shape's weighing,
  every refusal's subject and the options' words were corrected to the two sets,
  and the gate read's finding about the set was restored as one that held.
