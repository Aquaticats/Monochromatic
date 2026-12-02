# Round B4: the three refusals after the plan say what stands

**Unapproved and non-final.**
The owner declares completion.
This record states what one round did and what it checked,
and what is open.

The round is the plan's "Round B4:
the three refusals after the plan say what stands (finding M2)",
in `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`.
The finding it mends is M2 of
`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-the-removal-and-what-ends-processes.md`.
The branch is
`fix/git-policy-cli-the-three-refusals-after-the-plan-say-that-the-clone-has-left-its-slot-and-the-plan-stands`,
made from `main`.

The work rests on `main`'s `4453edce4b` (2026-12-01T15:56:53-05:00),
and `main`'s `49b27b2e4b` (2026-12-01T17:32:00-05:00),
with `54839e8ab2` (2026-12-01T17:48:27-05:00) merged after it.

## Step 1: every statement of the round's section about the source, checked against this base

The plan was written from the tree at `e348b80d20`.
This branch's base is `main` at `4453edce4b`.
Where the two differ the source decides,
and the differences are these.

### Holds at this base

- The third site stands where the section says it does.
  `the_acts_shapes_and_endings.rs` still refuses a holder a half of the never-end set spares,
  and its two parts still stand in each other's place:
  the format string reads
  `two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and {}: nothing was ended, and nothing else was changed.`
  with the state's clause as the sixth argument and the reason as the seventh
  (`the_acts_shapes_and_endings.rs:116-134`;
  the section's `:104-116` is the alpha.59 numbering).
- The three sites are one sentence each,
  raised by release code,
  and each reaches a person raw.
- `removal_stop_sentences.rs` hands the act's sentence on unchanged
  (`TheForcedArmMadeNoEnding { said }`,
  `:216-218`).
- The section's guard on the act's file holds:
  round B1 merged as `bc3b81cba6`,
  and `4453edce4b` carries that merge.

### No longer holds at this base

- **The first site is not in `the_weighing_the_act_makes.rs`.**
  The read's `cannot_end` sentence moved,
  to `the_tasks_the_act_weighs.rs:488-497`,
  in `bda0ba34c6`,
  which `main` took in `ce324ea0a9`.
  `the_weighing_the_act_makes.rs` is 244 lines and holds the half of the weighing that needs the plan:
  it asks the read and returns its refusal.
  So the sentence is the read's,
  and the state clause belongs to the caller that knows the plan stands,
  which is `the_weighing_the_act_makes.rs`.
  The section's file list needed that path as well,
  and this round changed both.
- **The second site has no refusal for a blind scan.**
  Round 6820 (`bdd8f498d2`,
  merged in `1510f6efe3`),
  took the stop for an unfinished read of the holder scan out of the act,
  as the owner answered on 2026-12-01.
  `the_act_the_removal_asks_for.rs`'s own doc says so at `:30-39`,
  and no such refusal is left in the file.
  What is left at that site,
  for a cause that is no read of the scan,
  is the refusal of the command's own record
  (`the_act_the_removal_asks_for.rs:352-361`).
  It was the one refusal of that file which named neither the state of the slot nor a way forward,
  so by the section's own rule for that site its sentence is this round's.
- **The release read's line numbers are of the tag `monochromatic-git-policy-cli-v0.6.1-alpha.59`.**
  `the_weighing_the_act_makes.rs:500-502` is `the_tasks_the_act_weighs.rs:488-497` here.
  `the_act_the_removal_asks_for.rs:121` names a refusal that no longer exists.
  `the_acts_shapes_and_endings.rs:94` is `:116-134` here.
  `removal_stop_sentences.rs:217-219` is `:216-220`.
  The finding's substance holds at every site.
- **The clause the section says this round adds already stands.**
  The section's change to `the_refusal_sentences.rs` is "a clause for this state,
  beside the two it holds".
  The file holds both clauses already,
  at this base and at the plan's own base `e348b80d20`:
  `what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)`
  and the same call with `WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands`
  (`the_refusal_sentences.rs:306-352`).
  The second names the unmounted clone,
  the standing plan and `cancel-worktree-removal` in one clause.
  So this round added no clause and changed neither that file nor its controls:
  it made the three sites say the clause that stands.
- **`main`'s own tree does not compile `--all-targets`.**
  `removal_command_path_tests.rs:207` states the seam's question with `blind: &[]`,
  and round 6820's merge had already removed that field from `TheHoldersAForceAsksAbout`.
  Round C3 added the file and round 6820 removed the field,
  so whichever merge came last the tree names a field no struct has:

  ```text
  error[E0560]: struct `TheHoldersAForceAsksAbout<'_>` has no field named `blind`
     --> src/native/worktree_clone_removal_proof_and_plan/removal_command_path_tests.rs:207:9
  ```

  This round mended the two stale lines,
  because its own check cannot run on a tree that does not compile.

### The answer of 2026-12-01, and what of the section it touched

The owner decided that no unfinished read of the holder scan stops a two-force removal
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"One answer of 2026-12-01"):
such a removal ends the holders it saw and goes on.
It touched two things of this round's section:

- the section's "Builds" names its second site as "a blind scan",
  and there is no such refusal to rewrite.
  The site's only remaining refusal for a cause that is no read of the scan is the command's own record,
  and that is the sentence this round rewrote there;
- the section's first control bullet for that site ("the act's site says nothing else was changed")
  is now about that refusal.
  The control this round wrote drives it through the act's own builder.

## Step 2: the reproduction

Two release refusals said that nothing was ended and nothing else was changed
of a clone the entry had already unmounted from its slot,
and the third carried its state and its reason in each other's place.
All three were reproduced before anything changed,
on a `c3-16-flex` machine rented for the round,
with the round's own controls committed and the release untouched
(`test-RED-the-three-controls-on-the-unchanged-release-2026-12-01T16-30-00.txt` in the round's kept logs):

```text
Summary [   0.024s] 3 tests run: 0 passed, 3 failed, 12066 skipped
```

Each control failed for its own reason,
and each failure is the defect:

- the weighing's site printed
  `the clone stands at /srv/slot and no task of that namespace is shown to hold it ... Nothing was ended and nothing else was changed`,
  with no slot,
  no plan and no command after it;
- the act's own caller-record read printed
  `the record of the process that asked for the removal of fix-flaky-test could not be read ... nothing was ended`,
  with nothing about the state of the slot;
- the ending's site printed the state's clause where the reason belongs and the reason after it,
  which is the transposition the gate read found and the section quotes.

## Step 3: what was built, file by file

- `src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`
  (`cannot_end`):
  the sentence now says what the read proved,
  which namespace it is about,
  that nothing was ended,
  and nothing at all about the slot.
  Its doc says why:
  this read answers twice in one removal,
  and the two answers leave different states.
- `src/native/worktree_clone_forced_removal/the_weighing_the_act_makes.rs`
  (`the_refusal_after_the_plan`):
  the caller that runs only after the entry unmounted the clone and wrote the plan
  adds the one clause true of that moment,
  so a person reads the unmounted clone,
  the standing plan,
  and `cancel-worktree-removal`.
  The module doc and the function's `# Errors` name it.
- `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs`
  (the command's own record read):
  the same clause is added to that refusal.
- `src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs`
  (the refusal of a half no force count ends):
  the reason is the format string's sixth argument
  and the state the seventh,
  which is where the sentence says each belongs,
  and the tail that claimed nothing else was changed is gone.
- `src/native/worktree_clone_forced_removal/the_weighing_the_act_makes_tests.rs`,
  `the_act_the_removal_asks_for_tests.rs` and `the_acts_shapes_and_endings_tests.rs`:
  one control per site.
- `src/native/worktree_clone_removal_proof_and_plan/removal_command_path_tests.rs`:
  the two stale lines that kept `main`'s tree from compiling.
- `package/git-policy/cli/doc/the-three-refusals-after-the-plan-say-what-stands-2026-12-01.md`:
  this record.

### The plan's choices, and which of them this round took

- The section says the state's clause is added to `the_refusal_sentences.rs`,
  beside the two it holds.
  Both clauses stand there and the enum has both variants,
  so this round took the section's intent
  and added nothing to that file.
  Way not taken:
  a third clause or a third variant,
  which costs a control of its own for a state no read produces.
- The section puts the first site's sentence in `the_weighing_the_act_makes.rs`.
  At this base that file no longer holds the sentence,
  and the read that raises it answers twice in one removal.
  So the read says what it proved and each caller states the state it leaves.
  Way not taken:
  a `slot` and state field on `TheHoldersAReadWeighs`,
  which I built first.
  It forced an edit to `removal_completion_forced_arm_tests.rs`,
  a file the plan gives to rounds B5 and E3,
  so I reverted it and kept its patch at the round's scratch folder.
  Cost of the shape taken:
  one small function in the weighing,
  and a reader follows two files to see a whole sentence.
- The section says a control written against today's text is red before the change.
  I took that literally at the ending's site:
  the control asserts the place of each clause by the words that clause alone has,
  so a swap of the two arguments fails it even though both clauses are present.
  Way not taken:
  asserting only that each clause is present,
  which the swapped sentence would pass.
- The section says the act's site is "a blind scan",
  which no longer exists.
  I applied the section's own rule to the refusal that is left for a cause that is no read of the scan.

### The four open points

None of the four was touched.
The second point's channel,
which C2 and C4 build,
is untouched:
this round changed sentences a refusal prints and their controls,
and no line of the order's channel.
The plan's note that round C2 publishes `the_points` and `the_line_of_one_ending` stands as written.

## Step 4: each control, red then green

The three controls,
then the modules they live in,
were run on `vf-r1`.

- Red,
  before the release changed (`test-RED-the-three-controls-on-the-unchanged-release-2026-12-01T16-30-00.txt`):

  ```text
  Summary [   0.024s] 3 tests run: 0 passed, 3 failed, 12066 skipped
      FAIL ... the_acts_shapes_and_endings::tests::the_refusal_of_a_half_no_count_ends_says_the_reason_then_the_state
      FAIL ... the_act_the_removal_asks_for::tests::a_caller_record_the_kernel_stops_answering_is_refused_with_the_state_of_the_slot
      FAIL ... the_weighing_the_act_makes::tests::a_namespace_nothing_holds_refuses_with_the_slot_the_standing_plan_and_the_way_back
  ```

- Green,
  after it (`test-GREEN-second-try-the-three-controls-2026-12-01T17-08-00.txt`):

  ```text
  Summary [   0.025s] 3 tests run: 3 passed, 12066 skipped
  ```

- The modules these three live in,
  with their neighbours,
  with `--no-fail-fast` (`test-GREEN-the-modules-no-fail-fast-2026-12-01T17-22-00.txt`):

  ```text
  Summary [   4.293s] 86 tests run: 85 passed, 1 failed, 11983 skipped
  ```

  The one failure is another round's stale expectation,
  named under "What is not this round's" below.

## Step 5: the merges, and what each brought into this round's files

`origin/main` was fetched and merged with plain `git merge origin/main` twice.

- The first merge,
  `main`'s `49b27b2e4b`,
  merged as `c5525f66cc`.
  It brought no conflict and no edit of the sentences this round rewrote.
  It brought into this round's neighbours:
  issue 6825's rule for a control-group path that climbs out of the command's own namespace
  (`the_never_end_set.rs`,
  its tests,
  and one more reason clause in `why_no_count_ends_it`),
  the mend of the 6818 stale expectation in `the_childs_act_tests.rs`,
  and a new `source_guard` control that a printed command ends its options first.
  The one reason clause it changed belongs to the half `AboveTheRequesterUnit`,
  whose text the existing controls of the ending's site read as a prefix,
  so they still hold.
- The second merge made `77e380cf2a` (2026-12-01T17:58:44-05:00),
  with `main` at `54839e8ab2` (2026-12-01T17:48:27-05:00).
  It brought three paths and no source file:
  a planning page on which process carries the rest of a two-force removal,
  `doc/handover/questions-for-the-owner.md`,
  and a handover line.
  Nothing of this round's files changed,
  and its own report says `main`'s tree compiled nothing new.

## Step 6: the checks on the merged tree

Every call ran on `vf-r1`,
in its own `systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

- `native:rented:check`,
  exit 0,
  `Finished dev profile` after a compile of the crate;
  its log names the sources the merge changed (`check-after-the-first-merge-2026-12-01T17-55-00.txt`).
- `native:rented:clippy`,
  exit 0,
  `Finished dev profile in 26.66s`
  (`clippy-after-the-first-merge-2026-12-01T17-59-00.txt`).
- `native:rented:test` over this round's modules with the whole `source_guard` module,
  `--no-fail-fast`,
  349 run,
  348 passed,
  1 failed (`test-after-the-first-merge-modules-and-source-guard-2026-12-01T18-04-00.txt`).
- `format:rust -- --check`,
  exit 0 and no file printed
  (`format-check-2026-12-01T18-15-00.txt`).

After the second merge the same four were run once more,
on the tree this branch ends on:

- `native:rented:check`,
  exit 0,
  `Finished dev profile in 0.13s`,
  and its own line says,
  `sources changed since the last unpack: none`,
  because the merge brought no Rust
  (`check-after-the-second-merge-2026-12-01T18-30-00.txt`);
- `native:rented:clippy`,
  exit 0,
  `Finished dev profile in 0.17s`
  (`clippy-after-the-second-merge-2026-12-01T18-34-00.txt`);
- `native:rented:test` over the same modules and `source_guard`,
  `--no-fail-fast`,
  349 run,
  348 passed,
  1 failed,
  which is the same control named below
  (`test-after-the-second-merge-2026-12-01T18-38-00.txt`);
- `format:rust -- --check`,
  exit 0 and no file printed
  (`format-check-after-the-second-merge-2026-12-01T18-43-00.txt`).
- the repository's linter on every file this round changed,
  with no finding on a line it wrote.
  On this record the linter reports nothing at all,
  after `mise run format:monochromatic-lint` laid its prose out and two breaks the rule refuses were mended by hand.
  On the Rust files it wrote,
  every finding it reports stands on a line another round wrote,
  among them a `rust/folder-uses-links` error on `the_acts_shapes_and_endings.rs:477`
  and a `markdown/semantic-line-breaks` error on `the_weighing_the_act_makes_tests.rs:85`.

### What is not this round's, and is on `main`

- `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded` fails on this tree.
  Its own words name the site:
  `worktree/worktree_process_mount_namespace_tests.rs:379` is an unbounded `.wait(` in
  `a_real_process_in_a_copied_mount_namespace_is_not_outside`,
  and the ledger names that wait in `a_real_process_in_another_mount_namespace_is_outside`.
  Two merges crossed there,
  and neither this round's files nor its branch touch that file.
- The `blind` field that `main`'s tree no longer has,
  described under Step 1,
  is the same kind of crossing.
  This round mended it,
  and no further line of it belongs to this round.
- The stale standing-in sample in
  `src/native/binary/binary_zfs_removal_force_guest_holders_tests.rs:862` is now out of date:
  it quotes the refusal this round rewrote,
  and its doc says it is "in the same words a run of the third arm printed".
  The control still holds,
  because it asks only that the search answers `none` for a refusal.
  That file is round B3's,
  which merged,
  and this round's rule is to change only the files its own section names,
  so the sample is left and named here:
  its refusal sentence ends `... Nothing was ended.` and then a new line with the state's clause.

## Step 7: the rented machine

`vf-r1` was the only machine this round made,
and it was destroyed through `mise run //package/git-policy/cli:native:rented:destroy`,
which answered `'vf-r1' is destroyed and nothing of it is left` (`destroy-of-vf-r1-2026-12-01T18-45-00.txt`).
The listing after the destroy answered `no VM begins this round's prefix`,
with no line naming `vf-`,
from `mise exec -- mvm --backend ovh list --prefix vf-`,
and only that count is kept (`machines-of-this-rounds-prefix-after-the-destroy.txt`).
Each push of this branch followed a scan with
`mise run //package/mvm/cli:scan:branch -- --base origin/main --backend ovh`,
and every one of them answered `nothing of a refusing class`:
677 added lines and 97 commit message lines of 8 machines alive (`branch-scan-2026-12-01T18-52-00.txt`),
811 and 116 of 7 (`branch-scan-after-the-final-commit-2026-12-01T18-26-00.txt`),
816 and 124 of 7 (`branch-scan-after-the-last-commit-2026-12-01T18-35-00.txt`),
and 823 and 132 of 7 (`branch-scan-after-the-record-closed-2026-12-01T18-40-00.txt`).
No scan named a machine,
and only counts are kept.

The times written into the kept logs' names are labels this round typed as it went,
not the clock's:
the three scans' own modification times are 2026-12-01T18:14:15-05:00,
2026-12-01T18:25:11-05:00 and 2026-12-01T18:27:32-05:00.
Every time this record states is a commit's own,
through `git log --format=%cI`.

## Step 7b: the merge into `main`, and what stood in the way

`main` moved on while this round ran,
and three of its paths hold both sides' work.
Each was read against `git log origin/main -- <path>`,
and each side's commits say what that side is for.

- `the_weighing_the_act_makes_tests.rs`.
  `main` took issue 6821's round (`cef899f746`,
  `853708cd60`,
  merged in `b04484280c`),
  which gives the act a second answer for a task a refused read kept it from weighing.
  That round added three controls here (a refused mount-namespace link,
  a refused control-group line,
  and a task that ended with no line) and three fields to `AStatedNamespaces`
  (`refused_namespace`,
  `refused_control_group`,
  `ended`).
  This round added one control:
  the refusal of a namespace nothing shows to hold the clone names the slot,
  the standing plan and `cancel-worktree-removal`.
  The two are about different things,
  so both are kept:
  `main`'s three controls and its fields stand,
  this round's control stands after them,
  and the module's doc lists both.
  The one line this round wrote inside `main`'s text is its own control's `AStatedNamespaces`,
  which now states the three fields empty because it weighs a namespace whose only task holds nothing.
- `the_acts_shapes_and_endings_tests.rs`.
  The same round of `main` added two controls,
  one that a task the act could not weigh is named before the endings and one that it is named when no holder is ended,
  and the module doc's line about it.
  This round added one control,
  the child's refusal of a half no force count ends says the reason before the state of the slot.
  Both stand,
  and the module's doc lists both.
  `end_here` gained `main`'s list of tasks the act could not weigh as its third argument,
  so this round's control hands it an empty list beside the holder it refuses.
- `the_weighing_the_act_makes.rs`.
  Git recorded a word-level resolution here instead of stopping.
  The merged file keeps `main`'s answer,
  `TheWeighingTheActMade`,
  and `proved.weighed`,
  and this round's `map_err` through `the_refusal_after_the_plan`,
  which is the only change this side made.
  No function of either side was dropped:
  `the_weighing_the_act_makes` returns `main`'s type with this round's state clause on its refusals,
  and `the_refusal_after_the_plan` is new on this side and stands whole.

Nothing else of this round's files conflicted.
`the_tasks_the_act_weighs.rs` and `the_act_the_removal_asks_for.rs` took `main`'s changes and this round's
sentences in one pass,
and their own controls pass.

The checks on the merged tree,
on a machine rented for this merge (`vf-r2`,
destroyed):

- `native:rented:check`,
  exit 0,
  `Finished dev profile` after a compile of the crate
  (`merge-check-on-the-merged-tree-2026-12-01T20-10-00.txt`);
- `native:rented:clippy`,
  exit 0,
  `Finished dev profile in 1m 35s`
  (`merge-clippy-on-the-merged-tree-2026-12-01T20-25-00.txt`);
- `native:rented:test` over the six modules both sides touch,
  `--no-fail-fast`:
  59 tests run,
  59 passed,
  of which this round's three controls and `main`'s five are among them
  (`merge-test-the-modules-both-sides-touch-2026-12-01T20-30-00.txt`);
- `native:rented:test` over the whole `source_guard` module,
  `--no-fail-fast`:
  263 run,
  262 passed,
  1 failed (`merge-test-source-guard-2026-12-01T20-45-00.txt`).
  The failure is `every_test_wait_is_bounded`,
  and its own words name a site on neither side of this merge:
  `worktree/worktree_process_mount_namespace_tests.rs:379` holds an unbounded `.wait(` in
  `a_real_process_in_a_copied_mount_namespace_is_not_outside`,
  and the ledger names that wait under `a_real_process_in_another_mount_namespace_is_outside`.
  That is `main`'s own two crossed merges (`6824`'s rename and `6809`'s ledger),
  it fails there too,
  and no line of it is this round's or this merge's.
- `format:rust -- --check`,
  exit 0 and no file printed (`merge-format-check-2026-12-01T20-48-00.txt`).

### The second merge: `main` moved twice while this record was written

`origin/main` was fetched again after the first merge and had taken issue 6850's round (the progress file's
own order) and issue 6852's (a rented gate's checks),
neither of which touches a file of this round.
That merge,
`0c542dad56`,
conflicted nowhere:
it took 16 paths,
all of them other rounds',
and it brought `main`'s own mend of the one control that failed the earlier check
(`03166f6988`,
the wait ledger names the mount-namespace control that holds the wait).

The checks on that tree,
on a third machine of this round's prefix (`vf-r3`,
destroyed):

- `native:rented:check`,
  exit 0,
  `Finished dev profile in 1m 51s`
  (`second-merge-check-2026-12-01T21-20-00.txt`);
- `native:rented:clippy`,
  exit 0,
  `Finished dev profile in 1m 29s`
  (`second-merge-clippy-2026-12-01T21-40-00.txt`);
- `native:rented:test` over the six modules both sides touch and the whole `source_guard` module,
  `--no-fail-fast`:
  322 tests run,
  322 passed (`second-merge-test-modules-and-source-guard-2026-12-01T21-30-00.txt`).
  The control that failed before,
  `every_test_wait_is_bounded`,
  passes here,
  so that one failure was `main`'s and `main` has mended it;
- `format:rust -- --check`,
  exit 0 and no file printed
  (`second-merge-format-check-2026-12-01T21-45-00.txt`).

Nothing of this round's files was touched by the second merge,
so no control of this round stands on text another round wrote.

### The third merge, and the checks on the tree this branch ends on

`main` moved once more before this record closed:
`f115ee4771` and what it brought,
which is issue 6853's round and the taskless namespace walk's measurements,
none of them a file this round wrote and none of them one of the three that conflicted.
The merge,
`357b121162`,
conflicted nowhere and took 17 paths,
all of them other rounds'.

On a fourth machine of this round's prefix (`vf-r4`,
destroyed):

- `native:rented:check`,
  exit 0,
  `Finished dev profile in 1m 50s`
  (`third-merge-check-2026-12-01T22-10-00.txt`);
- `native:rented:test` over the modules this round's three controls live in,
  and the whole `source_guard` module,
  `--no-fail-fast`:
  300 tests run,
  300 passed (`third-merge-test-2026-12-01T22-25-00.txt`).
  This round's three controls are among the ones that passed:
  `a_namespace_nothing_holds_refuses_with_the_slot_the_standing_plan_and_the_way_back`,
  `a_caller_record_the_kernel_stops_answering_is_refused_with_the_state_of_the_slot`,
  and `the_refusal_of_a_half_no_count_ends_says_the_reason_then_the_state`.
- clippy and the format check were not run again on this tree.
  The merge changed no file of the crate this round's branch touches,
  and no line the checks above compile,
  and `clippy` and `format:rust -- --check` both answered exit 0 on the tree before it
  (`second-merge-clippy-2026-12-01T21-40-00.txt`,
  `second-merge-format-check-2026-12-01T21-45-00.txt`).

## Step 8: what was not verified, what was chosen outside the brief, and what was not run

Not verified:

- the sentences as a person reads them at a live terminal,
  because no guest of this round ran a real two-force removal against a real pool;
  every control of this round drives the release's own format strings through the act's own builders;
- the guest arms,
  which return at once outside a guest;
- the executable's own target,
  which this round did not run whole:
  it changed no line of a binary control,
  and the sample named above is the only place there that reads these words.

Chosen outside the brief:

- to mend `removal_command_path_tests.rs`,
  two lines of another round's file,
  because the crate does not compile without it and no round owns that file now.
  Way not taken:
  leaving it and reporting a tree that cannot be built.
  Cost:
  one file outside the section's list,
  two lines,
  and this paragraph.
- to state the state in each caller of the read of the holders rather than in the read.
  The way taken and the way not taken are under Step 3,
  with what each costs.

Not run,
and why:

- `native:rented:test:binary`,
  because this round changed no line of that target's release code;
- a whole-library run,
  because the plan gives a round the modules it touched and no whole container gate;
- the two controls a rented machine cannot run (`subvolume::fs_kind` and `taskless_namespace_walk`),
  which are this workstation's and are outside this round's subject.

Nothing of this round is left running:
no process,
no `systemd-run` unit,
no container and no guest.
The only processes that still carry this branch's name are the driver's own,
the launcher that started this run,
and they are not the round's.
The workstation's own pool was opened by nothing of this round,
no mount was made and no service manager was asked.
