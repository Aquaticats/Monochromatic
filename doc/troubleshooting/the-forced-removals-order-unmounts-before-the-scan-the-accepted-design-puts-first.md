# The forced removal unmounts the clone before the read its accepted design puts first

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/worktree_clone_mount_handler/sweep_unmount_answers.rs` is now `package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_unmount_answers.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `79d34c87b5`.
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs` is now `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_command_path.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `30fd037bb5`.
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs` is now `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_completion.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `30fd037bb5`.
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs` is now `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_self_cancelling_step.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `30fd037bb5`.
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_self_cancelling_seam.rs` is now `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_self_cancelling_seam.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `30fd037bb5`.

## Status

Unapproved and non-final:
the owner declares completion.
Written 2026-11-30T15:48:59-05:00 (`date --iso-8601=seconds`),
read from commit `b2a3330e14f9a3077b826daa5dbaf379d2ec6341` (`git rev-parse HEAD`),
and revised at 2026-11-30T15:55:50-05:00,
when it was reflowed to the linter's semantic line breaks and its quotations were moved into fenced blocks,
and again after the merge of `origin/main` moved two cited passages,
whose line ranges were then re-read and are the merged tree's,
and again at 2026-11-30T18:11:39-05:00 (`date --iso-8601=seconds`),
from commit `252ca004e9f295399c19bcd43d11ebbaca80223a` (`git rev-parse HEAD`),
by the round that built the refusals this record asked for,
whose corrections and whose reading of a second pass's findings are the two sections "What this record got wrong,
and the source of each correction" and "What the second pass found,
and which of it holds".
Read by a Pi run on a second-vendor model,
not by the project.

What it establishes:
the ZFS forced removal's order in the design the project accepted on 2026-11-23;
the order the built wrapper runs;
the commits that rewrote a record's statement of that order;
and that the build departs from the accepted design,
with no decision of the project standing behind the departure (issue 6793).
It answers a question,
and the round that followed it built one half of the answer:
the owner chose "Refuse first (Recommended)" on 2026-11-30
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The order of a two-force removal (issue 6793)"),
and a two-force removal now makes the refusals its own reads can make before it asks for the unmount,
with the endings still after the plan
("The order as it is built now").
The root handler's read landed in `7cfb215ea7`.
The [guest run at 2026-12-12T14:24:42+00:00](git-zfs-removal-reports-snapshot-loss-before-any-delete.md)
confirmed the read on ordinary removal and one force.
The task that holds a file open in the command's own mount namespace is a separate case.
The mending options at "The two ways to mend it,
ranked" are the proposal the owner answered,
and the section stays as it was written.

Everything about behaviour in section `Status` is read from source at the commit above,
which the brief for this round required and which no build of the wrapper crate was made for.
Nothing here was run against a pool:
this host's pool is not a run's to change,
and the built order stands or falls on the calls the source makes.

The evidence beside this record is
`the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/`:
`where-the-build-reads-holds-unmounts-and-writes-the-plan.txt`,
`commits-that-touched-the-order-sentence.txt`,
`the-commits-that-wrote-and-rewrote-the-order.txt`,
`the-order-sentence-before-and-after.txt`,
`the-sentences-a-person-reads.txt` with the script that writes it
(`write-the-sentences-a-person-reads.py`),
and `check-the-quotations.py`,
which every quoted passage in section `Status` was checked against.

## What this record got wrong, and the source of each correction

A second pass over this record,
by a reader of this project on 2026-11-30T16:46:48-05:00
(`gate-read-of-the-forced-removals-order-record-2026-11-30`,
a scratch folder under `~/temp/agent` that has since expired),
reported four findings of the first rank,
six to mend before the record is cited,
and five minor ones.
Each was read against the source before the round that wrote this section used it.
The ones that held are below,
with the source that decides each,
and the sentence each corrects in the body above.

- **The headline claimed more than the sources give.**
  The Status said "no decision of the project standing behind the departure",
  and the record's own section "The reading that a decision amended it" says one decision bears on the order.
  The owner's answer of 2026-11-28,
  "after writing the destruction plan the wrapper forks;
  the child ... makes the act"
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1054-1075`),
  was written from a design whose own text defines that act as   "the preflight,
  the structural stage,
  the signal stage,
  the unmount and the destroy"
  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:793-797`).
  What the sources give is narrower than the Status and stronger than "an amendment":
  the act's position after the plan was answered,
  the preflight's place was not,
  and three sets of records disagree while none says which governs.
  The Status now says that,
  and the owner has since answered the question itself
  ("The order as it is built now").
- **The pre-move scan is a veto-open default of the accepted design,
  and this record never named it.**
  The design adopts "at every scan under the force word,
  beginning with the pre-move scan and its preflight",
  with the alternatives step 16's scans only,
  or a single scan
  (its V4,
  `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:3069-3076`).
  Its "Where the records differ" names that scan as what this design adds to an order whose
  removal-ready scan "comes after the move and the unmount" (the same file,
  `:2989-2994`),
  and the acceptance says the design's veto-open defaults "ride along with it"
  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:46-47`).
  So the departure is narrower than "the design's order was not built":
  the build runs the earlier order with this design's addition missing,
  which is V4's named alternative that the owner did not take.
  Nothing in the body above is withdrawn by this;
  what it adds is whose choice the departure is.
- **The first-ranked way contradicts the text of an answered question,
  and the record did not say so.**
  Way one,
  which the ranking in section `What this record got wrong, and the source of each correction` puts first,
  needs "the act ... to run before the plan exists",
  and the answer of 2026-11-28 puts the fork and the act the child makes after the plan.
  The record's own section says the answer "places the act after the unmount,
  which is the side of the order the build is on",
  and then ranked way one first.
  A reader could take that ranking as the answer's own,
  which it is not.
- **The commonest holder is understated,
  and it is the answer's own case.**
  The record said the design "would have named the holder before the unmount was tried".
  The design ends it:
  its signal stage comes before its unmount stage,
  and its kinds include "a leftover agent shell or a build job that `cd`'d into the clone or mounted it"
  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1628`),
  while the acceptance's own question described the removal as one that "stops the jobs that hold the clone"
  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:31`).
  The build cannot reach it:
  the plan the answer's fork follows cannot be written until the unmount succeeds,
  so a process that holds the clone through its working directory stops the removal
  before any fork (`src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs`,
  its own doc says so).
  The record's sentence about what the design "would have" done is corrected there.
- **Way one's example was stale for two forces.**
  It refused a rootless container's locked copy with `holder-locked`.
  Under two forces a locked holder is no refusal at all:
  `src/native/worktree_clone_forced_removal/holder_endings.rs` gives that kind   `end-blockers-then-unmount`,
  and the specification says "A locked namespace is met by no refusal either".
  A refusal that survives two forces is what an example owes:
  a mount under the copy,
  a parent mount that is not the checkout's,
  a blind read,
  or a holder proved unendable.
  The example in the body is replaced by one of those.
- **"Would refuse every removal" was wrong,
  and the harder obstacle was missing.**
  `HolderScan` keeps `own_mounts`,
  the mounts in the reader's own namespace,
  apart from `holders`,
  the namespaces other than the reader's own
  (`src/native/clone_holder_scan/holder_scan.rs`),
  so a read made before the unmount does not name the clone's own attach in `holders` at all.
  It is `the_holder_lines`
  (`src/native/worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs`),
  which merges the two fields,
  that would have refused every removal.
  What does stand in the way is that the account's read has blind spots on every real machine:
  this account was refused 1,182 thread links at rest on 2026-11-30
  (`src/native/clone_holder_scan/holder_scan.rs`,
  the constant that bounds the listed ones),
  the holder-scan decision makes an incomplete read report rather than refuse
  (`fresh_holder_scan.rs`:
  "An incomplete read is reported and does not refuse by itself"),
  and the design makes a blind read refuse at the preflight (its `:1493-1499`).
  So a read made by the account cannot be the design's preflight,
  and the record never said who reads.
  It says so now.
- **"Either finishes or changes nothing" overstates the design.**
  The design has a third refusal state,
  where a kernel refusal in the middle of the structural stage leaves the namespaces before it changed
  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2262-2267`),
  and a holder that outlasts `SIGKILL` stops any order partway.
  What the read prevents is narrower and still worth building:
  a worktree out of use,
  a plan standing,
  and a sentence that says nothing changed,
  for a removal that then refuses.
- **Two accepted records that speak to the order were not cited.**
  The destruction-plan design puts the forced removal's request inside the verified unmount,
  "A forced removal also writes its request to the root handler here"
  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:1272`),
  and gives a forced receipt that "covers several mount namespaces" no single mount to identify
  (the same file,
  `:1288`),
  with "The first write sits at step 4,
  after the unmount and the proof" (`:1361`).
  The acceptance record also carries the owner's answer of 2026-11-26,
  which kept two refusals,
  `holder-locked` and `holder-unendable`,
  both of them preflight refusals
  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:135-160`).
- **The order and the unbuilt read are two defects,
  and the record called them one.**
  The design's pre-move read belongs to the root handler's unmount turn,
  and that turn makes no scan:
  `src/native/worktree_clone_unmount/unmount_turn.rs` lists its checks,
  the staging folder,
  the bind,
  the move and the placement proof,
  and no scan,
  and the handler's scan mode is reached only by its `holder-scan` word
  (`src/native/worktree_clone_mount_handler/holder_mode_dispatch.rs`).
  Ordering what is built is therefore not the whole repair,
  and the round that wrote this section built only the ordering.
- **A built sentence was false under the built order.**
  The act's unit guard refused with   "Nothing was changed and nothing was ended:
  the clone,
  its snapshots and the Git registration are as they were"
  after the entry had unmounted the clone and published the plan
  (`src/native/worktree_clone_forced_removal/the_refusal_sentences.rs`,
  `the_refusal_text`).
  That sentence now says which of the two states the removal is in,
  and the controls name its two clauses
  (`the_refusal_sentences_tests.rs`,
  `the_unit_a_two_force_removal_reads_tests.rs`).
- **Three smaller slips.**
  The specification's clause "before the first holder scan or destroy" was its line 7118,
  not the 7113 this record's last section gave,
  and the round that wrote this section removed that clause with the sentence it belonged to.
  `src/native/worktree_clone_forced_removal/the_copy_taken_out_of_a_namespace.rs`
  re-exports `make_the_way_ready` and `take_the_copy_out` for a test build
  and calls neither,
  so the record's "called only from" was wrong in letter and right in conclusion.
  And the call of `complete_the_bound_clones_removal` this record placed at
  `removal_command_path.rs`'s line 159 is `worktree_removal_of_a_bound_clone.rs`'s;
  that line is the definition.

What the second pass reported and this reading rejected is in section `What the second pass found, and which of it holds`.

## What the second pass found, and which of it holds

The second pass answered four questions,
and this section says which of its findings the round that wrote this record used,
which it rejected,
and why.

Used as it stands:

- **The order of the two calls,
  and the two sides' first mount change before the first holder read**,
  including the root handler's own unmount turn making no scan.
  Both are re-read here at `252ca004e9`.
- **The finding that the act's unit guard printed a sentence that was false after the plan.**
  That is the last finding above,
  and a control now holds each of the sentence's two states.
- **The count of three sets of records that disagree**,
  which is the Status's own wording now.
- **The split as a third way**,
  which the owner then chose:
  refuse before the unmount,
  end after the plan.
  The second pass called it way 3 and ranked it first;
  this record's own two ways did not contain it.
- **The root handler's own pre-move read as the later stage of the same answer.**
  It is what the owner's answer leaves unbuilt,
  and what the issue still owes.

Rejected,
with the reading that rejects it:

- **That the second pass's reading of the record's conclusion changes what is put to the owner.**
  It was put,
  and the owner answered on 2026-11-30,
  so the question this section would have re-opened is closed.
  What stays open is the half the answer did not cover:
  the handler's read,
  and the clone a process of the command's own namespace stops.
- **Its reading of what the design's `holder-locked` refusal still does.**
  The second pass asked for a surviving refusal to replace the stale example,
  and named "a holder it proves cannot be ended" among them;
  the table gives both kinds this build weighs an ending that ends their blockers,
  so that refusal is asked of no holder.
  The example this record now uses is a blind read,
  which the table neither ends nor excuses.
- **Its count of the specification's wrong clause as a second finding of the first rank.**
  The clause was one line,
  and the round that wrote this section removed the sentence that held it,
  so it is recorded here as a slip and closed.

Not verified by this round,
and named so a reader does not take it from here:

- that the handler could keep the design's order,
  which no round has read,
  and which the issue's second half needs;
- the question text the owner saw on 2026-11-28,
  which the coordinating session read from its own log and recorded in the decision in section `What the second pass found, and which of it holds`.

## The order as it is built now

The owner answered on 2026-11-30,
"Refuse first (Recommended)"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The order of a two-force removal (issue 6793)"):
before the removal asks for the unmount it makes the refusals it can make from reads,
and stops with the worktree still mounted at its slot,
no plan written and no process ended;
the endings stay after the plan,
in the child.
That answer is the split above,
and the round that wrote this section built it.
Paths are relative to `package/git-policy/cli`.

1. `removal_entry.rs`'s `enter_the_removal_over` takes the read-only steps
   (`prepare_the_removal_over_a_plan`),
   and then asks `refuse_the_holders_a_read_sees_before_the_unmount`
   (`the_holder_refusals_before_the_unmount.rs`)    before it calls `unmount_and_write_the_plan`.
2. That function returns at once below two forces,
   scans once through the removal's own `FreshHolderScan`,
   returns at once for a scan that named no holder,
   and asks the arm's `TheHoldersAForceEnds::before_the_clone_leaves_its_slot` with those rows
   and the reads the scan could not make.
   The arm reads the command's own unit,
   refuses a scan that fell short,
   and weighs every task of every holder namespace with `the_tasks_the_act_weighs`,
   which is the act's own read of records,
   namespaces,
   holdings and kinds without the never-end set or the requester
   (`worktree_clone_forced_removal/the_refusals_before_the_clone_leaves_its_slot.rs`,
   `worktree_clone_forced_removal/the_weighing_the_act_makes.rs`).
   It ends nothing:
   the set and the endings are the act's,
   after the plan.
3. `removal_resume.rs`'s `adopt_the_removal` makes the same call before its own unmount request,
   so a resumed plan meets the same refusals first.
4. `unmount_and_write_the_plan` then makes the staging folder,
   asks the unmount,
   verifies the answer,
   proves the registration again and publishes the plan last,
   which is the order the destruction-plan design fixes and no part of this answer moves.
5. `removal_completion.rs` asks `before_the_removal_acts` after the plan and before the first destroy,
   with the holders a second fresh scan named,
   and that call ends the ones the table ends,
   because a holder can appear between the read and the act.

A refusal at step 1 or 2 leaves the clone mounted at its slot,
the snapshots,
bookmarks and registration as they were,
and no plan on disk.
A refusal at step 5 leaves the clone unmounted with its plan standing,
and every sentence there says so and names `cancel-worktree-removal`.

## The three records that state an order

### The design the project accepted, and the order it states

`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md` is the forced removal's design.
Its rule for the read it calls the preflight:

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2132-2134 -->
```text
No forced removal may end a process or change a mount before it knows it can finish with every holder namespace it will meet.
The preflight is read-only and runs over every holder namespace before the first structural act,
the first signal and the first unmount:
```

Its one forced removal from start to end,
whose third step is the read and whose sixth step is the clone's own unmount:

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

Its fixed order over the holder namespaces,
which puts every unmount of a holder's copy after the read,
the structural stage and the signals:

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

A blind read refuses there,
before anything acts:

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1493-1499 -->
```text
A read the handler cannot make is a blind spot (a refusal with `EACCES` or `EPERM`;
a task that has gone,
`ENOENT` or `ESRCH`,
is gone,
not blind),
and at the preflight a blind spot refuses the removal before any act:
the design cannot prove the unmount will not meet a holder it could not see.
```

So the accepted design's order is:
the scan and the preflight over every holder namespace,
then the structural stage,
then the signals,
then the unmount stage over the holder namespaces,
and the clone's own staging unmount last of all,
before the destroys.
No mount is changed and no process is ended before the read.

The design does not place the destruction plan,
which is another record's:
the forced design says so at D4,
and that record is accepted.

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:4795-4797 -->
```text
  [The destruction plan record][planrecord] owns the plan's home,
  fields,
  readers and lifetime;
```

### What the acceptance record accepted

`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`
is the project's acceptance of that design,
on 2026-11-23,
and its question described the design's own rule in the owner's words:

<!-- quote-block: doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:30-38 -->
```text
The question described what a forced removal does:
it stops the jobs that hold the clone and never touches the caller's own command or session;
takes the clone out of a running service's view while the service keeps running,
in place by the marker where the marker exists and the service's mount shares with a group of its own,
and otherwise through a short-lived folder at the top of the checkout;
refuses before ending anything when it cannot enter or read a holder,
a mount sits under the copy,
or the holder's copy is locked by a user namespace of its own;
and reports every sandbox that stops receiving the service's later mounts.
```

<!-- quote-block: doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:43-44 -->
```text
The answer:
"Accept it (Recommended)"
```

The record accepted the design as its own text stood on 2026-11-23,
including the order quoted in section `What the acceptance record accepted`:
"refuses before ending anything when it cannot enter or read a holder" is the guarantee the step list keeps,
and the preflight is where it is kept.

### The two-forces design's statement, now and for four hours on 2026-11-30

`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`
states where the act is asked today:

<!-- quote-block: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:4682-4689 -->
```text
The removal's order asks it once, through
`TheHoldersAForceEnds::before_the_removal_acts`,
after the entry unmounted the clone and wrote the plan,
and before this removal's first destroy
(`src/native/worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs`).
The unmount comes first,
so a holder that refuses it stops the removal before the act is asked;
the round of 2026-11-30 that corrected the records to that order wrote these four lines.
```

Between 2026-11-30T02:22:43-05:00 (`648bfc72bf`) and 2026-11-30T06:23:09-05:00 (`3ed258550e`),
the same paragraph read:

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-order-sentence-before-and-after.txt:11-11 -->
```text
after the entry wrote the plan and before its first unmount request, holder scan or destroy
```

The two-forces design does not restate the accepted design's preflight order anywhere at the commit read;
it names the preflight as the read whose refusals a person meets,
and its own record of the round that gave the act its caller says the preflight is called by its tests alone
(`plan_the_forced_removal` is called by `holder_preflight_tests.rs` alone,
its line 4674).

## The order the build ran when this record was written

Read from `main` at the commit above,
call site by call site.
The order a two-force removal runs now is in "The order as it is built now",
which is the answer the owner chose after this record's question.
Paths are relative to `package/git-policy/cli`,
and the capture they were taken from is `where-the-build-reads-holds-unmounts-and-writes-the-plan.txt`.

1. `src/native/worktree_copying/worktree_removal_of_a_bound_clone.rs` says the removal's opening line,
   and `say_then_run_the_removal` calls `complete_the_bound_clones_removal` (`removal_command_path.rs`,
   its line 159).
2. `removal_command_path.rs:225` calls `complete_the_removal`
   (`removal_completion.rs`,
   its line 82),
   which takes the slot's claim (`removal_slot_claim::take_the_removals_claim`).
3. `removal_completion.rs:145` calls `start_the_removal_with_force`
   (`removal_resume.rs`,
   its line 145).
   With no plan standing it calls `enter_the_removal_with_force` (`removal_resume.rs:170`).
4. `removal_entry.rs:332` calls `unmount_and_write_the_plan`
   (`removal_entry_unmount_and_plan.rs`,
   its line 134),
   whose body is the whole of the first change this removal makes:
   - its line 149 makes the staging folder the handler's unmount turn binds;
   - its line 153 asks the unmount (`request_the_unmount`) under a fresh nonce;
   - its line 154 verifies the answer (`verify_the_answer`);
   - its line 164 proves the add's registration again;
   - its line 184 publishes the destruction plan,
     last.
   The resumed path repeats the same five steps at `removal_resume.rs:310`,
     `:314`,
     `:315` and `:341`.
5. Only after that returns,
   and only when two forces were counted
   (`removal_completion.rs:185`),
   the removal asks the forced act at `removal_completion.rs:191`,
   and the first holder read of the whole path is inside that ask:
   `removal_act_the_order_asks_for.rs:79` calls `holders_of`,
   and `:126` hands what it saw to the arm (`before_the_removal_acts`).
6. The later reads are before destroys:
   `removal_completion_head_present.rs:180` scans before the head destroy,
   and `:331` scans before each snapshot request,
   both through `removal_completion_holder_scan.rs:58`.

The read that the accepted design calls the preflight is not on that path at all.
`plan_the_forced_removal` (`holder_preflight.rs:445`) has no caller outside its own folder's tests;
the specification says so itself:

<!-- quote-block: package/git-policy/cli/SPEC.md:7276-7285 -->
```text
The command's own preflight read is not made by anything,
and where it were made,
it refuses a holder that is the command's session or an ancestor,
with `caller-protected-holds`
(`src/native/worktree_clone_forced_removal/holder_preflight.rs`).
The act's own weighing makes the same decision from the chain it walks,
and a holder it finds there is what makes the act fork,
so that child ends it and no refusal of that list is passed by the detach:
that list belongs to the preflight,
which no command reaches.
```

The two stages the design's order puts between the read and the unmount are built and unwired:
`make_the_way_ready` (`the_structural_stage.rs:72`) and `take_the_copy_out` (`the_unmount_stage.rs:69`)
are called only from `the_copy_taken_out_of_a_namespace.rs`,
which no live path calls
(`rg -n "make_the_way_ready|take_the_copy_out" src/native --glob '!*_tests.rs'`).
What a two-force removal reaches is the signal stage through `end_here`
(`the_acts_shapes_and_endings.rs:125`).

So the build's order is:
the unmount,
its verification and the plan;
then the first holder read;
then the act's signal stage;
then a read before each destroy.
The accepted design's order is the read,
then the structural stage,
then the signals,
then the unmounts,
and the clone's own unmount last.
The two orders are opposite at their first step.

## The commits that changed a record's statement of the order

All times are the commits' own (`git log --format=%cI`),
and the searches are in `commits-that-touched-the-order-sentence.txt`.

- `d87262453c`,
  2026-11-30T02:19:09-05:00,
  built the act's caller and the typed two-force path;
  `168507d865`,
  2026-11-30T02:19:34-05:00,
  wrote the sentences that describe it.
  That pair put the sentence into `SPEC.md` in two places,
  into `README.md`,
  and into the module docs of `removal_act_the_order_asks_for.rs` and `the_act_the_removal_asks_for.rs`.
  The sentence described an order the code has never had:
  the entry writes the plan after the unmount,
  so no force at 02:19 could have made the act run before the first unmount request.
  **No decision stands behind it.**
  It described the code wrongly,
  and the correction moved it to what the code does.
- `7b5179e175`,
  2026-11-30T02:19:22-05:00,
  wrote the act's controls,
  and its description of the order in the same words.
  **No decision stands behind it.**
- `648bfc72bf`,
  2026-11-30T02:22:43-05:00,
  and `82ae61e6c7`,
  2026-11-30T02:44:10-05:00,
  put the same sentence into the two-forces design's paragraph for that round.
  **No decision stands behind it.**
- `d61309e6e9`,
  2026-11-30T06:22:21-05:00,
  rewrote the sentence in `SPEC.md` (both places),
  in `README.md` and in the two module docs to the code's order.
  Its own message says the earlier sentence was wrong and that it "held" as a finding:
  the records "put the act 'before the removal's first unmount request';
  the entry's `unmount_and_write_the_plan` asks the unmount first and publishes the plan last".
  **No decision stands behind the change.**
  The commit is unapproved and non-final,
  and it says so.
  It also added the sentence a person now reads at the unmount's refusal,
  which names the act's position and says no force count reaches the holder that stopped the unmount.
- `3ed258550e`,
  2026-11-30T06:23:09-05:00,
  made the same correction in the two-forces design,
  and its revisions list records the round.
  **No decision stands behind the change.**
- `7bcc73c8e4`,
  2026-11-30T06:25:42-05:00,
  kept the second pass's findings,
  this one included,
  in the package's findings record.

### The two `SPEC.md` sentences, before and after

The two places in `SPEC.md` at `168507d865` read:

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-order-sentence-before-and-after.txt:18-19 -->
```text
after the entry wrote the destruction plan and before the removal's first unmount request,
after the entry wrote the plan and before the first unmount request,
```

The two places at `d61309e6e9` read:

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-order-sentence-before-and-after.txt:22-23 -->
```text
after the entry unmounted the clone and wrote the destruction plan,
after the entry unmounted the clone and wrote the plan,
```

The one record that speaks of the departure as a departure is the coordinating session's,
and it defers the question rather than deciding it:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3959-3960 -->
```text
  Its reader also found that the accepted design scans before the first unmount while the build unmounts first;
  that is checked by a round of its own.
```

No commit changed the accepted design's statement of its order:
`git log --format='%h %cI %s' -S"The preflight is read-only and runs over every holder namespace"` names
`fbbe265fff` (2026-11-22),
which wrote it,
and `add61d06d6` (2026-11-25),
which quoted it into `holder_preflight.rs` without changing it.
`git log` shows no commit to that design's order passage after 2026-11-22.

## Which of the three readings holds

**The build departs from the accepted design.**
The evidence is the two orders above:
the design forbids a mount change before the read,
and the build's first mount change,
the unmount at `removal_entry_unmount_and_plan.rs:153`,
comes before the first holder read at `removal_act_the_order_asks_for.rs:79`;
and the design's read,
`plan_the_forced_removal`,
is reached by nothing on the command path.

The other two readings do not hold.

### The reading that a decision amended it

This reading is the one a reader will reach for,
and one decision does bear on the order.
The project's fifth answer of 2026-11-28 chose "Detach first (Recommended)",
and the text the project was shown says where the act sits:

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-order-sentence-before-and-after.txt:27-32 -->
```text
after writing the destruction plan the wrapper forks;
the child starts its own session,
changes to a directory outside the clone,
ignores SIGHUP,
records itself as the requester and makes the act;
the parent exits.
```

The plan is written after the verified unmount (the accepted destruction plan record),
so that answer places the act after the unmount,
which is the side of the order the build is on.
What it does not do is amend the read whose place this record is about:
it names the plan and the act and says nothing about the preflight,
nothing withdraws the design's rule,
which runs the preflight before the first structural act,
the first signal and the first unmount,
and the build follows the answer only up to the act's own position,
because the read the design calls the preflight is made by nothing at all,
before the unmount or after it.
So the honest statement is narrower than "no decision bears on the order" and stronger than
"the build follows an amendment":
the act's position after the plan was answered by the project,
the preflight's place was not,
and the read itself is unbuilt.
An amendment or a repair should therefore ask the owner about that answer's reach.
Every record that describes the code's order other than that answer was written by an agent,
is marked unapproved and non-final,
and says it corrected records to the code;
the one decision record that names the difference hands it to a round like this one.
The other decisions near it are compatible with the design rather than against it:
the holder-scan record of 2026-11-23 decided that the wrapper asks for a fresh scan before each destroy,
which the design's order also does;
the destruction plan record decided that the plan is written after the verified unmount,
which is why the plan cannot move earlier.

### The reading that the reader misread

The second pass of 2026-11-30 (same vendor,
its finding B8) rested on three places of the design,
said it had not read the whole step list,
and named no commit for the `SPEC.md` sentences it said were lost.
Having read the design's step list whole:
all three of its places say what it read them as saying,
and both lost `SPEC.md` sentences are traced to `d61309e6e9`,
with their words before and after above.
Its finding holds.
Two of its details now stand corrected rather than confirmed:
the sentence it saw as "the design's order" in the records was itself a wrong description of the code,
written four hours earlier and never true;
and the commit that changed `SPEC.md` is named here,
where the second pass left it untraced.

One smaller statement was still wrong,
and it belonged with this finding.
After the correction of 2026-11-30,
`SPEC.md` said the act is asked "before the first holder scan or destroy" (its line 7118),
yet the act's ask made the first holder scan itself
(`removal_act_the_order_asks_for.rs:79`,
before `:126`),
so the corrected sentence was still not the code's order in that one clause.
The round that wrote this section removed the sentence and its clause together,
and the specification now states the order
("The order as it is built now").
This record's own last section gave that line as 7113,
which was wrong;
7118 was the line.

## What a person meets today because of the departure

Three states follow from the built order.
Each is read from the sentences the wrapper prints and from the calls above;
none was produced by a run.

**An unmount that a holder refuses.**
A process of the command's own mount namespace whose working directory or open file is inside the clone
makes the unmount refuse.
What the person reads for that holder is the removal's own cancellation,
and not a sentence about a refused step.
The handler puts the clone back at its slot and files a `cancelled` receipt whose failed step is
`bind-gone` or `bind-present`
(`package/git-policy/cli/src/native/worktree_clone_mount_handler/sweep_unmount_answers.rs`,
the `ReattachCause::Busy` arm);
the wrapper carries those two words as the handler's rollback
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_self_cancelling_seam.rs`,
`THE_ROLLBACK_STEPS` and `is_the_handlers_rollback`);
and the one call that reads the removal's stop turns such a step into the cancellation
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:154`,
`at_the_unmount` in
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs`),
which the release's command path always wires
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:219`).
A recorded run of the built wrapper in a guest,
with a `sleep` whose working directory is the slot and two forces given,
exited 1 and printed the three lines in section `What a person meets today because of the departure`.
The run's own record is `package/git-policy/cli/e2e/README.md`,
its section `The typed command against a held clone, three shapes`,
arm `7a`.

<!-- quote-block: package/git-policy/cli/e2e/README.md:3460-3462 -->
```text
  removal of `fix-flaky-test` cancelled itself: the clone's unmount was blocked by a holder in another session, so nothing was destroyed and every snapshot survives. The clone is mounted at its slot.
  The staging folder, its record and its claim are kept and reported (claim-folder: the claim folder /root/removal-force-arm-13/checkout/.git/monochromatic-git-policy-cli-worktree-copy/staging could not be held (No such file or directory (os error 2))).
  Ways forward: end that job and run the removal again, or run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to read the state and put the clone back.
```

Nothing was destroyed there either,
the clone stands at its slot,
and the removal's staging folder and claim are settled or kept and reported.
The coordinating session quoted the sentence in section `What a person meets today because of the departure` to the project on 2026-11-30,
in that day's second question,
as what the build does for a shell standing in the clone.
It is not what that holder meets,
and the correction is recorded in the decision record
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A correction to what the second question said the build does today",
committed `16d092fc5e`).
This record keeps that sentence as the build's own text,
below,
and states which stop it belongs to:
a failed step that is not one of those two rollback words,
such as a reattach that refused or any other unmount refusal.

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-sentences-a-person-reads.txt:8-8 -->
```text
the unmount step `{step}` did not prove the clone absent ({said}), so the removal stops before it records a destruction plan and before the forced act is asked. Nothing was destroyed, every snapshot and bookmark stands, and the clone either stays where the step left it or stands at its slot again. Ways forward: find what holds the clone, release it, and run the removal again. The commonest holder is a process of this command's own mount namespace whose working directory or open file is inside the clone, such as a shell standing in the slot: no read of this release names one, and no force count ends one, so leaving that folder or ending that job is what frees this unmount. Two forces end the holders a fresh all-namespace scan names in another mount namespace, and that act runs only after this step has proved the clone unmounted, so no force count reaches the holder that stopped this unmount.
```

Nothing was destroyed and no plan stands at that stop either,
and the sentence is honest for it;
its own paragraph about the commonest holder describes a holder that reaches another stop.
The accepted design would have ended that holder before the unmount was tried,
by the second kind of holder its preflight walks for
(the design's lines 1463 to 1474:
a task whose working directory,
open file,
executable,
mapped file,
root,
thread working directory or bound socket lies inside the clone;
its order puts the signal stage before the unmount stage at `:2247-2255`,
and its kinds name "a leftover agent shell or a build job that `cd`'d into the clone" at `:1628`).
That the design would have ended it,
and not only named it,
is the correction at "What this record got wrong,
and the source of each correction".

**A holder met after the unmount has succeeded.**
The clone has left its slot and stands in the staging folder,
the plan is written,
and only then does the read run.
At two forces the act weighs every holder the read named and either refuses whole,
before a signal,
or ends what it can and stops at what it cannot;
the sentence for the second case says what the order did:

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-sentences-a-person-reads.txt:12-12 -->
```text
Nothing was destroyed: this command had already unmounted the clone from `{slot}` and written its destruction plan, and that plan stands. Every holder named as not ended still holds what it held.
```

So the person meets a removal that has taken the worktree out of use,
written a plan that resumes,
and possibly ended some jobs,
while a holder it could not end still holds what it held.
The way back is the plan's resume or `cancel-worktree-removal`,
and the cancellation writes a `mount` request and settles the staged folder before it settles the plan
(`the_self_cancelling_answer.rs`,
its module doc);
it restores none of the processes the act ended.

**A holder whose copy survives its task.**
If the act ends a holder's task and the copy still stands in that namespace,
the read before the destroy sees it again and the removal stops:

<!-- quote-block: doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first-evidence/the-sentences-a-person-reads.txt:16-16 -->
```text
a fresh all-namespace scan sees this clone held again, in {} namespace(s), and this removal asked the forced act once, before this scan ran:\n{}\n{incomplete} further read(s) could not be completed. Nothing was destroyed and nothing further was ended: the plan keeps every line it had, and the clone stays unmounted. The scan names a mount namespace that keeps a copy, and it does not say whether the act ended a task there and another took the copy afterwards, or whether the act never named that namespace at all. Ways forward: run `git worktree remove --force --force` again, which asks the holders a fresh scan sees to be ended, and release anything a person holds inside a folder of the clone: no scan of this release names a process that holds the clone through its working directory or an open file in this command's own mount namespace, and no force count ends one.
```

The design exists to make this state unreachable in it:
its unmount stage takes the copy out of every holder's namespace after the signals,
and its read first makes sure that stage can finish.
That the copy outlives the task is the reason the design has an unmount stage at all
(a statement about the design's own reasoning,
not a measurement of a kernel here);
what is read from source is that the stage is unwired.

## The two ways to mend it, ranked

Both ways keep the plan where a decision put it,
after the verified unmount,
because the plan's `unmount_nonce` names the receipt (`plan_record.rs:145`,
and the destruction plan design's "The first write sits at step 4,
after the unmount and the proof").
What moves is the read,
and what happens to it.

### Way one: build the read first, as the accepted design states it

The holder read and the preflight run before the first unmount,
the structural stage and the signals follow them,
and the clone leaves its slot only when the removal knows it can finish.

Example:
a mount sits under the copy,
or a namespace whose table this account cannot read.
Read first,
the preflight meets it and refuses,
and the person's worktree is still at its slot,
still mounted,
with no plan and no ending.
Read after,
as built,
the removal unmounts the clone first,
and the person's slot is empty when the refusal arrives.

This example used to be a rootless container's locked copy and the refusal `holder-locked`,
which was stale for two forces:
`holder_endings.rs` gives a locked holder `end-blockers-then-unmount`,
and the specification says "A locked namespace is met by no refusal either".
The two refusals here are ones the 2026-11-28 answer keeps
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
the eleven states that stay refusals).

What this way must solve,
and why it is more than moving a line:
the wrapper's own read sets nothing aside
(`holder_scan.rs`,
its module doc:
"It sets nothing aside:
the managed attach at a slot is a holder like any other while it stands"),
so the read this section describes as "the wrapper's own read" moved before the unmount
names the clone's own attach at the slot in the command's own namespace and would refuse every removal.
It is `the_holder_lines`,
which merges `own_mounts` with `holders`,
that does that:
`HolderScan` keeps the reader's own namespace apart from `holders`
(`src/clone_holder_scan/holder_scan.rs`),
so a read built on `holders` alone never refuses the removal on its own attach.
The read that runs first must still keep the design's route rules,
which is what its preflight does by keeping only the members it can act on,
and the act of this way must be able to run before the plan exists,
which today it cannot:
it rereads the plan a child would act for.
The round that wrote this section took the other half of that:
the refusals run before the unmount,
and only the endings wait for the plan.
The parts of the design's read the wrapper cannot make for another account
(the second kind of holder,
and other accounts' tables) stay with the root channel the design decided,
which no command reaches today.

### Way two: amend the design to the build's order, and say what it gives up

The decision record would say the clone leaves its slot first,
the read second,
and the plan with the verified unmount,
and would have to state four things the design now states differently:

- that the guarantee "refuses before ending anything" becomes "refuses before destroying anything",
  so a holder met after the unmount is met with the clone already out of use;
- that the holder that refuses the unmount is named by no read and ended by no force count,
  which is what the shipped sentence says;
- that the plan,
  its resume and the cancellation are the way back from a refusal after the unmount,
  and that a cancellation cannot restore an ended process;
- that the preflight,
  the structural stage and the in-namespace unmount stage stay unbuilt until a round reaches them,
  or are struck from the design.

Example:
a shell stands in the slot.
Unmount first,
the unmount refuses,
nothing is unmounted after the handler's rollback,
no plan is written,
and the person reads the sentence in section `Way two: amend the design to the build's order, and say what it gives up`,
which tells them to leave the folder.
Read first,
with today's read and no set-aside,
the same removal would refuse itself on its own attach,
and with the design's read the same shell would be named before the unmount was tried.

**Ranking:
way one,
then way two.**
Way one delivers what the person typed two forces for:
a removal that changes nothing it cannot finish with,
and a holder named while the worktree still stands.
What it does not deliver is either-or:
the design's own third refusal state leaves the namespaces before a kernel refusal changed
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2262-2267`),
and a holder that outlasts `SIGKILL` stops any order partway.
Way two delivers the code's convenience and honesty of record,
at the cost of a state the design was written to avoid:
a worktree out of use,
a plan standing,
and possibly jobs already ended,
for a removal that then refuses.
The reason way two ranks second is not its cost to build,
which is lower,
but what it gives the person at the moment of a refusal.

## The issue filed

Issue 6793,
"git-policy-cli:
the forced removal unmounts the clone before the read its accepted design puts first" (`gh issue create`,
whose `createdAt` is 2026-11-30T20:52:16Z,
labelled `ready-for-agent`).
It names the departure,
the two sides of the order with their places,
the absence of a decision behind the records that were rewritten,
and the two ways to mend it,
and it carries no `Closes` line
(nothing in this round closes it;
a repair or an amendment does).
Searched before filing,
with `gh issue list --state all --search` over "preflight",
"holder-locked",
"scan before the unmount",
"unmount first",
"forced removal order" and "holder scan before destroy";
no open or closed issue named this order.

## What this record did not verify

- **No removal was run,
  on this host or in a guest.**
  That the built calls run in the order above is read from the source,
  not watched at a terminal.
  The brief for the round said to read the source at `main` and to compile nothing of the wrapper crate,
  and this host's pool is not a run's to change.
- **The two-forces design was not read whole.**
  Its order paragraph,
  its round paragraph,
  its preflight refusals and its child paragraph were read whole,
  and the rest of its 5,008 lines (`wc -l`) were not read.
  The accepted design's step list and preflight section were read whole,
  and its order passages twice.
- **What a person meets is read from the shipped sentences,
  not from a run.**
  Which of the three states a given removal meets depends on the holder and the kernel;
  no state here was produced.
  In particular,
  that a holder's copy can outlive its task is the design's own premise,
  and no measurement on this host tested it.
- **The root channel was not examined.**
  The accepted design's step list is a handler's order,
  and the build's read is the wrapper's;
  whether the handler could keep the design's order was not read.
- **Nothing measured the read's cost** before or after an unmount,
  so no claim here rests on a timing.
- **The `cancel-worktree-removal` path was read only at its module doc**,
  enough to say it writes a mount request and settles the staged folder first;
  its own refusal paths were not read.
- **The repository's linter was run on this record and its evidence**,
  and the record was rendered once with `pandoc --from=gfm --to=html5` and read;
  neither proves the order claims.

## What this round chose that the brief did not decide

- **The record's home:
  `doc/troubleshooting/`,
  not `doc/planning/`.**
  What was found is a defect with a diagnosis and an issue,
  which is what this family holds (rule `DL3`);
  the mending proposal inside it is a proposal and says so.
  Way not taken:
  `doc/planning/`,
  whose records are designs put to the owner.
  Cost of what was taken:
  a proposal now sits in a diagnosis record,
  and a planning record will have to restate it if the owner asks for one.
- **The quotations are checked by a copy of the precedent checker**
  (`doc/planning/cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see-evidence/check-the-quotations.py`)
  rather than by a new format.
  Way not taken:
  a checker of this family's own.
  Cost:
  two copies of one script to keep,
  and the copied one is unmodified.
- **The departure is reported for the head-present paths only**
  (a fresh entry and a resumed plan),
  because those are the two that unmount and then read.
  The head-gone path reads no holder and unmounts nothing,
  and was not treated.
- **The one wrong clause left in `SPEC.md` is recorded here and named in the issue**,
  not fixed by this round:
  this round changed no source and no specification,
  and the line this bullet first gave as 7113 is 7118.
  Way not taken:
  correcting it in the branch that found it.
  Cost,
  which ended when the next round removed the clause:
  a reader of the specification could still read that the act ran before the first holder scan.
- **No second issue was filed** for that clause or for the four-hour-old wrong sentences,
  because one departure is one issue and both are named in it.

## What this round did not run, and that nothing of it is left

`mise run`,
`cargo`,
`cargo nextest`,
`pnpm` and every container were not run:
the round needed none of them,
and the brief forbade compiling the wrapper crate.
What ran was `git`,
`rg`,
`awk`,
`sed`,
`grep`,
`nl`,
`wc`,
`date`,
`cp`,
`mkdir`,
`ps`,
`systemctl --user` with `--no-ask-password`,
`python3` for the quotation checker and the script that writes the sentences,
the repository's linter,
`pandoc`,
and `gh issue list`,
`gh issue view` and `gh issue create`.
Every command that was not a read of the tree ran in a transient
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set,
with `--expand-environment=no`,
so each ended with its command and left no unit behind.

No process,
`scope`,
unit,
container or guest of this round's work is left.
Checked at 2026-11-30T16:00:04-05:00 with `systemctl --user list-units --no-ask-password --state=running --type=scope`,
which named no scope of this round,
and with `ps --no-headers -eo pid,args` read into a file and searched for this round's worktree,
which found only the round's own harness:
its shell,
the Pi driver's `node` processes,
and the unit that started the run.
No container and no guest was started,
so none was destroyed.
