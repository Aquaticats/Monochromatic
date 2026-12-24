# A two-force removal ends what stops the clone's own unmount, before the plan: the order, and the one question left

## Status

### The fifth revision, written at 2026-11-30T20:51:44-05:00


Unapproved and non-final:
the owner declares completion.
This is the fifth revision,
written at this branch's tree after `origin/main`'s `dd9cc94f28` was merged into it as `3e2b7c428b`
(an earlier `9e6ecf5793` stands in it as `90d6a3bfec`),
by a Pi run on a model of another vendor than the fourth revision's writer,
not by the project.
It changes no source file and no test.
It revises this page and its evidence folder,
and it leaves standing the correction the fourth revision made in
`doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md`.

What it does:
it opens every finding of the second gate read of 2026-11-30 at the source that finding cites,
says for each whether it holds and what the page now says,
and answers each by the number that read gave it.
It replaces the page's question with that read's own draft,
checked statement by statement against the files the draft's `Backing:` lines name,
on this branch:
a statement the source does not carry was corrected from the source or cut,
and a statement that was reasoned and not read keeps the words that say so.
It states each of the three things that read found in the build,
which this round does not mend because it changes no code,
with the file and the lines.
It carries the three points the session took from that draft under the owner's standing word,
with the owner's veto open,
as the project's own adoptions and never as the reader's proposals,
and it records the one place where an adopted point and one option cannot both hold.

What it does not establish:
nothing here was built,
so no option has run inside the wrapper.
Every claim about behaviour is marked with what it rests on:
a real invocation,
the producer's source,
or an inference from reading.

The evidence beside it is
`cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-evidence/`:
the gate reads this page answers,
kept whole because the scratch folder each was written in expires;
the probe's script and its arms,
from the guest passes run 4,
run 5,
run 6 and the one arm run on its own;
and the quotation checker with its run.
## What a person meets today

A worktree of this repository lives on a ZFS clone,
its own dataset mounted at its slot under `.claude/worktrees/`.
`git worktree remove --force --force <slot>` asks the installed root handler to unmount the clone,
and the handler binds a staging folder in the account's cache,
makes the bind private,
moves the clone onto it,
proves the placement,
and unmounts there
(`src/native/worktree_clone_unmount/unmount_turn.rs`,
its module doc).
A process of the command's own mount namespace whose working directory,
open file,
running executable,
mapped file or root lies inside the clone makes that unmount refuse `EBUSY`
(measured,
"A plain unmount refuses while a holder stands").

The handler's busy answer puts the clone back at its slot and files a receipt whose outcome is `cancelled`
and whose failed step is the word `bind-gone` or `bind-present`
[read `src/native/worktree_clone_mount_handler/sweep_unmount_answers.rs:150-175`].
The wrapper has those two words copied as the handler's rollback
[read `src/native/worktree_clone_removal_proof_and_plan/the_self_cancelling_seam.rs:49-53`]:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_self_cancelling_seam.rs:49-54 -->
```text
pub const THE_ROLLBACK_STEPS: &[&str] = &["bind-gone", "bind-present"];

/// Whether one receipt's failed step is the handler's rollback of a busy unmount.
pub fn is_the_handlers_rollback(step: &str) -> bool {
    return THE_ROLLBACK_STEPS.contains(&step);
}
```

The removal's verification refuses any receipt that is not `done`,
naming the receipt's own failed step
[read `src/native/worktree_clone_removal_proof_and_plan/unmount_request.rs:341-391`],
and the whole ordered removal's stop passes through one call that turns such a step into the removal's own cancellation
[read `src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:154`]:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:154-154 -->
```text
    .map_err(|stop| return at_the_unmount(input, stop))?;
```

`at_the_unmount` cancels the removal where the failed step is one of the handler's two rollback words,
and answers the step's own refusal everywhere else
[read `src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs:63-103`
and `:116-163`]:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs:149-163 -->
```text
    if !is_the_handlers_rollback(step.as_str()) {
        return stop;
    }
    let the: TheStopTheRemovalTakes<'_> = TheStopTheRemovalTakes {
        cancelling: input.cancelling,
        common_dir: input.entry.common_dir,
        slot: input.entry.slot,
        plan: None,
        holders: &[],
        stop: TheStopPoint::InStaging,
    };
    return match cancelled_at(&the) {
        Some(stopped) => the_stop_carrying_the_lines(stopped, carried.as_slice()),
        None => stop,
    };
```

The release's command path always wires that answer
[read `src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:162` and `:219`,
`cancelling: Some(cancelling)`],
so the busy arm does not reach a sentence about a refused step:
it reaches the cancellation,
whose first line is built from the stop point's own clause
[read `src/native/worktree_clone_removal_cancel/the_cancelled_removal.rs:99-119`]:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_cancel/the_cancelled_removal.rs:103-105 -->
```text
            WhereItStopped::InStaging => {
                "the clone's unmount was blocked by a holder in another session"
            }
```

and whose status is the wrapper's refusal status
[read `src/native/worktree_clone_removal_cancel/the_cancelled_removal.rs:51` and `:279-281`,
`pub const CANCELLED_BY_ITSELF: i32 = 1;`].

The repository holds a recorded run of exactly this case.
A built wrapper typed the person's own words in a guest,
against a clone held by a `sleep` whose working directory is the slot,
with two forces given
(`package/git-policy/cli/e2e/README.md`,
"The typed command against a held clone,
three shapes",
arm `7a`,
read at lines 3453 to 3480):

<!-- quote-block: package/git-policy/cli/e2e/README.md:3460-3462 -->
```text
  removal of `fix-flaky-test` cancelled itself: the clone's unmount was blocked by a holder in another session, so nothing was destroyed and every snapshot survives. The clone is mounted at its slot.
  The staging folder, its record and its claim are kept and reported (claim-folder: the claim folder /root/removal-force-arm-13/checkout/.git/monochromatic-git-policy-cli-worktree-copy/staging could not be held (No such file or directory (os error 2))).
  Ways forward: end that job and run the removal again, or run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to read the state and put the clone back.
```

That arm's own row reads `exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none`,
and the arm's record says nothing was ended,
by number or by command word,
and that the holder and the run's own bystander both stood after it
[read `package/git-policy/cli/e2e/README.md:3426-3434` and `:3473-3480`].
Arm `7b`,
an open file held on a descriptor,
is "the same three facts,
in the same words" [read `package/git-policy/cli/e2e/README.md:3481-3486`].
The run is the code at commit `012c437ae4`,
and every file that builds that cancellation and that unmount answer is unchanged between that commit and this
branch's tree:
`git diff --stat 012c437ae4 HEAD --` over `the_cancelled_removal.rs`,
`removal_self_cancelling_step.rs`,
`the_self_cancelling_seam.rs`,
`the_self_cancelling_answer.rs`,
`the_cancelling_sequence.rs`,
`unmount_turn.rs`,
`unmount_pair.rs`,
`unmount_record.rs`,
`sweep_unmount_answers.rs`,
`sweep_one_clone.rs`
and `sweep_unmount_under_the_claim.rs` printed nothing [run].
That the recorded output is this tree's follows from that comparison and from no run at this tree.

So what a person meets for a shell in the clone is the cancellation,
not the sentence about a refused unmount.
The sentence that says "no read of this release names one,
and no force count ends one" is a different stop's,
reached when the failed step is not one of the handler's two rollback words:
a reattach that refused,
a pair whose topmost mount after the call was not the bind,
or any other unmount refusal
[read `src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:304-305`,
`sweep_unmount_answers.rs:176-200`].
That sentence's own paragraph about the commonest holder is stale against the build;
it is the build's text and not this page's claim.

The third revision quoted that sentence as what a person meets,
and every passage that rested on it is corrected here:
the question's context,
the death states that said a busy answer leaves the staging folder and the intent standing,
and the option that said the receipt cannot tell a busy roll-back from a refusal made before the bind.
The coordinating session quoted the same sentence to the project on 2026-11-30
and has since recorded the correction in the decision record
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A correction to what the second question said the build does today",
written at 2026-11-30T18:48:43-05:00,
committed `16d092fc5e`);
the same wrong sentence stood in
`doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md`,
and this revision corrects it there.

### The state a busy answer leaves

The cancellation's first act is a `mount` request under a fresh nonce,
written before anything else,
"because a standing `unmount` request must not be acted on again"
[read `src/native/worktree_clone_removal_cancel/the_self_cancelling_answer.rs:12-18`
and `src/native/worktree_clone_removal_cancel/the_cancelling_sequence.rs:1-12`].
It waits for that answer,
which a clone standing at its slot with its recorded identity answers `done` without a second attach
(`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md:1275-1279`),
then settles the staging folder and the removal's claim,
and finally removes a plan that witnessed nothing [read `the_cancelling_sequence.rs:5-12`].

So a busy answer leaves,
in the account's records:
the clone at its slot,
a `mount` request standing rather than the refused `unmount` one,
the staging folder settled or kept and reported,
no plan,
and a claim a later command takes over under the claim's own rule
[read `src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:88-91`].

That is the state the third revision described as "the state today's `EBUSY` already leaves",
by a sentence saying the staging folder and the intent stand:
a sentence about a different stop.

### What the build tells a person about a handed-on removal

When two forces hand the rest of a removal to a child of the command's own session,
the command answers with `REFUSED_EXIT_CODE`,
which is 1,
and not `REMOVED_EXIT_CODE`,
which is 0 and "says the worktree is gone"
[read `src/native/subvolume/subvolume_command.rs:80` and `src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:77`,
`pub const REFUSED_EXIT_CODE: i32 = 1;`,
and `pub const REMOVED_EXIT_CODE: i32 = 0;`,
with the stop's own mapping at `:250-267` and its reason in the doc comment at `:238-243`].
A test asserts that mapping [read `removal_command_path_tests.rs:163-171`,
not run here].
The sentence the child's act prints still says status 0
(`src/native/worktree_clone_forced_removal/the_childs_act.rs:171-173`,
quoted under "The three pieces every option reuses"),
and two tests still assert that sentence
[read `the_childs_act_tests.rs:178` and `removal_completion_forced_arm_tests.rs:441`,
and `rg 'ends here with status'` over `src/native/`].
So the sentence and the code disagree today,
and that disagreement is the build's,
not this page's:
another round mends the sentence.

The line a person reads about a handed-on act's outcome is printed by the next command that reads the slot,
and that reader starts from the slot's destruction plan:
it matches the receipt against the plan's own unmount nonce and clone identity,
prints only for an act whose outcome word is not `done`,
which is to say that a finished act is no news,
and prints nothing for a slot whose record or plan does not read
[read `src/native/worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs:1-31` and `:279-301`].
The act answers under the plan's own unmount nonce for the same reason:
a fresh nonce there "answered no plan and the line a person is owed never printed"
[read `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:126-142`].
No production code reads the progress file that the child writes:
`ProgressFile::live` is called at `the_childs_act.rs:97` and at no other place in `src/native/`
(`rg 'ProgressFile::live'` printed that one call).
So an act that went on before any plan existed has nothing that could tell a person how it came out,
and a success prints nothing for anyone.
That is what the build does today,
and the question at the end of this page names the reader it would need.

### What starts a sweep of the handler, and what a standing request gets

The gate read named the hazard and did not read what starts a sweep.
Two starts do [read `src/native/worktree_clone_mount_handler/handler_mode_dispatch.rs:442-447`]:

- The first is ZED's own start.
  ZED runs the zedlet `/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets`,
  a link to the root-mode file,
  with no argument at all [read `src/native/worktree_clone_mount_handler/handler_install_paths.rs:43-51`
  and `src/native/worktree_clone_mount_handler/root_mode_names.rs:39-43`],
  and a start under that name with no argument is the attaching sweep
  [read `src/native/worktree_clone_mount_handler/attaching_sweep_mode.rs:1-8`].
  ZED starts that file on the pool's history events,
  and the events include the ones a removal writes itself when it destroys snapshots and a head.
  That a removal's own destroys reach a sweep is an inference from the file's name and ZED's history-event rule;
  no run here shows it.
- The second is the boot unit.
  `boot-reconcile` runs its own checks,
  then the same sweep,
  then this boot's readiness record [read `src/native/worktree_clone_mount_handler/boot_reconcile_mode.rs:1-20`].

Words with no mode word after them are refused,
so the sweep is reached from those two starts and not from a person typing a mode word
[read `src/native/worktree_clone_mount_handler/handler_mode_words.rs:88-95`].

Every sweep enumerates the pinned parent's clones and reads each clone's durable intent,
and an `unmount` intent goes straight to the unmount turn
[read `src/native/worktree_clone_mount_handler/sweep_one_clone.rs:211-215`].
That turn takes the handler's own per-slot root claim,
which is a different claim from the removal's,
and its module says it will "leave the durable intent as it is"
[read `src/native/worktree_clone_mount_handler/sweep_unmount_under_the_claim.rs:58-77`
and `src/native/worktree_clone_mount_handler/per_slot_root_claim.rs:1-20`].
Nothing on that path reads the receipt filed for the request's nonce [run:
`rg --count-matches 'receipts\.' src/native/worktree_clone_unmount/unmount_turn.rs
src/native/worktree_clone_mount_handler/sweep_unmount_under_the_claim.rs
src/native/worktree_clone_unmount/unmount_checks.rs
src/native/worktree_clone_mount_handler/sweep_one_clone.rs` printed nothing,
exit 1],
and the sweep's only receipt comparison is the one that keeps an unchanged `done` receipt for a clone whose
mount already stands [read `src/native/worktree_clone_mount_handler/sweep_one_clone_answers.rs:135-146`].

Two consequences hold by reading and are not measured:

- A `mount` request standing on a clone that stands at its slot is answered `done` without a second attach,
  so a sweep that meets one writes a receipt and changes no mount.
- An `unmount` request standing on a clone whose holder has gone is acted on again by the next sweep,
  which unmounts the clone,
  whether or not a plan stands and whether or not the removal that wrote the request still waits.
  The clone then stands unmounted with no plan,
  which is the state no reader recovers from:
  the next run's entry proves the slot and finds no clone there,
  no plan stands to resume,
  and the way back is to mount the clone at its slot again,
  which no sentence says.

So a removal that ends holders while a first `unmount` request stands leaves that request readable by any sweep.
The third revision's second shape did exactly that and did not cost it.
Both options below write a `mount` request under a fresh nonce before their first signal,
which is the cancellation's own first act,
and their death states say what a sweep then meets:
no `unmount` request of theirs stands while a holder they end still runs,
and a refused request an earlier killed run left is replaced before the first signal.
A clone whose own request is `mount` keeps that intent after it attached,
so `mount` and not "no request" is the state that stands
[read `src/native/worktree_clone_mount_handler/sweep_one_clone.rs:45-51`].

## What the records decide

Three answers decide parts of this design.
They are adopted here,
each in its record's own words,
and the project can veto any of them.

### The holder is ended before the plan

`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4200-4211`,
answered at 2026-11-30T17:35:58-05:00:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4200-4211 -->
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

Adopted:
the holder is ended,
it is ended before the destruction plan stands,
and it is ended so that the unmount can succeed.
What is still owed is how the removal gets there,
which is the question at the end of this page.
That answer's first half,
that a two-force removal makes the refusals it can make from reads before the clone leaves its slot
(`:4189-4199`),
is another round's build and this page's sibling.
The refusals it makes and the endings this page designs both need a read,
and the session has since adopted the placement between them:
no process is ended until every refusal the removal can make from reads has been made,
in both options of the question
(see "What the session adopted" in the question).
That placement is what makes this answer's "no process ended" true of these endings as well as of those refusals,
and it is the session's (**Written by an agent**) and not a record's:
neither the 2026-11-30 answer nor the accepted design's rule says where the removal's own read sits against the
refusals it makes after the plan.

### The root handler ends the holders only it can read, as a later stage

`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:27-37`,
decided on 2026-11-22:

<!-- quote-block: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:32-37 -->
```text
The project chose "B:
root handler (Recommended)":
the wrapper writes a request that the installed root handler reads,
and root ends the holders,
through the property and receipt protocol the route already installs.
No second privileged channel is added.
```

`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1103-1105`,
answered with no veto:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1103-1105 -->
```text
- a process of another account that holds the clone is ended through the installed root handler,
  with `SIGTERM`,
  a wait and `SIGKILL`;
```

and the same record's answer for a system unit's task
(`:1082-1087`),
which the handler ends "the way it ends another account's (SIGTERM,
2 seconds,
SIGKILL)".

The accepted design names that channel and its reach
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1615-1621`,
accepted 2026-11-23 in `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:43-44`):

<!-- quote-block: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1616-1621 -->
```text
"By what channel a holder of another account is ended") is the channel:
the installed root handler,
on the account's request,
through the property and receipt protocol.
No second privileged channel is added,
and the account alone does not act.
```

Adopted:
a holder the account's own read can name is ended by the account's own process,
and a holder only root can read,
another account's task or a system unit's,
is ended through the installed root handler,
and that stage is later than this question's,
because its read does not exist.
That "later" is not the cited answers' own word:
neither the 2026-11-22 answer nor the 2026-11-28 one carries it.
It comes from the 2026-11-30 answer of "Refuse first" (`:4194-4197`),
where it is the design's own refusals that come later,
and this page applies the word to the endings of another account's holders as its own adoption.
That adoption sits in the question's veto-open list and not among the records' decisions.
Which half of the design's last clause governs was the gate read's minor finding 27:
`the account alone does not act` reads as if every ending went through root,
while the shipped endings for the account's own processes are the account's own,
and the answered 2026-11-28 text limits the handler to other accounts' tasks and a unit's.
This page reads the clause as the channel's,
not as a rule that every ending is root's,
and says so here rather than changing either record.

### The plan's first write stays after the unmount and the proof

`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:1361-1365`,
accepted 2026-11-23
(`doc/decision/cli-git-zfs-removal-side-records-and-the-adds-record-accepted.md:6-9`
and `:30-33`,
"Accept the three (Recommended)"):

<!-- quote-block: doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:1361-1365 -->
```text
The first write sits at step 4,
after the unmount and the proof,
which is the proposal's order and also the honest
one:
a plan written earlier would name an unmount that never happened.
```

Adopted:
the plan's first write stays where it is.
The 2026-11-30 answer ends the holder before the plan,
so the order for this holder is end,
unmount,
prove,
plan,
and not plan,
fork,
end,
unmount.
The third revision's shape 5 moved the plan forward and asked the project to choose it;
it is not offered here,
and the answer of 2026-11-30 is not reopened by this page.

## The build's order, as it stands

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
    and its first step is the fresh all-namespace scan [read `removal_act_the_order_asks_for.rs:79-81`].
4.  The handler's unmount turn reads no holder before it moves the clone:
    its documentation lists the checks,
    the staging folder,
    the bind,
    the move,
    the placement proof and the pair's unmounts,
    and no scan
    (`src/native/worktree_clone_unmount/unmount_turn.rs:1-30`).

The act's own module says what that order costs:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:73-77 -->
```text
///  It runs after the entry's unmount and plan,
///  so a refusal here has already changed the slot,
///  and a holder that holds the clone through its working directory in the command's own namespace is
///  named by no read of this file:
///  an unmount such a holder refuses stops the removal before this act is asked.
```

### The three pieces every option reuses

The build's rule for which holder goes to a child of the command's own session is wider than the protected set alone:
the act detaches when a holder is either protected or spared as the requester's own unit
[read `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:198-203`].
The protected set is the command itself,
its session leader and every ancestor of the command
[read `src/native/worktree_clone_forced_removal/the_weighing_the_act_makes.rs:433-462`],
and the unit half is any task the kernel lists in the command's unit,
or any task in the command's own control group where that line names no unit
[read `src/native/worktree_clone_forced_removal/the_never_end_set.rs:176-183` and `:285-339`].
A holder above the unit,
the account's own manager,
and the machine's first process are refused in the command and in the child alike
[read `src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:81-107`
and `src/native/worktree_clone_forced_removal/the_never_end_set.rs:288-362`].
When the child is that unit's own process,
a holder in the unit may never be ended,
because a process beneath the unit that asked dies with it.

A shell in another terminal is therefore not outside the set by being in another terminal.
It is outside the set when it runs outside the command's unit and outside the command's own control group,
and on this workstation every session's Bash commands share one control group,
which `CLAUDE.md:105` states,
so a leftover shell or build job of another agent session is in the command's own group and goes to the new process
[reasoned from those two facts,
no run shows it].
The question's section "Who is ended where" states this for the person who decides.

A process that may end the command's own shell is what the build lacks.
Its detached child is reached only from the act,
at `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:202`;
the act is asked only after the entry's unmount and plan,
at `src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:191`;
and the child's own line says both are already done:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_childs_act.rs:171-173 -->
```text
        "two forces were given, and a holder is this command's own session leader or one of its ancestors, so the rest of the removal of the slot `{slot}` ({dataset}) went on in a child of its own session (process {number}, session {session}, group {group}).\n\
         This command had already unmounted the clone from its slot and written the destruction plan, and that plan stands. The child ends those holders, makes the rest of the removal, and files its own answer in the receipts folder at {receipt}.\n\
         This command ends here with status 0 and says nothing further. While the plan stands, each command this repository forwards prints one line of that answer, and `git worktree remove {slot}` adopts the plan and finishes the removal.\n",
```

So an ending before the plan needs a child that exists before the plan,
which the build has not.
The sentence quoted above also says the command ends "with status 0",
which the build no longer answers:
the hand-over answers 1 today,
and the sentence and the code disagree
("What the build tells a person about a handed-on removal").
The build's own note on the child it has is why that child should be a new program rather than a copy of the parent
[read `src/native/worktree_clone_forced_removal/the_detached_child.rs:53-61`]:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_detached_child.rs:59-61 -->
```text
//!  A round that can make the child an `execve` of the wrapper owes that change;
//!  until then the four calls below are the async-signal-safe ones the page allows and the act
//!  after them is the risk the crate already carries.
```

This page adopts that:
the pre-plan child is the wrapper started again as a new program,
with a hidden word naming the slot,
the two forces and the caller's recorded identity,
not a second copy of the parent after `fork`.
What it must rebuild after that start is read from what the build's child already does under a claim it takes over:
the child starts its own session,
changes to a directory outside the clone,
ignores `SIGHUP`,
takes the slot's claim over through `take_claim_over`
[read `src/native/worktree_clone_forced_removal/the_detached_child.rs:369-400`
and `src/native/lock/single_owner_claim.rs:388-397`],
records itself as the requester [read `src/native/worktree_clone_forced_removal/caller_property.rs:435`],
and rereads the records it decides on under the claim.

The busy answer with its checked reattach is described above:
the clone put back at its slot,
the bind unbound when it is empty,
and a `cancelled` receipt naming `bind-gone` or `bind-present`.

## The gate read's findings, each opened at its source

The gate read is `cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-evidence/`,
file `the-gate-read-of-2026-11-30-review.txt`,
a copy of a second pass by a reader of the same vendor,
whose own first line is "Second pass (same vendor),
not an independent review".
It is not an independent review.
It lists 28 findings:
5 that block its question,
10 to fix before asking,
and 13 minor,
numbered 1 to 28 in that one list [read the copy,
headings "Blocks asking",
"To fix before asking",
"Minor"].
Each is answered below with the source it cites opened,
whether it holds,
and what this page says now.

### The five that blocked asking

#### 1. What a person meets today is not the sentence the page quoted

Held.
Opened:
`sweep_unmount_answers.rs:150-175` files the rollback receipt,
`the_self_cancelling_seam.rs:49-53` holds the producer's two words,
`removal_completion.rs:154` maps the stop through `at_the_unmount`,
`removal_self_cancelling_step.rs:116-163` cancels on a rollback,
`removal_command_path.rs:162` and `:219` wire the answer,
`the_cancelled_removal.rs:99-119`,
`:214-276` and `:279-281` build the report and the status,
and `package/git-policy/cli/e2e/README.md:3426-3480` records the run.
What the page says now:
"What a person meets today" quotes the recorded run and traces that route,
names the stop the sentence about a refused unmount belongs to,
and states the state a busy answer leaves.
The receipt does already carry the word,
so no receipt change is in either option.
A change that makes two forces end the holder instead of cancelling changes a build default:
the seam ties the 2026-11-22 cancellation answer to a removal without `--force`
[read `the_self_cancelling_seam.rs:6-12`],
while `at_the_unmount` applies it to a busy rollback at any force count,
and the recorded run is at two forces.

#### 2. Who ends a holder only the root handler can read is already decided

Held.
Opened:
`cli-git-zfs-forced-removal-authority-and-reach.md:27-37`,
`owner-answers-of-2026-11-28-...md:1082-1087` and `:1103-1105`,
and the accepted design's channel at `:1615-1621`.
The question is not asked;
"What the records decide" adopts that answer in those words,
and the funded channel is the later stage.
The third revision's option C is gone,
because it was this question's matter and not the first question's.
The review's further point,
that the question was not separable from the first,
holds too:
that option was "the root handler ends the holder",
which the other answer forbids as a first stage.

#### 3. The plan's first write before the verified unmount is already decided

Held.
Opened:
`cli-git-zfs-removal-destruction-plan-record-design.md:1361-1365`,
its acceptance at `cli-git-zfs-removal-side-records-and-the-adds-record-accepted.md:6-9` and `:30-33`,
and the 2026-11-30 answer at `:4204-4211`.
The question is not asked.
Shape 5 is described once,
in "The ways that were weighed",
as a way the answer excludes,
and the words the project gave up are not asked for again.

#### 4. The recommended option named a child the removal does not have

Held.
Opened:
`the_childs_act.rs:58-67` says the child rereads the plan the order wrote before it ends anything,
the act is reached only after the plan,
and `the_childs_act.rs:171-173` prints that the unmount and plan are done.
The build's child cannot serve an ending before the plan.
What the page says now:
"The three pieces every option reuses" states that an ending before the plan needs a child that exists before the plan,
which the build has not,
adopts the `execve` the build's own note says is owed,
and both options say the same.
The child's making is no longer an option's hidden cost.

#### 5. A first `unmount` request stands, and a sweep of the handler acts on it again

Held on the mechanism,
and the part the review could not read is read above.
Opened:
`sweep_one_clone.rs:211-215` sends an `unmount` intent to the turn,
`sweep_unmount_under_the_claim.rs:58-77` leaves the intent as it is,
`per_slot_root_claim.rs` shows the handler's claim is not the removal's,
the `rg` run over the turn's four files printed nothing,
and "What starts a sweep of the handler" names ZED's start and the boot unit.
By reading and not by measurement,
a sweep in that window unmounts a clone whose holder has gone,
with no plan and no removal waiting.
What the page says now:
both options write a `mount` request under a fresh nonce before the first signal,
which is the cancellation's own first act,
and their death states say what a sweep then meets;
the first option never puts an `unmount` request on the clone while a holder it ends still runs,
and the ranking weighs that.

### The ten to fix before asking

#### 6. The recommended order read after the first unmount, against the accepted order

Held.
Opened:
the design's rule at `:2132-2134`,
its fixed order at `:2247-2255`,
its step list at `:1708-1710` and `:1726-1729`,
and the owner's first answer at `:4189-4199`.
What the page says now:
the question's two options differ on exactly that axis,
the first keeps the accepted order's read before the first unmount request,
the second reads only after a refusal and is stated as a departure,
and the ranking weighs the departure as a cost of the second.

#### 7. The options were not alternatives

Held.
Opened:
rule `QSP`,
and the third revision's four options,
which differed on three axes at once:
when the read is made,
who ends,
and what carries the ending past the shell's death.
What the page says now:
one decision,
one axis,
two options,
and the third axis is adopted with the project's veto open under rule `QCS`,
which is where a difference of cost and safety with no visible difference belongs.

#### 8. The second option's trigger was wider than its need

Held as a defect of the third revision's text.
What the page says now:
both options read once,
at one point,
over the same holders,
and end what they may end in the same way;
neither re-executes for a holder it may end in place.
The sentence that claimed the second ended holders "on a read that can miss one" is gone:
both use one read,
and both meet a holder that appears after it as a refused unmount.

#### 9. Two ways said the unmount-to-plan window "now contains the endings", against their own steps

Held.
Opened:
the shapes' own ordered steps put the endings before the unmount.
What the page says now:
one reading is stated once and used everywhere:
the window between the unmount and the plan holds the verification,
the registration proof and the plan's write,
at the length it has today,
in both options,
because both end their holders before they ask the unmount that succeeds.

#### 10. Three arms were confounded and several claims outran their output

Held,
and the arms were run again.
Opened:
the probe's `mmap` holders kept the file's descriptor open,
so the arms showed "open or mapped" and not a mapping alone;
the `root-chroot` holder set its working directory to the mount's root after the chroot,
so its arm showed "root and working directory";
four arms had no unheld control line;
and the lazy-detach arm's `/proc/<pid>/cwd` printed `/`,
which is not "no path".
What the page says now:
two arms are added and run,
`mmap-shared-closed` and `root-only`,
each with its control;
controls are added to `stopped`,
`lazy-bind`,
`zfs-lazy-destroy` and `zfs-unmount-force`;
the arms' sentences are rewritten from run 6's own lines;
the lazy-detach sentence now says what was measured,
that the holder's working directory read `/` while its own listing showed the copy's rows;
and the pair of destroy answers is stated as the pair it is,
with no claim that a delay is excluded.
The mapping arm took two passes,
because Python's `mmap.mmap` keeps a duplicate of the descriptor for the mapping's life:
the first pass reported `holder_descriptors_naming_the_file=1`,
the one-arm read kept as evidence shows `fd=4 -> /measure/bind-mmap-closed-check/payload` after `handle.close()`,
and the arm as run calls `mmap(2)` itself and reports `0`.

#### 11. The checker did not support the page's statement that its quotations match

Held.
Opened:
the checker's own pattern needed `START-END`,
so the marker citing one line was never compared,
and the page's statement under "Status" rested on a run that had one mismatch.
What the page says now:
the checker is mended,
`path:LINE` is a compared marker,
a marker with no block after it is a failure rather than a silent skip,
the run prints one line per marker,
and the count is in the evidence README and in this page's evidence section,
from a run at the commit that carries this text.
Also corrected:
two plain citations had gone stale with `main`'s own insertions,
and are now `:4189-4199` and `:4200-4211`.

#### 12. A way that ends an ancestor outside the requester's unit ends the wrapper

Held in substance,
with one detail of the review's own that does not hold.
Opened:
the design says the handler ends processes "only while the very command that asked is still running,
checked by its process identity before every signal and every unmount" (`:223-226` and `:2929-2931`).
So a handler that ended an ancestor of the command would find its caller gone before the next signal,
and its turn would stop with the clone at its slot or at staging and no plan.
The detail that does not hold:
the word the review gives that stop,
`caller-gone`,
is the act's,
filed for "a wrapper that died during the wait"
[read `src/native/worktree_clone_forced_removal/forced_removal_words.rs:81`
and `src/native/worktree_clone_forced_removal/blocker_end.rs:22-23`],
and no handler code reads the caller at all:
`rg -n 'caller' src/native/worktree_clone_mount_handler/*.rs` finds the root-mode caller's refusal
and no process-identity check.
What the page says now:
the way that ends the holders inside the handler states that case,
and the word for it would be new.

#### 13. The shape that refused the removal's own shell ended other holders first

Held.
Opened:
its own steps ended every holder outside the spared set and then refused one inside it,
against the design's rule that no forced removal ends a process before it knows it can finish
with every holder namespace (`:2132-2134`).
What the page says now:
that way is not offered,
because it refuses the case the 2026-11-30 answer was about,
and its order is described with the weighing put before the first signal.

#### 14. The examples could not be typed as written, and showed no output

Held.
Opened:
after a `cd` into a clone,
a relative slot path names a folder under it,
and the wrapper refuses a command that is not at the repository root.
That refusal is quoted below from the invocation this round made,
with the machine's own paths cut to `<root>`;

```text
# git worktree list, run in <root>/doc
{"schemaVersion":1,"sequence":0,"type":"finding","trigger":"pre-forward","policyId":"require-root","severity":"error","code":"require-root/not-at-root","message":"monochromatic-git-policy-cli: not at the root of the git repository. Repo root is <root> but effective cwd is <root>/doc. ... Tip: cd to <root> or pass -C <root> before the subcommand.", ...}
```

and `git -C <root> worktree list` answered the listing from the same shell,
so the `-C` form the refusal recommends works.
What the page says now:
both options' examples give a command that runs from the repository root,
the own-shell example uses the `-C` form typed in a shell standing in the clone,
the other-terminal example ends a `sleep` whose working directory is the clone,
which is the holder the recorded run used,
and the text says plainly which lines are recorded output and which are not written yet.
The third revision's `sudo -u other` example,
which named another account's shell a root job,
is gone.

#### 15. The question could not be answered from its own text

Held.
Opened:
the third revision's question relied on "the sentence quoted at the top of this page",
"listed above",
"shape 5",
"`unmountNonce`",
"a state word",
"the refuse-first build",
and a source file and line.
What the page says now:
the question's context states what a person meets,
in the recorded run's own words,
and every option names its own mechanism,
with no reference to a shape number,
a page position,
or a source line;
the two decided questions are adopted above rather than asked,
so nothing in the question depends on reading further.

### The thirteen minor

#### 16. The holder read's measurement and its subject were wrong

Held.
`process_use_targets_and_answers.rs` matches a directory by path and a file by device and inode [read `:38-52`],
not by mount id,
and its measurement is 313,
360 and 398 ms over 1,000 processes and 54,500 descriptors,
with two seconds as the ceiling chosen at five times the longest walk [read `:23-36`].
The page now states the read as the design's own path-holder read,
which no code makes,
and reports no timing for it.

#### 17. Shape 6's `Retained` claim did not hold

Held.
`unmount_the_pair` retains only when the topmost mount after the clone's call is not the bind
[read `src/native/worktree_clone_unmount/unmount_pair.rs:170-180`],
so a bind left on top passes that check.
The claim is gone.
The way still fails on what was measured:
the dataset stayed busy and `zfs destroy` refused
(run 6,
arm `zfs-lazy-destroy`).

#### 18. Shape 5's third step pointed at shape 4

Held as an inconsistency,
and moot now:
the way is not offered,
and its order is stated as its own,
without borrowing a step from another way.

#### 19. "The one shape whose death states are all recoverable" rested on readers that do not exist

Held.
The page now says a plan written before the unmount "would be recoverable if the readers were built",
and gives the two readers that would be needed.

#### 20. A sentence quoted as a code block inside a numbered paragraph would render as a stray block

Held.
That passage is rebuilt:
the sentence is quoted in a block of its own after a paragraph,
and no numbered item carries a fenced block.

#### 21. The probe script names a page path that does not exist

Held.
The file is kept exactly as run,
and the evidence README names the page it fed and says the name in the script is the page's name at the time,
following rule `WR6`.

#### 22. The evidence README named two passes and not what changed between them

Held.
The README now names every kept pass and what each changed,
and says that runs 2 and 3 were not kept.

#### 23. The context listed a sandbox's own copy among the reasons an unmount refuses

Held.
A holder whose copy is in another mount namespace does not make the account's own unmount refuse;
it is what the act's all-namespace scan handles after the unmount.
The context no longer lists it among the reasons an unmount refuses.

#### 24. "Every option below keeps the steps a removal takes today and moves one thing among them" was false

Held.
The sentence is gone.
Each option lists its whole order,
and says which steps it adds.

#### 25. The third question's ranking reason was build effort

Held,
and moot:
that question is adopted,
and its ranking is gone.

#### 26. The wait between `SIGTERM` and `SIGKILL` was called unvalued

Held in part.
The 2026-11-28 answer names two seconds for a system unit's process
(`:1085-1087`),
and whether that figure governs the account's own endings is a build question this page does not answer.
The page now cites it and does not call the wait unvalued without saying which record names a value.

#### 27. "The account alone does not act" reads as if every ending went through root

Held as an ambiguity,
and answered by reading rather than by changing the record:
the clause is the channel's,
the shipped endings for the account's own processes are the account's own,
and the answered 2026-11-28 text limits the handler to other accounts' tasks and a unit's.
"What the records decide" says which governs.

#### 28. The guest's operating system was not in either output file

Held,
and the answer this page gave it in the fourth revision was wrong:
that answer said the image line was quoted in the evidence README,
and the README holds no image line.
`rg 'Ubuntu'` over that folder prints one line,
which is the earlier gate read's own quotation of this page,
and no kept file holds the create's own output.
That output stood in the fourth revision's scratch folder,
which expires,
so this revision claims no image and no machine type.
What run 6 does hold is the guest's kernel and its pool's versions,
at lines 4 and 9 of the arms' own output.

## The second gate read's findings, each opened at its source

The second read is
`cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-evidence/the-second-gate-read-of-2026-11-30-review.txt`,
kept there whole because the scratch folder it was written in expires.
It is a second pass by a reader of the coordinate session's own vendor,
whose first line says it is a "Second pass (same vendor)" and not an independent review.
It is not an independent review,
and this revision's writer is a model of another vendor than that reader,
which is what the project asks of a design before it goes to the owner.
The read ran nothing:
every claim of its draft about order,
about what stands when a process dies,
and about what a second run finds was read or reasoned.
This revision opened each statement of that draft at the files its `Backing:` lines name,
on this branch,
and each finding below says what stands after that check.
The question's own text is the read's draft,
corrected statement by statement,
and the list of those corrections is the report of this revision's round.

The read's verdict was "ask with these changes":
three findings that blocked asking,
twelve to fix before asking,
and six minor.
Its numbers are the read's own,
and the section "The gate read's findings" answers the earlier read's numbers,
which are a different list.

### The three that blocked asking

#### 1. The command that hands the removal on does not exit 0

Held,
and the build is not this round's to mend.
Opened:
`the_answer_of_a_stop` maps that stop to `REFUSED_EXIT_CODE` [read
`src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:250-267`,
whose doc comment at `:238-243` gives the reason,
and `src/native/subvolume/subvolume_command.rs:80`,
where that code is 1].
A test asserts it [read `removal_command_path_tests.rs:163-171`].
The sentence the child's act prints still says status 0
[read `src/native/worktree_clone_forced_removal/the_childs_act.rs:171-173`,
asserted by two tests at `the_childs_act_tests.rs:178` and `removal_completion_forced_arm_tests.rs:441`].
What the page says now:
"What the build tells a person about a handed-on removal" states both,
with the files and lines,
and says the disagreement is the build's and that another round mends the sentence.
The question says status 1,
which is what the code answers,
and it quotes the sentence's wording as the sentence to mend rather than as the status a person gets.

#### 2. Nothing tells a person how a removal handed on before any plan came out

Held,
and the build is not this round's to mend.
Opened:
the reader starts from the slot's destruction plan,
matches the receipt against the plan's own unmount nonce and clone identity,
prints only for an act whose outcome is not `done`,
and prints nothing for a slot whose record or plan does not read
[read `src/native/worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs:1-31` and `:279-301`].
The act answers under the plan's nonce for the same reason [read
`src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:126-142`].
No production code reads the child's progress file:
`ProgressFile::live` has one call in `src/native/` and it is at `the_childs_act.rs:97`.
What the page says now:
"What the build tells a person about a handed-on removal" states each of those facts,
the question's section "Who is ended where" says a failure before a plan would be told to nobody,
and "What an answer unlocks" lists the reader that would tell it,
keyed on something other than the plan.
The question no longer promises that the next command prints a receipt's line.

#### 3. The rule for which holders go to the new process is not the build's

Held,
and the build is not this round's to mend.
Opened:
the act detaches when a holder is protected or spared as the requester's unit [read
`src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:198-203`],
the protected set is the command,
its session leader and every ancestor [read
`src/native/worktree_clone_forced_removal/the_weighing_the_act_makes.rs:448-462`],
and the unit half is any task in the command's unit or in its own control group [read
`src/native/worktree_clone_forced_removal/the_never_end_set.rs:176-183` and `:285-339`].
Everything above the unit,
the manager and the machine's first process are refused in both arms [read
`src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:81-107`
and `the_never_end_set.rs:288-362`].
`CLAUDE.md:105` says every session's Bash commands share one control group,
and `:117` says which commands leave it.
What the page says now:
"The three pieces every option reuses" states the real trigger and the refusals,
the question's section "Who is ended where" states them for the person who decides,
and the sentence that called a shell in another terminal a holder ended in place is gone.
The read's own reasoning,
that a leftover shell of another agent session therefore goes to the new process on this workstation,
is kept as reasoned and marked as no run.

### The twelve to fix before asking

#### 4. A's endings are not shown to follow every refusal

Held.
Opened:
the act's every-namespace scan runs after the plan [read
`src/native/worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs:79-81`],
and under A the account's own endings come before it.
What the page says now:
the session adopted the placement the read asked for,
which is that no process is ended until every refusal the removal can make from reads has been made,
in both options,
and it is stated in the question's veto-open list and in "The holder is ended before the plan".
The ranking's first reason now claims only that A reads before any mount changes,
which is the accepted design's order [read
`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2132-2134`].

#### 5. "Nothing moved and nothing ended" before the read leaves out a deleted lock

Held,
and adopted as the read asked.
Opened:
at two forces the preparation deletes a lock a person put on the worktree,
before the unmount and before any plan [read
`src/native/worktree_clone_removal_proof_and_plan/removal_entry.rs:443-461` and
`the_lock_a_removal_refuses.rs:113-131`].
The resumed path does the same [read `removal_resume.rs:282-291`].
What the page says now:
the session adopted the read's placement for both options,
which is that the read sits before that deletion,
and the question states it in the veto-open list,
in A's order,
in A's death states,
and in B's "What it gives up",
where B cannot carry it because its read waits for an unmount the lock is answered before.

#### 6. "No request stands on the clone while holders are ended" holds only on a clean slot

Held.
Opened:
a sweep sends an `unmount` intent straight to the turn,
and that turn leaves the intent as it is.
The code and the turn's own documentation say so
[read `src/native/worktree_clone_mount_handler/sweep_one_clone.rs:211-215`,
and `sweep_unmount_under_the_claim.rs:58-92`],
and no receipt is read before the act [run:
the `rg --count-matches 'receipts\.'` over the turn's four files printed nothing].
A clone's own request after an attach is `mount` [read `sweep_one_clone.rs:45-51`].
What the page says now:
the question's two options write a `mount` request under a fresh nonce before their first signal,
the wording "no request stands" is gone in favour of "no `unmount` request of theirs stands while a holder they end still runs",
and the death states say what a sweep meets in each window.
The refused request an earlier killed run left is named as the one window A closes before its first signal.

#### 7. What the build does that the question's text does not give the new process

Held on all three parts,
and the page answers each.
7a:
the build's child takes the claim over before it tells its parent anything,
and the parent reads that line and never waits for permission [read
`src/native/worktree_clone_forced_removal/the_detached_child.rs:303-322` and `:386-401`].
What the page says now:
the question says the command waits for the new program's first line before it exits,
so no gap stands in which the claim names a gone process,
and "What this page chose" records that choice with the way not taken.
7b:
the build hands its child the session leader and the ancestors by number and start time [read
`src/native/worktree_clone_forced_removal/the_childs_act.rs:83-89` with `the_detached_child.rs:47-52`].
What the page says now:
the question says the command hands the same recorded ancestry to the new program,
and that whether a freshly started program ends the same set is shown by nothing,
because no such program exists.
7c:
the wrapper never changes its own directory,
and the crate's only such change is the child's [read
`src/native/worktree_clone_forced_removal/the_detached_child.rs:361-377`].
What the page says now:
the trigger in the question names the command itself,
and "Who is ended where" says a command typed inside the clone inherits that directory,
which is B's certain case.

#### 8. The resumed path has its own unmount

Held,
and adopted as the read asked.
Opened:
`adopt_the_removal` makes its own staging folder and unmount request for a standing plan,
and requires a live intent [read
`src/native/worktree_clone_removal_proof_and_plan/removal_resume.rs:308-315` and `:385-409`].
What the page says now:
both options place the read at both unmount sites,
which the question's veto-open list states,
and the question's "What an answer unlocks" lists it among the pieces either option needs.

#### 9. Option B's text leaves out what its second request needs

Made in part.
9a held:
the handler opens the staging folder without crossing a mount and refuses a folder that holds any entry [read
`src/native/worktree_clone_unmount/unmount_turn.rs:106-118` and `unmount_record.rs:105-112`],
it unbinds the bind only when it is the topmost mount [read `unmount_pair.rs:216-232`],
and the receipt says `bind-gone` or `bind-present` [read
`src/native/worktree_clone_mount_handler/sweep_unmount_answers.rs:169-175`].
Whether the handler's second turn accepts what the first left is shown by nothing,
and the question says so.
The recorded run's kept-folder line is in the question's context as part of the quoted output.
9b held as a fact and is answered by design:
a second rollback word reaches today's cancellation,
whose first line names a holder in another session
[read `removal_self_cancelling_step.rs:149-163` and `the_cancelled_removal.rs:103-105`].
What the page says now:
the question states that fact and says a sentence of B's own is reached only where the second answer is another
step's refusal;
and B's death states leave the refused request standing after a second refusal for exactly as long as today's
cancellation does,
which "What this page chose" records as a choice with its cost.

#### 10. Ranking reason 3 overstated B's hazard

Held,
and the reason is rewritten.
The window between a rollback and the `mount` write is today's window,
nothing has been ended in it,
and a sweep that acts there meets the same holder unless it left on its own;
B passes through that window on every removal that has a holder,
and A only where an earlier run was killed over one,
which is what the ranking now says.
The read's own sentence,
that the difference is that B passes through it on every busy removal,
is the reason's new form.

#### 11. The question is not in plain words

Held.
What the page says now:
the question explains the claim,
a request,
the nonce,
the receipt,
the staging folder,
a sweep and the destruction plan in a list of its own,
and it names no shape number,
no page position and no source line in a way an answer depends on.

#### 12. The examples

Made in part,
and each part is answered.
(a) held:
a `cd` in terminal one leaves that shell in the clone too,
so the example is `( cd .claude/worktrees/one && exec sleep 600 )`,
and the recorded run's holder took that shape.
The arms' command block stands at `package/git-policy/cli/e2e/README.md:3436-3447`,
arm `7a`'s own row at `:3445`,
and both were read for this revision.

(b) held:
the question says what a person sees when the two terminals share a unit,
and that the page cannot know whether they do.
(c) held:
the question says no line is written yet for an ending before the plan,
and quotes the form the build uses after the plan.
(d) held:
the question says the own-shell case prints today's cancellation and that this case was not run.
The examples' commands now run from the checkout's root,
and the own-shell case uses `-C`.

#### 13. Attributions and scope

Made in part.
13a held:
neither the 2026-11-22 answer nor the 2026-11-28 one carries the word "later",
which stands in the 2026-11-30 answer about the design's own refusals [read
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4194-4197`].
What the page says now:
"What the records decide" says the word is the page's adoption and not the cited answers',
and the question lists that adoption with the veto open.
13b held:
the 2026-11-22 question was about another account's process or a unit's task [read
`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:29-37`],
the accepted design says the channel meets every kind [read
`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1613-1641`],
and the ending of same-account holders rests on the 2026-11-28 "Detach first" text and the 2026-11-30 answer.
What the page says now:
the question lists the same-account ending as a reading the owner can veto.
13c held:
roots,
thread working directories and bound sockets come from the design's kind (e) and its matcher [read
`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1468-1474`].
What the page says now:
the question says those three are the design's and not the owner's four words.

#### 14. A's cost has no size

Made in part.
The read's figures are in the question's "What it gives up" as context,
with the repository's own walk's measurement and its file and lines [read
`src/native/process/process_use_targets_and_answers.rs:23-36`],
and the gate read's own 0.045 s single pass named as one pass with no control arm.
What the page no longer does:
it no longer reports that pass from the reader's scratch folder,
which expires,
and it says in one clause that the read this option makes is unmeasured and reads mapped files and thread
directories as well.

#### 15. "Today" is a recorded run of an earlier build

Held.
What the page says now:
"What a person meets today" says the run is of `012c437ae4`,
names the `git diff --stat` over the eleven files that build that cancellation and that unmount answer,
and says the step from that comparison to today's output is an inference and not a run at this tree.
The question repeats that in one sentence.

### The six minor

#### 16. The handler-turn counts differ without a stated baseline

Held.
What the page says now:
the question names the baseline in the same sentence,
which is one turn for a clone nothing holds and two for a clone a holder blocks today,
and says B's second request makes three.
The ways' two sentences carry that baseline as well,
and neither gives a bare count.

#### 17. The guest image line is in no kept file

Held,
and the page's own answer to the earlier read's finding 28 was wrong.
What the page says now:
"What the kernel and the pool do" claims no image and no machine type,
and says the create line is in no kept file,
and the earlier list's finding 28 says the same.
The evidence README is unchanged and holds no image line.

#### 18. "Every arm now prints an unheld control on the same mount"

Held.
What the page says now:
"What the kernel and the pool do" says every arm that carries a mount prints such a control,
and that the three `sighup` arms carry no mount and name the default-mode arm as their control instead.

#### 19. A way not designed for the new process

Not made as a change to the question,
and named where it belongs.
The build already reads whether the manager started the command [read
`src/native/worktree_clone_forced_removal/the_unit_a_two_force_removal_reads.rs:66` and `:149`,
with `the_act_the_removal_asks_for.rs:153-157`],
so a new program started as a unit of its own is a third way.
What the page says now:
"What this page chose" names it as a way not taken with its cost,
and the question asks nothing about it.

#### 20. "A, then B's steps on a late refusal" is reachable and not designed

Not made,
and said where it matters.
A late holder gets today's cancellation in both options,
so the shape is not a different answer for the owner to give.
What the page says now:
nothing offers it,
and "What this page chose" says so with its reason.

#### 21. The page does not mark which sentences are reads and which are inferences

Held in part.
What the page says now:
the question marks its reasoned sentences as reasoned and its unrun cases as not run,
the death states say which of the two each rests on,
and "What this page did not verify" says what was run and what was read.

## What the kernel and the pool do

Each claim below is one arm of one script,
`the-probe-script-with-the-isolated-arms.py`,
run as root in a guest rented for this round.
Its whole output is `the-arms-in-the-guest-run-6.txt`.
Every arm that carries a mount prints an unheld control on that mount before it starts its holder,
and every arm that ends a holder shows the same mount unmounting after it.
The three `sighup` arms carry no mount.
Each names the default-mode arm as its control in its own `control=` line.
[read run 6,
lines 148 to 161,
which is those three arms].



The guest:
kernel `7.0.0-28-generic`,
OpenZFS `zfs-2.4.1-1ubuntu5.1` with `zfs-kmod-2.4.1-1ubuntu5` [read run 6,
lines 1 to 12],
installed from the distribution's own packages in the guest,
a 2 GiB file-backed pool `zkpool` at `/zkpool.img` inside the guest,
and its dataset `zkpool/clone` at `/slot`.
The round's own create line and the machine's type are in no kept file,
so this page claims neither.
Nothing here touched a pool of any host,
and no ZFS command ran on this workstation.

### A plain unmount refuses while a holder stands

Each arm makes a bind mount,
shows the same call unmounting it with no holder,
starts one holder that reaches the mount through the mount itself,
and asks for the unmount.

- A working directory inside the mount:
  `umount2` answers 16,
  and after the holder is ended the same call answers 0
  (run 6,
  arm `cwd`).
- An open file read through the mount:
  16,
  then 0 (arm `open`).
- A file opened and then unlinked through the mount:
  16,
  then 0.
  The path no longer names the file,
  and the holder still holds the mount (arm `open-unlinked`).
- A `MAP_SHARED` mapping of a file in the mount,
  with the file held open as well:
  16,
  then 0 (arms `mmap-shared` and `mmap-private`).
- A `MAP_SHARED` mapping of a file of the mount whose descriptor the holder closed:
  16,
  then 0.
  The holder kept no descriptor naming the mount
  (`holder_descriptors_naming_the_file=0`);
  its map line
  (`holder_map_line_naming_the_file`) named `/measure/bind-mmap-closed/payload` as a shared,
  writable mapping;
  and it read the file's first bytes through the mapping
  (`the_bytes_the_holder_read_through_the_mapping='payload '`).
  This is the arm the gate read found missing (arm `mmap-shared-closed`).
- A running executable whose file was reached through the mount
  (`/proc/<pid>/exe` reads the mount's path):
  16,
  then 0 (arm `exe`).
- A process whose root is the mount and whose working directory is outside it:
  16,
  then 0.
  The holder's root read `/measure/bind-root-only`,
  its working directory read `/measure/outside-root-only`,
  and it held no descriptor naming the mount
  (`holder_root`,
  `holder_cwd`,
  `holder_descriptors_naming_the_clone=0`).
  This is the second arm the gate read found missing (arm `root-only`).
- A process whose root is the mount and whose working directory is its root,
  which the fourth pass had and whose control it lacked:
  16,
  then 0 (arm `root-chroot`).

### What a signal leaves behind

- A holder stopped with `SIGSTOP` still refuses the unmount (16),
  so a count that stops a job rather than ending it frees nothing,
  and the same mount unmounted before the holder started and after it was ended
  (arm `stopped`,
  `control_unmount_errno=0` and `unmount_after_SIGCONT_and_end_errno=0`).
- A holder killed with `SIGKILL` and never reaped,
  whose parent stayed alive so that `/proc/<pid>/stat` read `Z`,
  no longer holds the mount:
  the unmount answered 0 while the zombie stood.
  The wrapper therefore need not wait for its own children to be reaped before the unmount,
  and the reference a working-directory holder keeps goes at exit rather than at reaping
  (arm `zombie`).
  No arm shows the same for an open file or a mapping.

### An unmount that detaches ends nothing and releases nothing

Over a bind mount,
with the working-directory holder standing:
a plain unmount answered 16,
`umount2(MNT_DETACH)` answered 0,
the row left `/proc/self/mountinfo`,
a fresh path lookup at the point named the now-empty underlying folder,
and a new mount at the same point was accepted and unmounted again.
The detached copy lived on in the holder,
whose own working directory still listed the copy's own rows
(`the_holder_reads_through_its_cwd_after_lazy=cwd=/ rows=['payload', 'sleep']`),
so `/proc/<pid>/cwd` printed `/` and not the copy's path,
which is a place the holder is not.
The fourth pass said that path "no longer printed a path";
it printed `/`
(arm `lazy-bind`).

Over the clone's own dataset mount at `/slot`,
with the same holder:
a plain unmount answered 16,
the detach answered 0,
the row left `mountinfo`,
`zfs list -H -o name,mounted,mountpoint` then read `zkpool/clone no /slot`,
and `zfs destroy` refused:

```text
# the-arms-in-the-guest-run-6.txt, arm zfs-lazy-destroy
cannot destroy 'zkpool/clone': dataset is busy
```

With no holder at all,
the same destroy answered 0
(the arm `zfs-control-destroy`,
which is the control that can show the opposite).
After the holder was ended,
the destroy answered 0 on its first attempt
(`destroy_after_the_end_succeeded_on_attempt=1`).
That pair shows the refusal was the holder's claim and not the pool's state;
it does not exclude a delay,
because the held destroy was asked once and no arm asked it twice.

The pool also allowed the dataset to be mounted again while the detached copy was held
(`zfs mount` answered 0 and a new row appeared at `/slot`),
so the state a lazy detach leaves is one dataset with a mount the namespace no longer lists and a second one it does,
and neither the pool's own `mounted` column nor the mount table names the first.

### The clone's own dataset mount under a holder

With a working-directory holder inside `/slot`:
`zfs unmount zkpool/clone` answered 1 with `cannot unmount '/slot': pool or dataset is busy`,
`umount /slot` answered 16,
and after the holder was ended `zfs unmount` answered 0.
With no holder the same `zfs unmount` answered 0 (arm `zfs-plain`).
The dataset's own mount behaves exactly as the bind does,
which is what lets the options be designed over the staging bind.

`zfs unmount -f` is no way past a holder:
on an unheld dataset the same call answered 0,
which is the positive control the fourth pass lacked;
with the holder standing it answered 1 with the same message,
the mount table still carried the mount,
`zfs list` still read `mounted=yes`,
and the destroy that followed answered 1 with `cannot unmount '/slot': pool or dataset is busy`
(arm `zfs-unmount-force`,
`control_zfs_unmount_force_status=0`).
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
  it wrote nothing (`child_wrote=False`,
  `child_survived=False`),
  which is the terminal hang-up reaching the foreground group.
- The child that ignored `SIGHUP` wrote its file and survived.
- The child that called `setsid` itself wrote its file and survived.

The default mode is that arm's control,
and each of the three arms names it.
So a wrapper that must end the shell that holds the clone is dead at that moment unless it is
neither in that session nor reachable by the hang-up,
and the parent of that child cannot wait to print the outcome:
by the time the shell dies the terminal is gone.

### What these arms do not show

- They do not show the wrapper,
  the handler or the pool's clone hot path:
  every mount is a bind over the guest's own file system or the pool's own dataset,
  and the clone's real dataset has a snapshot lineage and a `zfs clone` parent that none of these mounts has.
- They do not show two accounts,
  a system unit,
  a user namespace or a locked copy.
- They do not show a second unmount request after a refused one,
  which is the handler's turn machinery and not the kernel's.
- They do not show a sweep acting on a standing intent.
- They do not size any wait:
  no timing is reported here,
  because none was measured against a control arm.

## The ground both options start from

A removal's steps,
by source,
with what each leaves where:

1.  The claim on the slot (`removal_slot_claim.rs`),
    a file under the wrapper's record folder,
    taken before the removal's first read and held to its last step.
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

The plan's own reader decides whether a standing plan can be resumed.
A plan is adopted only while the clone's `unmount` property names a request [read `removal_resume.rs:385-409`],
and a plan with no live intent is refused with the sentence at `removal_stop_sentences.rs:262-266`:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:262-262 -->
```text
                "a destruction plan stands for `{clone}`, and the clone's own `unmount` property names no request this run may go on from, so nothing proves the unmount the plan claims. Nothing was destroyed. Ways forward: run `git worktree add` at the slot again if the worktree must come back, or read the plan's file in the wrapper's plan folder; a removal never removes the property a person wrote."
```

A slot whose claim a live process holds is refused with the sentence at `removal_stop_sentences.rs:88-91`,
which says that a claim whose process has gone is taken over by the next command.

Each death point below is stated twice:
what stands in the account's own records,
which is four things and no more,
the slot's claim file,
the clone's `unmount` or `mount` property,
the handler's receipt for the request's nonce,
and the plan if one was written;
and what stands in memory.
Memory holds only the two process numbers a descendant needs,
the claim's owner and the caller's recorded identity,
which the new process writes into the claim it takes over and into the property it writes.
The build's child takes the claim over before it says which session it started,
and its command reads that line before it returns,
so no window stands in which the claim names a process that has gone
[read `src/native/worktree_clone_forced_removal/the_detached_child.rs:303-322` and `:386-401`].
A kill inside that window still leaves a claim naming a gone process,
and the next command takes it over under the claim's own rule,
which is the state no loss follows from.
Nothing else is held in memory that a death could lose:
the removal's decisions are all made from the records it rereads under the claim.

Two states follow,
and both options are judged by which of them they can leave:

One state is a plan with no unmount:
a plan written before the unmount names an unmount that never happened,
which no reader accepts today,
and which is why the plan's first write stays after the proof.
The other is an unmount with no plan:
the next run's entry proves the slot and finds no clone there,
no plan stands to resume,
and the way back is to mount the clone at its slot again,
which no sentence says.
A sweep acting on a standing `unmount` request is how a removal can leave it.
A third state is harmless:
a claim whose process has gone,
which the next run takes over by the claim's own rule,
and which is the one death state the route already handles with a sentence.

## The ways that were weighed

Six ways were weighed.
Two are offered as the question's options and are described in full there.
Four are not offered,
each for a reason a record or a measurement gives.

### Read before the first unmount request (offered first)

Its order,
its death states,
what a second run finds and what the person sees are under "Option A" in the question.
What it delivers:
the shape of the accepted design's read-first order for the namespace this read covers,
the handler turns today's removal makes,
a clone that never moves while a holder stands,
and no `unmount` request standing while holders are ended.
What it costs:
a holder read this build does not have,
made on every two-force removal,
including one that nothing holds.

### Read after the first refusal (offered second)

Its order and states are under "Option B" in the question.
What it delivers:
no read and no new refusal point for a removal nothing holds,
and the kernel's own refusal as the proof that a holder is there.
What it costs:
a departure from the accepted design's read-first order,
the clone moved out and back on every removal that has a holder,
three handler turns where today's blocked removal makes two and a removal nothing holds makes one,
and a first `unmount` request that must be replaced before the first signal,
because a sweep would otherwise act on it.

### End the holders inside the handler's own turn (decided, a later stage)

The unmount request already carries the force word and the caller word as clone properties
[read `src/native/worktree_clone_forced_removal/forced_removal_words.rs:32` and `:44`].
This way spends that channel on the holders the account cannot read.

Its order:
the wrapper writes the caller and force properties and the intent and waits;
the handler verifies the slot and the claim;
before the bind it runs the design's path-holder read over the caller's namespace;
it weighs every holder against the never-end set
(`the_never_end_set.rs:14-18`,
the requester's own unit) and refuses `caller-protected-holds` before the bind when one is in it;
every other holder is pinned,
asked with `SIGTERM`,
waited for,
and killed with `SIGKILL`;
the turn then binds,
moves,
proves and unmounts as it does today;
the receipt answers `done` and the wrapper writes the plan and asks the act.

Where it can die:
before the read,
nothing moved and nothing ended;
between the read and the first signal,
nothing moved and nothing ended;
between the first signal and the unmount,
the ended jobs are gone for good,
the clone is at its slot,
no plan stands,
the intent stands,
and a second run is a fresh removal whose unmount succeeds because the holder is gone;
between the move and the unmount,
on a retained answer,
the clone stands at the staging point with no plan,
which is the state today's route reaches when a call that is not `EBUSY` refuses after the move;
after the unmount and before the plan,
today's window.
A holder that is an ancestor of the command is a case of its own:
the design ends processes only while the calling command runs,
checked before every signal and every unmount
(`:223-226` and `:2929-2931`),
so ending that ancestor ends the command,
and the turn then stops with the clone at its slot or at staging and no plan.
No handler code reads the caller today,
so the word for that stop would be new.

What the person sees:
a shell of another terminal,
or a build job that changed into the clone,
is ended and the removal finishes,
and the receipt and the report name the holder by namespace and task;
a shell of the removal's own unit,
or an ancestor inside it,
is refused before the bind with nothing moved and nothing ended.
What cannot be undone:
the ended jobs and their unsaved work,
and a read in root that ended another account's process,
which no cancellation restores.
What it costs:
a read in root,
which the design's matcher describes and no release code makes,
the largest single piece of any way here.
Why it is not offered:
it is the second adopted answer's later stage,
not an alternative to when the read is made,
and the 2026-11-30 answer keeps an ending in the calling account's own process as the way that exists today.

### Move the plan's first write before the unmount (decided against)

Its order would be:
claim,
proof,
staging folder,
the plan's first write naming the request about to be made
and a new state word saying the unmount is asked and not proved,
the child that ends the holder,
the unmount,
the rewrite with the mount's identity,
then the act and the destroys.
Where it can die:
between the plan's write and the unmount,
a plan stands with the clone still at its slot,
which would be recoverable if the readers were built,
because a plan's presence is what makes the next run resume;
after the unmount and before the rewrite,
a plan stands and the clone is unmounted,
which the next run would read with the intent.
What the person sees:
as the offered options,
with one more line in the plan.
What cannot be undone:
the plan's own claim becomes a promise rather than a record.
Why it is not offered:
the accepted plan design's own words refuse it,
and the owner's answer of 2026-11-30 ends the holder before the plan,
so offering it would ask the project to take back part of an answer given the same day.
The readers it needs,
a resume that adopts a plan whose unmount is asked and unproved,
and a cancel,
a settle and a `doctor` that accept the new state,
are not built.

### Detach the copy and end nothing (disqualified by the pool)

Its order:
the unmount call becomes `umount2(..., MNT_DETACH)`,
and the removal would write the plan over a clone that a holder still holds.
What it meets:
measured,
the dataset's copy stays held by the holder,
`zfs destroy` refuses `dataset is busy`,
the removal's own head destroy would meet the same refusal,
the clone's path stops naming the clone while the clone still exists,
and the accepted design forbids it outright:
its step list unmounts the pair without force and without lazy detach (`:1726-1729`).
Its list of what it does not cover names any force or lazy unmount of a staged mount (`:4740`).
What a second run finds:
a plan standing,
the slot empty,
and the clone neither mounted nor destroyed,
which no reader settles.
Why it is not offered:
it ends nothing and finishes nothing,
which is why the two-forces design ranked its option D below the one that ends what holds the clone
(`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2075-2076`).

### End the other terminals' holders and refuse the removal's own shell (decided against)

Its order:
claim,
proof,
the account's read,
each holder outside the spared set ended in place,
a holder inside it refusing,
then the unmount,
the plan and the act.
Weighed against the design's rule,
the weighing must come before the first signal,
so the refusal for the removal's own shell would have to come before any other holder was ended.
What the person sees:
a shell of another terminal ended and the removal finished with its output and exit status;
the removal's own shell refused,
with a sentence naming that shell and the two ways out.
What cannot be undone:
the ended jobs.
Why it is not offered:
it refuses exactly the case the 2026-11-30 answer was given to end,
and leaves the person a second command to run.

### The ways side by side, in one sentence each

- Reading before the first unmount ends the holder before the clone moves,
  in the handler turns today's removal makes,
  and pays a read on every two-force removal.
- Reading after the first refusal ends the holder after the clone has moved out and back,
  in three handler turns where today's removal makes one or two,
  and pays nothing for a removal nothing holds.
- Ending inside the handler's turn is the decided later stage for the holders the account cannot read,
  and needs a read in root that no code makes.
- Moving the plan first is decided against,
  and needs readers that do not exist.
- Detaching the copy is disqualified by the pool.
- Ending the other terminals' holders and refusing the removal's own shell refuses the case the answer was about.

## The refusals both options still make

The sentences below are this page's proposals where they are new,
and the build's own where they are not;
each is marked where it stands.

### A holder the read proves and no count may end

The command itself,
its session leader and every ancestor are spared,
so a removal run from a shell standing in the clone cannot end that shell in place.
Both options end it from the new pre-plan child instead,
so this is a refusal only when that child cannot be made:

```text
two forces were given, and a holder is this command's own session leader or an ancestor of it, and this removal could not start the process that would end it (`<the step's word>`): nothing was ended, the clone stands at its slot, and no destruction plan was written. Ways forward: end that shell or job yourself, or run the removal from a terminal that does not stand in the clone, and run it again.
```

That sentence is new;
the build's own line for a child it could not start says what the act's child says
(`the_refusal_sentences.rs`).

### A holder the read cannot name

On the first option,
the unmount refuses and the removal cancels itself with the recorded sentence and the ways forward
(the run quoted above).
On the second,
the read is the one made after the refusal,
so the same sentence follows a second refusal.
Both are the build's own words.

### A read of the holder's own records the account may not make

Refused before any signal,
on both options:

```text
the process records of `<the read's subject>` could not be read (`<the errno's own words>`), so what holds the clone could not be proved and nothing was ended. The clone stands at its slot. Ways forward: run this removal as the account that owns the process, or release what holds the clone, and run it again.
```

That sentence is new.

### A second unmount refused after the endings

On the second option only,
refused with the clone back at its slot:

```text
the holders this removal ended are gone, and the unmount of `<slot>` was refused again (`<the step and errno>`), so the clone stands at its slot again and nothing was destroyed. Ways forward: read `<the receipt's path>` for what the handler's turn answered, then run the removal again.
```

That sentence is new.

### The detach's own refusals

Unchanged from the act today:
a claim the child could not take,
a child that could not record itself as the requester,
and a manager's child whose control-group line names no unit.
Their sentences are the act's own
(`the_refusal_sentences.rs`),
and neither option changes them.

### A plan that could not be written after the unmount

Unchanged:
the clone is unmounted,
no plan stands,
and the sentence names the plan's file and says the clone stands where the step left it
(`RemovalStop::PlanUnreadable`).
No reader recovers from that state,
and it is the one state both options share with today's build.

## The question for the project

Answered at 2026-12-01T04:05:14-05:00:
the owner chose Option A,
the read before the first unmount.
The answer and what it leaves open are in the decision record
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
its section on when a two-force removal looks for the processes that stop the clone's own unmount).
The rest of this section stands as it was asked.

### The context a person needs

`git worktree remove --force --force <slot>` removes a worktree whose files live on their own ZFS clone,
mounted at the slot.
A process whose working directory,
open file,
running program,
mapped file or root lies inside the clone makes the kernel refuse to unmount it,
which a guest measured for each of those shapes,
with `EBUSY` while the holder stood and `0` once it was ended
("What the kernel and the pool do").
So a shell standing in the clone,
or a build job that changed into it,
stops the clone leaving its slot.

Today the removal ends nothing in that case.
It cancels itself,
puts the clone back at its slot,
and ends with status 1.
[read `src/native/worktree_clone_removal_cancel/the_cancelled_removal.rs:51` and `:279-281`,
where `pub const CANCELLED_BY_ITSELF: i32 = 1;` stands].
The recorded run quoted under "What a person meets today" is that case,
typed in a guest against a clone a `sleep` held,
and the sentences it printed are the ones a person meets today.
That run is of the code at commit `012c437ae4`,
and every source file that builds that cancellation and that unmount answer is unchanged between that commit and this
branch's tree,
which the `git diff --stat` under "What a person meets today" shows.
That the recorded output is this tree's is an inference from that comparison and not a run at this tree.

These are the words the rest of the question needs:

- The **claim** is a file the wrapper writes under the slot's records,
  so that a second removal of the same slot stops rather than interleaving with the first.
- A **request** is a short property the wrapper writes on the clone itself:
  an `unmount` request asks the installed root handler to move the clone off its slot and unmount it there,
  and a `mount` request asks that handler to attach the clone at its slot.
- A **nonce** is the number the wrapper puts into a request,
  so that an answer can be matched to the request that asked.
- A **receipt** is the handler's answer to one request,
  filed in a folder of the account's own,
  and it names the nonce it answers,
  where the clone stood,
  and whether the act finished,
  which the word `done` says,
  or stopped short.
- The **staging folder** is the empty folder in the account's cache that the handler binds and moves the clone onto,
  so that the clone is not unmounted while it sits at its slot.
- A **sweep** is one pass of the installed root handler over the clones of the one parent dataset it is pinned to:
  it reads each clone's request and answers it,
  and nothing a person types starts one.
- The **destruction plan** is the record the wrapper writes after the unmount,
  naming what was unmounted and what is still to be destroyed.

### What you already decided

Your answer "End it before the plan" of 2026-11-30 decides that two forces end the process that holds the clone,
before the destruction plan is written,
so that the unmount can succeed,
and that how the removal gets there comes back to you.
It chose the half of the earlier answer of 2026-11-28 that gives way,
and its own words are these:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4204-4211 -->
```text
  "End it before the plan (Recommended)".
  The removal ends a process that holds the clone through its working directory,
  an open file,
  its executable or a mapped file,
  so that the unmount can succeed.
  The yes decides only that the words "after writing the destruction plan" do not hold for this holder;
  how the removal gets there is a design still owed,
  and it comes back to the owner.
```

Your answer "Refuse first" of the same day decides that before the removal asks for the unmount it makes the refusals
it can make from reads,
and stops with the worktree still mounted,
no plan and no process ended:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4189-4199 -->
```text
- Whether a two-force removal makes its refusals before the clone leaves its slot:
  "Refuse first (Recommended)".
  Before the removal asks for the unmount it makes the refusals it can make from reads,
  and stops with the worktree still mounted,
  no plan and no process ended.
  Now those are the refusals the act already makes after the plan;
  later,
  when a read by the root handler exists,
  the design's own.
  The endings stay after the plan,
  in the child.
```

Those last two lines say the endings stay after the plan,
which is the half the other answer of the same day gives way for the holder whose unmount refuses.
The record says that later answer decides only that the words "after writing the destruction plan" do not hold for this
holder,
and this question is about that holder alone.

The plan's first write stays after the unmount and the proof,
accepted on 2026-11-23.
[read `doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:1361-1365`,
and its acceptance at `doc/decision/cli-git-zfs-removal-side-records-and-the-adds-record-accepted.md:6-9` and `:30-33`].

A process of another account that holds the clone is ended through the installed root handler,
with `SIGTERM`,
a wait and `SIGKILL`.
[read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:30-37`,
and `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1103-1105`,
which names those three signals for it].

### What the session adopted, with your veto open

These are the session's adoptions,
taken under the standing word that lets the session choose non-destructive options itself,
and each stays open to your veto.
They are recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
in its section "Points of the unmount question's draft taken by the session,
with the owner's veto open".
Nothing here is built.

- No process is ended until every refusal the removal can make from reads has been made,
  in both options.
  That is what makes your "no process ended" hold for the endings this page designs as well as for the refusals the build
  already makes.
- The read of this account's holders sits before the deletion of a lock a person put on the worktree,
  so a refusal at the read leaves that lock where it is.
  The build deletes that lock at two forces,
  and the deletion cannot be undone.
  [read `src/native/worktree_clone_removal_proof_and_plan/removal_entry.rs:443-461`,
  and `the_lock_a_removal_refuses.rs:113-131`,
  where that deletion at two forces stands].
- The read sits at both places the removal asks for an unmount:
  a fresh removal,
  which asks at `removal_entry_unmount_and_plan.rs:147-154`,
  and one that resumes over a plan an earlier run left,
  which asks at `removal_resume.rs:308-315`,
  where a shell standing in the clone refuses that unmount the same way.
- The process that carries the removal past its own shell's death is the wrapper started again as a new program,
  and not a fork of the removal,
  because the build's own note says a forked child may call only a few functions until it starts a new program
  [read `src/native/worktree_clone_forced_removal/the_detached_child.rs:53-61`].

One reading here is the page's and not a record's,
and your veto covers it too:
same-account holders are ended by the account's own process and not by root.
Your 2026-11-28 answer has the removal's own child make the act
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1059-1072`),
and the accepted design's sentence "the account alone does not act"
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1613-1621`)
is read here as that channel's rule for other accounts,
which "The root handler ends the holders only it can read" states.

The read's own list of what holds a clone is wider than your answer's four words.
The design's path holder is a task whose working directory,
open file,
running executable,
mapped file,
root,
thread working directory or bound unix socket lies inside the clone,
and the roots,
thread working directories and sockets are the design's and not yours
[read `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1468-1474` against
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4205-4208`,
which names four kinds and no root].

### Who is ended where, and what the person sees

A process that ends the shell it was started from dies with that shell unless it has left that shell's session.
A guest measured that:
when a session leader was killed,
a child that ignored the hang-up and a child that started its own session survived,
and a child that did neither did not
(run 6,
arms `sighup-default`,
`sighup-ignore` and `sighup-own-session`,
which carry no mount and name the default-mode arm as their control).

So the removal cannot end a holder and still finish in the same command when the holder is one of these:
the command itself,
the shell it was typed in,
an ancestor of the command,
any task in the command's own systemd unit,
or any task in the command's own control group where that line names no unit.
That is the build's own rule,
and the act hands the removal to a child of its own session when a holder is either protected,
which is the command and its session leader and every ancestor of it,
or spared as the requester's own unit
[read `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:198-203`,
`the_weighing_the_act_makes.rs:448-462`,
and `the_never_end_set.rs:176-198` with `:285-339`].
Three kinds are refused by the command and by the child alike:
a holder above the command's own unit,
the account's own manager,
and the machine's first process.
[read `the_acts_shapes_and_endings.rs:81-107`,
`the_never_end_set.rs:288-297` and `:340-362`,
which are the child's own refusals beside the command's].
Everything else this account can read in the command's own namespace is ended in the removal's own process,
in place,
and the tasks of other namespaces are the act's own after the plan.

Two facts make the first of those sets wider here than a person might expect.
On this workstation every session's Bash commands share one control group unless a command is given a scope of its own
[read `CLAUDE.md:105` and `:117`],
and the accepted design's first kind of holder is a leftover agent shell or a build job that changed into the clone or
mounted it.
[read `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1626-1630`,
whose kind (a) says exactly that].
So for a removal an agent types in the usual way,
a leftover shell or job of another session is in the command's own group and goes to the new process,
and ending in place is the exception for such a run [reasoned from those two facts,
no run shows it].
For a person's two terminals the answer depends on whether the two shells share a unit,
which may happen for two panes of one terminal multiplexer.
This page cannot say which without knowing that,
and your answer decides the order either way.

The command also holds the clone itself when the shell it was typed in does,
because a command typed inside the clone inherits that directory,
and the wrapper never changes its own directory:
the crate's only change of a directory of its own is the detached child's
[read `src/native/worktree_clone_forced_removal/the_detached_child.rs:361-377`].

When the new program carries the removal on,
the command you typed prints the sentence naming that process and the receipt it will file,
whose wording is not written yet,
and exits with status 1,
which is the status this build gives a removal it handed on,
while 0 is the status of a removal that finished
[read `src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:225-229` and `:250-267`,
with `REFUSED_EXIT_CODE` at `src/native/subvolume/subvolume_command.rs:80`].
The sentence the build prints for its own hand-over still says status 0,
which is the build's own disagreement and not this page's
("What the build tells a person about a handed-on removal").
Your terminal's output and its status are given up for that holder
[read `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1071-1072`].

The build tells a person how a handed-on removal came out only while a destruction plan stands,
and only for one that did not finish
[read `src/native/worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs:1-31` and `:279-301`].
A removal handed on before any plan has nothing that could read its answer,
so a failure of the new program there would be told to nobody,
and a success prints nothing for anyone.
Telling that case's outcome is work this page lists under "What an answer unlocks",
and neither option needs it in order to end a holder.

### The one thing to decide: when does the removal look for these processes?

Both options end the holder before the destruction plan,
both start the new program before the plan,
both write a `mount` request before the first signal where the clone carries a refused `unmount` request from an
earlier killed run,
both read at the two places the removal asks for an unmount,
and neither ends a process before every refusal it can make from reads has been made.
The difference is one thing:
where in the order that one read sits.
The two options below say what each costs,
what each gives up,
and what a person sees under it.

#### Option A: before it asks for the first unmount (Recommended)

How it works:
the removal takes its claim on the slot,
reads the add's binding record,
which names the clone and the slot,
and reads which processes of this account hold the clone,
in the command's own mount namespace.
It weighs every holder against the two sets above before it answers a lock a person put on the worktree,
so that lock still stands if the read refuses.
A holder it may end in place is asked to stop with `SIGTERM`,
waited for,
and killed with `SIGKILL` if it ignores that.
A holder it may not end in place makes it record itself,
start the wrapper again as a new program with a word naming the slot and the two forces,
print the sentence naming that process,
wait for that process's first line,
and exit with status 1.
The new program starts its own session,
changes to a directory outside the clone,
ignores the hang-up,
takes the claim over,
records the session leader and the ancestors the command handed it by number and start time,
reads again,
and ends them.
Only then does the order go on,
and those steps are today's:
the staging folder is made,
the unmount is asked once under a fresh nonce,
the receipt is verified,
the registration is proved again,
the plan is written,
the act is asked for the other mount namespaces,
the destroys run,
and the removal settles and gives the claim back.

The steps after the endings are today's order,
read from the source:
the claim first and then the ordered removal
[read `src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:85-86` and `:141-191`],
and the staging folder,
the unmount request,
the verification,
the second registration proof and the plan's first write and publication
[read `removal_entry_unmount_and_plan.rs:147-191`].
The read,
the endings and the new program are the design this question is about,
so nothing in the source backs their order.

Where it can die,
and what stands:
before the claim nothing;
after the claim and before the read,
a claim naming a process that has gone,
which the next command takes over under the claim's own rule.
[read `removal_stop_sentences.rs:84-95`,
whose sentence states that takeover and names the receipt];
after the read and before the first signal,
nothing has moved,
nothing has been ended,
and a lock a person put on the worktree still stands;
after the first signal and before the staging folder,
the ended jobs are gone for good,
the clone stands at its slot,
no plan stands,
and a `mount` request stands,
which a sweep answers `done` without a second attach
[read `src/native/worktree_clone_mount_handler/sweep_one_clone.rs:45-51` and `:293-303`].
A refused `unmount` request an earlier killed run left stands until this option replaces it before the first signal,
and that window is as wide as today's;
after the replacement no sweep can unmount the clone.
Between the command's exit and the new program's first act there is no gap,
because the command waits for a line the new program writes only after it has taken the claim over
[read `src/native/worktree_clone_forced_removal/the_detached_child.rs:303-322` and `:386-401`].
After the unmount and before the plan,
today's window:
the clone is unmounted,
no plan stands,
and the state is one no reader recovers from
("The ground both options start from").
Whether the new program ends the same set the command weighed is shown by nothing,
because no such program exists;
the command hands it the recorded session leader and the ancestors by number and start time,
which is what the build's child is given today.
[read `the_childs_act.rs:83-89` with `the_detached_child.rs:47-52`,
where that ancestry is made and handed].

What a second run finds:
a fresh removal in every state before the plan,
and a plan to resume after it.
[read `removal_resume.rs:145-255`,
where a standing plan and the clone's absence decide the path].

What the person sees:
a shell or a job outside the command's own unit that holds the clone is ended,
and the removal finishes in the same command with its own report,
which is the status 0 a finished removal answers with;
a shell in the command's unit,
or the command's own shell,
or an ancestor,
is ended by the new program:
the command prints the sentence naming that process and exits with status 1,
and the terminal's own output and status are given up for that holder.
No line for an ending the removal makes before the plan is written yet.
The form the build uses for an ending after the plan is this one,
with a real ending's own number and words in the marks' places:
"two forces were given,
so this removal ended process `<number>` (`<command>`) in mount namespace `<id>`,
which held the clone at `<path>` through `<how>` (`<result>`)"
[read `src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:294-299`].

What cannot be undone:
the ended jobs' unsaved work;
a lock a person put on the worktree,
once the order has answered it;
and,
for the command's own shell,
the terminal's output and status.

What it changes for good:
the removal gains one read before its first request,
and one way of being started that it must refuse to repeat.

What it gives up:
a read of this account's processes on every two-force removal,
including a removal that nothing holds,
and the read this option makes also reads mapped files and thread directories.
Its size is not measured.
Two figures are context and not a measurement of this read:
the repository's own walk of every process's open descriptors took 313,
360 and 398 ms over a thousand processes and 54,500 descriptors on 2026-11-07
[read `src/native/process/process_use_targets_and_answers.rs:23-36`],
and the gate read's own single pass over one account took 0.045 s at a load average near fifteen,
which that read reported as one pass with no control arm,
and this round did not repeat it.

Example,
in two terminals of one checkout,
where the `sleep` alone holds the clone:

```sh
# terminal one, in the checkout's root
( cd .claude/worktrees/one && exec sleep 600 )
# terminal two, in the checkout's root
git worktree remove --force --force .claude/worktrees/one
```

Today terminal two prints the cancellation quoted in the context above and exits 1,
and the `sleep` survives;
the recorded run is of a `sleep` whose working directory is the slot,
which is that holder.
[read `package/git-policy/cli/e2e/README.md:3445` and `:3453-3480`,
whose arm `7a` holds the clone by that directory].
Under this option,
if terminal one is not in terminal two's unit,
the `sleep` is ended and terminal two prints the removal's own report and exits 0.
If both terminals are in one unit,
terminal two prints the sentence naming the new process,
exits 1,
and the new program ends the `sleep` and finishes.
For the command's own shell the words are typed in a shell standing in the clone:

```sh
# in a shell standing in the clone, from anywhere
git -C <the checkout's root> worktree remove --force --force .claude/worktrees/one
```

Today that prints the same cancellation and exits 1,
by the same code path as the recorded run,
and this case was not run.
[read `removal_completion.rs:154`,
which is the one call every unmount refusal passes through].
Under this option it prints the sentence naming the new process,
exits 1,
and the shell ends.
The `-C` form is the one the wrapper's own refusal recommends
("The examples could not be typed as written").

#### Option B: only after the handler has refused the first unmount

How it works:
the removal takes its claim,
answers a lock a person put on the worktree,
makes its proof,
makes the staging folder,
and asks the unmount once,
as it does today.
The handler binds the staging folder,
moves the clone onto it,
finds the pair busy,
moves the clone back to its slot,
unbinds the bind where it is empty,
and files a receipt whose outcome is `cancelled` and whose failed step is `bind-gone` or `bind-present`
[read `src/native/worktree_clone_unmount/unmount_turn.rs:147-154`,
`unmount_pair.rs:122-138` and `:216-232`,
and `src/native/worktree_clone_mount_handler/sweep_unmount_answers.rs:150-175`].
The removal's verification then refuses that answer,
and this option's read sits before the call that turns it into today's cancellation:
the removal writes a `mount` request under a fresh nonce,
which a clone standing at its slot is answered `done` for without a second attach,
reads the same holders as the first option,
weighs them against the same two sets,
ends what it may end in place or hands the rest to the new program,
asks the unmount a second time under a fresh nonce,
verifies that answer,
proves the registration again,
writes the plan,
asks the act,
destroys,
settles and gives the claim back.
A removal that nothing holds never reaches the read.

Two things this option has no build's answer for,
each read from the handler's own code and neither run:
the handler refuses a staging folder that holds any entry,
so its second turn meets whatever the first left,
which the recorded run reports as a kept folder with a claim-folder error
[read `src/native/worktree_clone_unmount/unmount_record.rs:105-112`,
`package/git-policy/cli/e2e/README.md:3461`,
and the wrapper's own folder making,
which accepts a folder that already stands,
`removal_staging_folder.rs:120-133`].
And a second unmount that the handler answers with a rollback word reaches today's cancellation,
whose first line says the unmount "was blocked by a holder in another session",
although this removal had just ended its holders;
a sentence of this option's own is reached only where the second answer is another step's refusal
[read `sweep_unmount_answers.rs:176-191`,
`removal_self_cancelling_step.rs:149-163`,
and `the_cancelled_removal.rs:103-105`].

Where it can die,
and what stands:
between the handler's rollback and the `mount` request,
the refused `unmount` request still stands on a clone at its slot with no plan,
which is today's window as well,
and nothing has been ended in it,
so a sweep that reaches the clone in that window meets the same holder again unless that holder has left on its own;
after the `mount` request,
a `mount` request stands and no sweep unmounts the clone;
after the endings and before the second request,
the ended jobs are gone and a `mount` request stands;
during the second request,
the handler's own states over whatever the first left,
which no run has shown;
after the second unmount and before the plan,
the same window as the first option.
Whether a holder working inside the clone sees anything while its mount moves off the slot and back is unmeasured,
which the cancel design records as a limit of its own
[read `doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md:858-861`].

What a second run finds:
as the first option,
except that a death before the `mount` request leaves a refused `unmount` request standing,
which a later sweep may act on.

What the person sees:
as the first option,
except that the clone leaves its slot and comes back once before anything is ended,
on every removal that has a holder,
and that a removal typed from inside the clone always meets this,
because the command itself holds the clone through the directory it inherited.
The handler's turns for one removal are one for a clone nothing holds and two for a clone a holder blocks today,
so this option's second request makes three.

What cannot be undone:
as the first option.

What it changes for good:
the removal may ask the handler for an unmount twice,
and it gains the same read and the same new program as the first option.

What it gives up:
the accepted design's rule that the read over every holder namespace comes before the first structural act and the
first unmount,
the clone's move off its slot and back before anything is ended,
one more handler turn than today,
whose length no arm measured,
and the session's adopted placement for a person's lock:
the build answers that lock before the unmount this option's read waits for,
so a refusal at this option's read leaves the lock deleted:
[read `removal_entry.rs:443-461`,
where the lock is answered before the unmount and before the proof].

Example:
the same two terminals and the same `sleep` as the first option,
and what the person sees is the first option's.
What differs is inside the command:
the unmount is asked and refused,
the clone comes back to its slot,
the refusal's answer is replaced,
and only then is the `sleep` found and ended.

#### Ranking

A,
then B,
because of what each delivers for a removal:

- A reads before any mount changes,
  which is the order the accepted design states and the one your first answer of 2026-11-30 describes for refusals;
  B departs from that order,
  and no record decides the departure
  [read `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2132-2134`,
  and `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4189-4199`].
- A never moves the clone while a holder stands;
  B moves it off its slot and back on every removal that has a holder,
  and what a process working inside the clone sees while that happens is unmeasured.
- A carries the session's adopted placement for a person's lock,
  and B cannot,
  because its read waits for an unmount the build answers that lock before.
- A refuses before anything has moved when the read cannot be completed or when the new program cannot be started,
  because the command waits for that program's first line;
  B refuses only after a removal has asked,
  been refused,
  and put the clone back.
- A has a refused request to worry about only where an earlier run was killed over one,
  and that window closes when A replaces the request before its first signal;
  B passes through a window with a refused request standing on every removal that has a holder,
  which is today's window as well,
  which nothing has been ended in,
  and which B does not widen.
- B's one advantage is what it does not do:
  a removal that nothing holds pays no read and reaches no new refusal.

The ranking is not by effort.
The second option is the smaller change,
and it delivers less for a removal,
for the reasons above.

## What an answer unlocks

A removal ends a holder before the plan with the pieces below.
Whichever option the project picks,
the build needs:

- the account's path-holder read:
  working directories,
  open files,
  `exe`,
  `map_files`,
  roots,
  thread working directories and bound sockets of this account's processes in this command's own namespace,
  which no release code makes today;
- the weighing of those holders against the two sets the question states,
  which `the_weighing_the_act_makes.rs:448-462` and `the_never_end_set.rs:285-362` already state;
- the endings in place,
  which the act already makes for another namespace's tasks;
- a pre-plan process made by starting the wrapper again,
  with the hidden word,
  the claim taken over,
  the caller recorded,
  and a refusal to repeat itself;
- one report line for each ending this removal makes before its plan,
  which the act's line form does not yet give for an ending in the account's own process;
- a reader that tells a person how a removal handed on before its plan came out,
  keyed on something other than the plan,
  because the plan is what the build's reader starts from today;
- the read at both places the removal asks for an unmount,
  and the refusals that read makes before the first ending.

The first option adds one read to the removal's order and no request.
The second adds that read,
a `mount` request under a fresh nonce after a rollback,
a second `unmount` request,
and a decision that the removal's own read sits at a second place beside the refuse-first round's read.

The reader for a removal handed on before its plan is the one piece either option needs and neither option's order
makes true today:
the build's own reader starts from the destruction plan,
and a removal handed on before its plan has none
("What the build tells a person about a handed-on removal").

## What this page did not verify

- No option was built or run.
  Every step order and death state is read from the source at the commit above,
  and no wrapper,
  handler or clone was exercised.
  What was measured is the kernel's and the pool's answers,
  in a guest.
- The second gate read is a same-vendor second pass,
  and this revision is by a model of another vendor than that reader,
  which is what the project asks of a design before it goes to the owner.
  No reviewer of another vendor than this revision's writer has read this text,
  so a further cross-vendor read of it is owed if the owner wants one,
  under rules `RRG` and `IRW`.
- The second read's own figures and outputs were not repeated:
  its 0.045 s pass over one account was one pass with no control arm,
  and this round ran none.
- Each statement of the read's draft was checked against the file its `Backing:` line names,
  on this branch.
  What that check could not do is prove any order by running it:
  the read made the same choice,
  and every step order and death state here is still read or reasoned.
- No sweep was run,
  and none was made to act on a standing request.
  That an `unmount` intent is acted on again,
  and that a `mount` intent is answered without a second attach,
  are read from the source;
  the consequence for a clone whose holder has gone is reasoned from those two reads.
- The second unmount request after a refused one was not run.
  Each request is a fresh turn under a fresh nonce and a receipt per dataset GUID,
  and no arm asked the handler twice;
  a build must show it.
- The account's path-holder read was not written.
  Its subject and its blind spots are the design's,
  and `clone_holder_scan/holder_scan.rs:106-117` records 1,182 refused thread links at rest on 2026-11-30's account,
  which is a fact about the scan and not about this read.
- The handler's turn was not read whole.
  What it does before the bind,
  and whether it accepts a second turn for one dataset,
  were read at its documentation and its first calls.
- No timing is claimed as a finding.
  The two durations this page repeats are context,
  each with the file it came from,
  and neither is this question's own read.
- No other account,
  system unit,
  user namespace or locked copy was measured.
  The guest had one account and no sandbox.
- The wait between `SIGTERM` and `SIGKILL` is not sized here.
  The 2026-11-28 answer names two seconds for a system unit's process (`:1085-1087`),
  and whether that figure governs the account's own endings is a build question.
- The repository's linter was run on every Markdown file this revision touches,
  and each was rendered with `pandoc --from=gfm --to=html5` and read;
  neither proves any claim in it.

## What this page chose that the brief did not decide

- The child's making:
  the wrapper started again,
  not a `fork`.
  Way not taken:
  a fork of the removal,
  which the build's own note says may call only async-signal-safe functions before an `execve`.
  Cost of what was taken:
  the new process rereads the records it decides on under the claim it takes over,
  and the removal gains a start shape it must refuse to repeat.
  This is adopted with the project's veto open,
  under rule `QCS`.
- The question's one axis.
  Way not taken:
  the third revision's four options,
  which mixed when the read is made,
  who ends,
  and what carries the ending past the shell's death.
  Cost:
  the project is not asked about who ends a holder of another account,
  which two records already decide,
  and the child's making is adopted rather than asked.
- The order in which the two options replace a standing request.
  Both write a `mount` request before the first signal,
  and the second option's window before that write is left as wide as today's.
  Way not taken:
  ending holders first and writing the replacement later,
  which would leave a refused `unmount` request readable by a sweep for the whole of the endings.
  Cost:
  one handler round trip on the second option,
  which no arm measured.
- The page's evidence names.
  The new probe script and run are named for what they add (`with-the-isolated-arms`,
  run 6),
  and the run that was confounded is kept as the probe's own red rather than deleted.
  Way not taken:
  overwriting the fourth pass's script,
  which would have destroyed the record of what run 4 actually ran.
- The correction in the order record.
  It is one passage,
  with the source and the recorded run,
  and it names this page and the decision record's correction.
  Way not taken:
  a second troubleshooting record for the same tool.
- Whether the command waits for the new program's first line before it exits.
  This revision chose that it does,
  which is what the build's own detach does.
  Way not taken:
  exiting at once,
  which leaves the claim naming a process that has gone and gives the person no refusal when the new program cannot
  start.
  Cost:
  the command's own exit waits for a line,
  so a new program that never writes one leaves the command waiting until its own deadline.
- What stands after the endings when a second unmount is refused.
  This revision left it as today's cancellation leaves it,
  which is a refused `unmount` request standing on a clone at its slot with no plan.
  Way not taken:
  writing another `mount` request after that refusal,
  which would close the window at the price of a third handler turn and a state no record names.
  Cost:
  the window is as wide as today's,
  and nothing has been ended in it.
- The second option cannot carry the session's adopted placement for a person's lock.
  Way not taken:
  placing that option's read before the lock,
  which would move it before the unmount it waits for and so make it the first option.
  Cost:
  the owner is told that the two adopted points and the second option cannot all hold,
  and one of them gives way.
- The read's own 0.045 s figure.
  It stays in the question as context,
  named as one pass with no control arm.
  Way not taken:
  copying that reader's probe output into this page's evidence folder so the figure had a kept path,
  which would put another round's scratch artifact in the branch for one context number.
  Cost:
  the figure's own output expires with that round's scratch folder,
  and this page rests no claim on it.
- The question keeps its citations.
  The read's draft carries a `Backing:` line after each paragraph and says to strip those when pasting.
  This page keeps each fact's file and line,
  in this page's own bracket form inside the prose,
  because the question is a record and not a message.
  Way not taken:
  stripping them,
  which would leave the owner's answer resting on facts no reader of the page could check.
- Two ways this round did not design.
  The read's minor findings name both.
  One is starting the new program through the account's own service manager,
  which the build's own reading of a manager-started command makes possible.
  The other is the first option's steps followed by the second option's second request on a late refusal.
  Neither changes what the owner is asked,
  and each costs a build a shape of its own.

## What this page did not run, and that nothing of it is left

`mise run`,
`cargo`,
`cargo nextest`,
`pnpm`,
every container and every guest were not run by the round that wrote this revision:
it compiled nothing,
changed no source,
rented no machine,
and ran no wrapper command against a real repository.
The guest runs this page reports are the fourth revision's,
and their output is kept beside it.
What this round ran was `git` with reading and committing verbs,
`rg`,
`awk`,
`sed`,
`wc`,
`head`,
`grep`,
`date`,
`python3` on the evidence's quotation checker and on this round's own helper scripts,
one of which laid lines out and was reverted because it changed the spacing inside code spans,
the repository's linter,
and every command that was not a read inside a transient
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set,
and `--expand-environment=no`,
so each ended with its command and left no unit behind.

No process,
no unit and no container of this round was left running,
and this round destroyed no guest because it started none.

## Revisions

- First revision,
  read from commit `91382461be` with the guest's arms:
  unapproved and non-final.
- Second revision,
  after the merge of `origin/main` at `16d3943026`,
  moved two citation ranges in the 2026-11-29 answers record.
- Third revision,
  after the first commit and before that round ended:
  the act's spared set and the design's never-end set were told apart,
  and every shape's weighing and every refusal's subject were corrected to the two.
- Fourth revision,
  after the gate read of 2026-11-30,
  at commit `16d092fc5e`,
  with `origin/main`'s `337eb409fc` merged into this branch as `c901df983c`,
  and the checker and the linter run again at the tree this text stands in:
  what a person meets today is stated from the build and from a recorded run;
  the state a busy answer leaves is the cancellation's;
  the questions the records decide are adopted in their records' words;
  the one question left is rebuilt on one axis,
  with two options;
  two arms are added and run,
  and four arms' controls are added;
  the quotation checker compares every marker;
  and one passage of the order record is corrected.
- Fifth revision,
  written at 2026-11-30T20:51:44-05:00,
  after the second gate read of 2026-11-30,
  at this branch's tree with `origin/main`'s `dd9cc94f28` merged into it as `3e2b7c428b`: 
  the question is that read's own draft,
  checked statement by statement against every file its `Backing:` lines name,
  with fifteen statements corrected from the source and none cut;
  its three blocking findings,
  its twelve before-asking findings and its six minor ones are answered by their numbers;
  what the build tells a person about a handed-on removal is stated from the code,
  with the status the code answers and the status its sentence still says;
  the trigger that sends a holder to a new process is the build's own;
  the session's three adoptions are stated with the owner's veto open,
  and the one option that cannot carry them all says so;
  the quoted run's citation and the guest's facts are corrected;
  the second read is kept beside this page in its evidence folder,
  because the scratch folder it was written in expires;
  and the checker and the linter ran again at the tree this text stands in.
