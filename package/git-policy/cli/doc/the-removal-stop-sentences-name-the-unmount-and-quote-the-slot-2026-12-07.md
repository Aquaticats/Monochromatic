# The removal stop sentences name the unmount and quote the slot

Round of 2026-12-07.
Unapproved and non-final.
Only the owner declares work complete,
and every claim below rests on the source it quotes,
on a control whose log this round kept,
or on a command whose output is quoted.

This page answers findings L1 and L2 of
`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.65-of-2026-12-07-the-removal-and-what-ends-processes.md`,
in the forced removal's stop sentences.
It is the branch's own record of the change:
the round's report and its logs live in the round's scratch folder,
which expires,
so every fact a reader needs is here.

## Step 1: the resumed entry's refused publish says what this run did

The resumed entry asks for its second unmount,
proves the registration again,
opens the plan folder,
and publishes the plan an earlier run left.
`855a3df76b` answered a publish refused there with `ThePlanCouldNotHoldTheAnswer`:

```console
# git:855a3df76b:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs
return RemovalStop::ThePlanCouldNotHoldTheAnswer {
    path: folder.path().join(prepared.recorded.clone_guid.file_name()),
    said: refusal.message(folder.path()),
};
```

whose sentence named a snapshot answer this run never asked for:

```console
# git:855a3df76b:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs
the destruction plan at {} could not hold an answer the kernel gave ({said}), so the plan now says less about this clone's own snapshots than the pool does. No further request was sent, the clone stands, and the intent and the plan are kept.
```

The clone does not stand:
this run unmounted it from its slot before the plan was published,
and the plan an earlier run left stands.
A person who reads that the clone stands works in the slot's underlay,
whose files the next mount covers.

The same state has a sentence already,
because the entry's own folder step answers it.
`5f0bc253a0` gives the publish that state:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs
return RemovalStop::PlanUnreadable {
    slot: String::from(request.slot),
    path: folder.path().join(prepared.recorded.clone_guid.file_name()),
    refusal,
    what_the_plan_could_not_do: WhatThePlanCouldNotDo::BePublished,
    what_this_run_did_to_the_clone:
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands,
};
```

so the sentence is the one the folder step prints,
built from the state the clone is in:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_force_refusal_sentences.rs
this removal unmounted the clone from its slot before it tried to write its plan, and nothing was destroyed, so everything the clone holds is kept and the destruction plan stands.
```

and its way back is the cancellation command,
which puts the clone back at its slot while the plan records nothing destroyed:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_force_refusal_sentences.rs
puts the clone back at its slot while the plan records nothing destroyed and restores none of the processes a removal's act ended, or run the removal again, which adopts that plan and finishes it.
```

The refusal's own words still reach the person:
`PlanRefusal::message` prints the file and what the filesystem answered.
Which sentence prints is the whole of the change,
and no other step of the removal behaves differently.

The control is
`worktree_clone_removal_proof_and_plan::removal_resume::tests::a_resumed_removals_refused_publish_names_the_clone_it_unmounted_and_the_way_on`.
It arms the seam a publish already offers a control,
which is `private_storage`'s `AFTER_THE_STAGING_FILE_IS_WRITTEN`,
and makes it answer a full disk,
runs the resumed entry over a plan an earlier run left,
and reads the stop.
It was red by name against `575b396816` on a rented machine of prefix `ew-`,
at the assertion whose text is

```console
# git:575b396816:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_resume_tests.rs
the stop is the plan's own publish, after this run unmounted the clone: {stop:?}
```

and which printed `ThePlanCouldNotHoldTheAnswer`,
the stop this page's first section replaces.
The run's summary line was `2 tests run: 0 passed, 2 failed, 12571 skipped`,
the second failure being the control of step 2 below.

## Step 2: every removal sentence quotes the slot its commands name

Six sentences of the removal's two sentence files printed a slot inside a command as the slot's own text:
the settling command at three places,
`git worktree remove --force` twice,
and `git worktree unlock` once.
At `855a3df76b` the first of them read:

```console
# git:855a3df76b:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_force_refusal_sentences.rs
Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {slot} --confirm-removal-of {slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds without acting on one it cannot read. One force is this route's way through a plan it cannot read: `git worktree remove --force {slot}` proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan file with the removal's own records.
```

A slot a person typed may hold a space,
a quote or a `;`,
and one that begins with a dash reaches a program as an option,
so a command copied from such a sentence was refused or named another path.

`186363959a` spells the slot with the crate's one quoter at every one of the six,
and puts the end-of-options mark before it wherever the program takes one:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_force_refusal_sentences.rs
Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds without acting on one it cannot read. One force is this route's way through a plan it cannot read: `git worktree remove --force -- {quoted_slot}` proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan file with the removal's own records.
```

The quoter is one function for the whole crate,
`crate::shell_quote::shell_quote`,
which `worktree/shell_quote.rs` owns and which `crate::shell_quote::operand_after_the_end_of_options`
composes the mark onto.
This folder may not call it:
the repository's layout rule refuses a use of `src/native/worktree` from it,
which a trial of this round measured as two `rust/folder-uses-links` findings,
one for a use with no `uses` link and one for a use inside a tolerated loop.
So each sentence takes the quoting through the delegation the folder already uses,
`crate::stale_ref_lock_message::shell_quote`,
which spells nothing of its own and answers the crate's quoter's bytes.
The mark is written where the sentence writes it,
which is the same pair `operand_after_the_end_of_options` builds,
and it is written only for the programs that read it.

The settling command takes no mark,
because that program refuses one.
Its class in the source guard is `the-program-refuses-the-mark`,
which records what that program answers a `--` word with,
and those words say the separator has nothing after it in this command
(`package/git-policy/cli/src/native/source_guard/every_printed_command_ends_its_options_first_tests.rs`).
The settling command's slot is therefore quoted and nothing else.

Real Git was measured for the mark this round adds,
on this workstation at 2026-12-07T02:48:14-05:00 with `git version 2.56.1`:
`git worktree unlock -rf` answered ``error: unknown switch `r'`` and status 129,
and `git worktree unlock -- ../one2` answered status 0 and took the lock off.
The first is the positive control:
the same command with the mark answers something else.

The control is
`worktree_clone_removal_proof_and_plan::removal_stop::tests::every_stop_that_prints_a_slot_prints_it_as_one_word_after_the_end_of_options`.
It walks every stop of the two files that prints a slot inside a command,
for a slot that holds a space and a `;` and for one that begins with a dash,
and reads each printed command back as the words a shell gives the program:
the subcommand's own words,
the mark,
and then the slot as one word.
It was red by name in the same run as the control above,
at the assertion whose text is

```console
# git:08a03df4be:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_tests.rs
the command {command:?} is not a command a shell reads back: {error}
```

and which printed the settling command of the space-and-semicolon slot,
with the reader's own words that the command holds a `;` outside any quoting,
which a shell reads as syntax.

## The source guard's ledger fell by four places

`source_guard/every_printed_command_ends_its_options_first_tests.rs` counts every placeholder a printed command
names with no mark and no builder,
and its list may only shrink.
The six sentences held nine such places in `removal_force_refusal_sentences.rs`
and four in `removal_stop_sentences.rs`.
Quoting the slot and writing the mark where a program takes one leaves four and four:

- the settling command's four,
  which no mark can reach,
  on the class `the-program-refuses-the-mark`;
- one command's own option words,
  `git worktree remove {the_passing_flags} <slot>`,
  on the class `the-words-of-a-command`.

The second file's four are the settling command's own,
on the same class.
Both files leave the class `a-folder-the-layout-rule-closes`,
which they were on only because the folder could not take the quoter.

## Three controls of the same folder followed the sentence's new words

The first whole-folder run after the change found three controls red,
because each read a sentence whose command now carries the end-of-options mark.
Two of them are in `removal_completion_tests.rs`,
whose command is now `git worktree unlock -- fix-flaky-test`,
and the third is in `removal_origin_of_an_unproved_clone_tests.rs`,
whose command is now `git worktree remove --force --force -- <slot>`.
`0dcf897501` gives each expectation the mark,
and nothing else about those three controls changes.
The run that found them answered `316 tests run: 313 passed, 3 failed, 12257 skipped`,
which is the number the next run of the same filter turned into 316 passed.

## What did not change

- The stop kind `ThePlanCouldNotHoldTheAnswer` keeps every other producer,
  and its sentence is unchanged:
  the head destroy,
  the destruction and the snapshot settlement still reach it,
  and their state is not the resumed entry's.
- Which command a person runs in each sentence is the same command,
  and the words around the slot are the same words.
- `git worktree remove {the_passing_flags} <slot>` still prints a value the person fills in,
  because that sentence has no slot of its own to print.
- `cancel-worktree-removal <slot>` in `TheRemovalCouldNotCancelItself` prints a value the person fills in too,
  and that stop carries no slot.

## What is open

- No real run has met either stop.
  Both controls are the only evidence that the new sentences print,
  and they read the sentence a stop builds,
  never a removal a person ran.
- The marking is measured on `git worktree unlock` alone.
  `git worktree remove --force -- <slot>` rests on the source guard's recorded measurement
  and on the same program's option reader.
- A slot whose bytes are not UTF-8 is quoted by the same function,
  and no control of this round prints one.
- The resumed entry's publish refusal still prints `PlanRefusal::message`,
  whose last clause speaks of a later release that knows a newer grammar.
  That clause is the reader's own and is unchanged by this round.
  A later round said it of a read alone and mended the stops of the removal's plan writes:
  `doc/the-removal-stops-name-the-clone-s-state-and-never-hide-a-stop-2026-12-07.md`.
