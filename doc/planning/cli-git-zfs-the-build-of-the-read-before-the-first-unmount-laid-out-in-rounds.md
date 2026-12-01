# The build of the read before the first unmount, laid out in rounds that share no file

## Status

Unapproved and non-final:
the owner declares completion.
This page is a plan and builds nothing:
it changes no source file and no test.
It was written by a Pi run at 2026-12-01T06:40:13-05:00,
read at `main`'s `e348b80d20` (2026-12-01T06:38:06-05:00),
with that commit merged into this branch and nothing of the wrapper's removal changed between the merge
`44ceb5511f` and it
(checked by the `git diff --stat` under "What the last merge already built").

What it does:
it takes the seven pieces of the design page's section "What an answer unlocks",
says for each what the merge `44ceb5511f` already built of it and what is left,
and lays the rest out as 18 rounds.
Each round names one thing it builds,
the files it changes and the files it must not,
the controls that show it red first,
whether it needs a guest with a ZFS pool or only the crate's fixtures,
and the merges it waits for.
It places the six findings of the read of `0.6.1-alpha.59` among those rounds,
and it writes out the four points the owner's answer of 2026-12-01 left open,
each as a question with options,
examples and a ranking.

What it does not do:
it decides none of those four points,
it builds no round,
and it runs no build,
no test and no guest.
Every statement about the build is read from the source at `e348b80d20` and marked with the file it came from.

## What a person needs to follow this page

Three records decide what the build is:

- The answer,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
  (the "wrapper" record below),
  its section "When a two-force removal looks for the processes that stop the clone's own unmount:
  the owner's answer" (`:4667-4711`),
  where the owner chose the option labelled `A: read before the first unmount`.
- The order that answer gave earlier the same day,
  "The order of a two-force removal (issue 6793)" (`:4167-4212`),
  whose two answers are "Refuse first" and "End it before the plan".
- The design page,
  `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md`
  (the "design page" below),
  whose "What an answer unlocks" (`:2563-2605`) is the list this plan's rounds follow.

The reader whose findings this plan places is
`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-the-removal-and-what-ends-processes.md`
(the "release read" below).

A removal of a slot that lives on a ZFS clone has two halves a person can meet:
the refusals it makes from reads,
and the endings of the processes that keep the clone from unmounting.
Two forces (`--force --force`) are what let it end anything at all.
A holder in this page's sense is a process of this account whose working directory,
root,
open file,
running program or mapped file lies inside the clone,
or one whose mount namespace holds a copy of the clone's mount.

## What the last merge already built

`44ceb5511f` (2026-12-01T06:22:17-05:00) merged the branch for issue 6793,
which built the owner's "Refuse first" for the refusals a *scan* can prove.
Nothing of the removal's files changed between that merge and `e348b80d20`:

```sh
# in the worktree, at e348b80d20
git diff --stat 44ceb5511f HEAD -- \
  package/git-policy/cli/src/native/worktree_clone_forced_removal \
  package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan \
  package/git-policy/cli/src/native/binary package/git-policy/cli/e2e
# no output
```

A merge after that commit changed one of those files,
`the_never_end_set_tests.rs`,
for the controls of a round that pins what an empty own-group path spares:
`b04c3fba2c`,
which is `main` at 2026-12-01T07:24:36-05:00:

```sh
# in the worktree, at that merge
git diff --stat e348b80d20 HEAD -- \
  package/git-policy/cli/src/native/worktree_clone_forced_removal \
  package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan
.../the_never_end_set_tests.rs | 250 +++++++++++++++++++++-
 1 file changed, 246 insertions(+), 4 deletions(-)
```

This page was read before that merge,
no statement in it rests on that file,
and no round here writes it,
so the plan stands as read and its waves are unchanged.

Each piece below is one bullet of the design page's "What an answer unlocks",
quoted where it is short,
with what is on `main` and what is left.

### The account's path-holder read

The design page asks for "working directories,
open files,
`exe`,
`map_files`,
roots,
thread working directories and bound sockets of this account's processes in this command's own namespace,
which no release code makes today" (`:2569-2576`).

Built:
a read of the tasks of the *other* mount namespaces a scan named,
`src/native/worktree_clone_forced_removal/the_live_process_table.rs`
(`TheProcessesOf`'s answer,
the tasks of one namespace) over `the_tasks_a_holder_namespace_has.rs` (`why_this_task_holds`),
which reads each task's `cwd`,
`root`,
`fd/*` and `maps`
and answers `TaskHolds::Holds` with a `HowItHolds`;
the merge moved the refusal half of that read into `the_tasks_the_act_weighs.rs`
(`the_tasks_the_act_weighs`),
so it can be asked before the plan as well as after it.

Left:
the command's own namespace.
The scan does read it and keeps it apart
(`clone_holder_scan/holder_scan.rs`,
the `own_mounts` field,
filled where `is_own`),
and `worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs`
(`the_holder_lines`) prints such a mount as "this process's own namespace holds it at",
but the row builder every weighing uses,
`worktree_clone_removal_proof_and_plan/the_scan_as_the_arm_asks_about_it.rs`
(`the_holders_the_scan_named`),
walks `scan.holders` alone,
so no own-namespace mount becomes a row any read weighs.
Left with it:
`exe`,
`map_files`,
a thread's own working directory under `/proc/<pid>/task/*/cwd`,
a bound socket,
and any enumeration of this account's processes by the command's own namespace at all.
The last is why a shell standing in the clone still stops the removal at the unmount:
`worktree_clone_removal_proof_and_plan/removal_completion.rs` carries the sentence and the comment that say so.

### The weighing against the two sets

Built:
two halves,
kept apart on purpose.
`the_tasks_the_act_weighs.rs` decides what each read proves and refuses a holder of a kind no ending frees
(`holder_endings.rs`,
`HolderKind`),
and `the_weighing_the_act_makes.rs`
(`the_weighing_the_act_makes`,
`AHolderTheActWeighed`) adds the never-end set's half,
read from the command's own record and unit,
which is why it runs only where the plan is.

Left:
nothing of the weighing itself,
and one placement.
The read before the unmount asks only the first half
(`the_refusals_before_the_clone_leaves_its_slot.rs`,
`the_refusals_of_one_read`),
and it sits after the lock answer,
the lineage proof and the bookmark rule,
because it is called from `removal_entry.rs` (`enter_the_removal_over`) and `removal_resume.rs` (`adopt_the_removal`) after `prepare_the_removal_over_a_plan` returned.
The session's adopted point puts the read before the deletion of a person's lock
(wrapper record,
"Points of the unmount question's draft taken by the session,
with the owner's veto open").

### The endings in place

Built:
the signal stage and the lines for the tasks of another mount namespace,
`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs`
(`end_here`),
over `blocker_end.rs`
(`end_the_holders_the_request_names`,
a `pidfd` pin proved by number and start time,
`SIGTERM`,
the wait,
`SIGKILL`,
the wait),
asked by `the_act_the_removal_asks_for.rs` after the plan.

Left:
every ending this removal makes before its plan,
and every ending of a holder the command's own namespace shows,
which no read names today.

### A pre-plan process made by starting the wrapper again

Built:
nothing of it.
The only child is `the_childs_act.rs` (`detach_the_act`) over `the_detached_child.rs` (`detach`),
a `fork` of the running command,
made after the plan,
with no word a person can type.

Left:
the whole piece:
a word that starts the wrapper again,
the claim taken over,
the caller recorded,
the refusal to repeat itself,
and the child's own body.

### One report line for each ending before the plan

Built:
the line form itself,
`the_acts_shapes_and_endings.rs` (`the_line_of_one_ending`),
which says what was ended,
in which namespace,
through which read,
and with what result.
It is printed in the removal's report after the plan,
and the detached child files it among the lines of its act
(`the_childs_act.rs`,
`make_the_childs_answer`).

Left:
the point in the order at which such a line is printed when the ending happened before the plan,
and the words a person reads there,
which the owner's answer left open.

### A reader keyed on something other than the plan

Built:
nothing of it.
Every reader starts from the destruction plan:
`worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs`
(`the_failed_acts_line`,
`the_failed_acts_line_beside_a_plan_file`,
`the_failed_acts_line_of_a_slot`),
and `answers_this_plan` matches a receipt to the plan's own unmount nonce and prints only for an outcome that is not
`done`.

Left:
the whole piece,
plus where a start before any plan records what it is,
because the plan is the only state these readers have today.

### The read at both places the removal asks for an unmount, and its refusals

Built:
both call sites and the refusals a scan can prove.
`removal_entry.rs` (`enter_the_removal_over`) and `removal_resume.rs` (`adopt_the_removal`) call
`worktree_clone_removal_proof_and_plan/the_holder_refusals_before_the_unmount.rs`
(`refuse_the_holders_a_read_sees_before_the_unmount`),
which asks the arm's `before_the_clone_leaves_its_slot`
(`foundation/the_holders_a_forced_removal_hands_over.rs`),
which is `worktree_clone_forced_removal/the_refusals_before_the_clone_leaves_its_slot.rs`
(`the_refusals_before_the_clone_leaves_its_slot`):
a blind scan,
the unit guard,
a record this account may not read,
a locked holder that is the account's own manager's unit,
and a holder of a kind no ending frees.
Each refusal carries the state it leaves,
`the_refusal_sentences.rs` (`what_the_removal_has_changed`,
`NothingYet`),
and the stop's own sentence,
`removal_stop_sentences_for_the_holders.rs`.

Left:
the same at both places for the holders of this account's own namespace,
and the placement before the lock answer.

### What no round of this plan builds

A holder only root can read:
another account's task or a system unit's.
The records decide that such a holder is ended through the installed root handler as a later stage
(design page,
"The root handler ends the holders only it can read,
as a later stage"),
and no such read exists,
so no round here has one to call.
The read of this account's processes is what this plan builds.

## The rounds

### How to read a round

The rounds are named for their one thing,
and each says six things:

- what it builds,
  in the design page's and the answer's own terms,
  with the path and section they come from;
- the files it changes,
  which for a round that adds a release file includes the folder's `mod.rs`,
  because a new source file needs its line there,
  and for a round that adds only a test file includes no `mod.rs`,
  because each test file is declared by the `#[path]` attribute of the file whose name it carries;
- the files it must not touch,
  which is where another round's lines are;
- the controls that show it,
  each of which is red before the round's own change and green after it;
- whether it needs a guest with a file-backed ZFS pool (`mise run //package/git-policy/cli:e2e:forced-act`
  and its siblings) or only the crate's fixtures
  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`);
- the rounds it waits for,
  named by their labels,
  because a merge is what a round can wait for.

Every round that changes Rust runs the four checks that package requires before it ends:
`mise run //package/git-policy/cli:native:rented:check`,
`:native:rented:clippy`,
`:native:rented:test` and,
where it touches the binary's own tests,
`:native:rented:test:binary`,
on a machine it rents and destroys
(`doc/how-to-write-this-packages-code-and-tests.md`,
"One round's check,
clippy and tests run on a rented machine"),
with `native:clippy` and the feature variant of any line it touched behind a feature name.
A round runs the modules it touched and no whole container gate.
A round that writes a sentence a person reads shows the sentence's control red first,
as the crate asks ("Show that a guard works").

### Round A1: the size of the read is measured

- Builds:
  the fourth point the answer left open,
  "the size of the read,
  which is not measured" (wrapper record `:4698-4699`),
  as a fact:
  how long one pass of the read the design page names (`:2569-2576`) takes over this account at rest,
  what its parts cost (the enumeration,
  `cwd`,
  `root`,
  `fd`,
  `exe`,
  `maps`,
  the thread directories),
  and how many processes and descriptors it reads.
- Changes:
  a new record,
  `package/git-policy/cli/doc/the-size-of-a-two-force-removals-holders-read-2026-12-01.md`,
  holding the method,
  the arms,
  the numbers and their spread.
  No source file and no test.
- Must not touch:
  any file another round here changes.
- Controls:
  one arm over this account and one over a fixture tree of a known number of processes,
  each read twice in alternating rounds so the spread is measured on unchanged input,
  and one arm with the `maps` step taken out,
  which must be measurably cheaper,
  so the parts are told apart rather than summed.
  The numbers are reported as a ratio to the alternating control arm,
  never as an absolute time alone.
- Guest or fixtures:
  neither.
  It reads this machine's `/proc` and opens no `/dev/zfs`.
- Waits for:
  nothing.

### Round A2: the four open points go to the owner whole

- Builds:
  nothing the build calls;
  a question,
  `doc/planning/cli-git-zfs-the-four-open-points-of-a-two-force-removals-read.md`,
  holding the four points of the wrapper record (`:4694-4699`) written out as this page's
  "The four points the answer left open" has them,
  with A1's measured size in the fourth.
- Changes:
  that one new page,
  `doc/planning/cli-git-zfs-the-four-open-points-of-a-two-force-removals-read.md`.
- Must not touch:
  `doc/decision/`,
  the design page,
  any source file.
- Controls:
  the page is put to a reviewer of another vendor than its writer before the owner sees it,
  as the records ask of a design before a question;
  every quotation in it is checked against its file by a script,
  and the script is kept beside the page's evidence.
- Guest or fixtures:
  neither.
- Waits for:
  A1.

### Round B1: the command refuses before it forks (finding M4)

- Builds:
  the refusal the release read's M4 names,
  made by the command before `detach_the_act` forks,
  which the owner's "Refuse first" asks for by its own words
  (wrapper record `:4189-4199`):
  a holder whose half of the never-end set is the account's manager,
  the first process,
  or a group above the requester's,
  is refused by the command itself,
  with the sentence that names it and the state the removal is still in,
  at the point where `the_act_the_removal_asks_for.rs` today decides `asks_the_child`.
- Changes:
  `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs`
  (the refusal,
  as a `pub(super)` function the act and the pre-plan arm both call)
  and `the_act_the_removal_asks_for_tests.rs` (its control).
- Must not touch:
  `the_acts_shapes_and_endings.rs`,
  `the_acts_shapes_and_endings_tests.rs`,
  `the_weighing_the_act_makes_tests.rs`,
  `the_tasks_the_act_weighs_tests.rs`,
  which round B2 holds;
  `mod.rs`,
  which round C1 holds.
- Controls:
  a holder list of one route holder and one manager-group holder through the arm's own builder,
  asserting that no child was started (no line,
  no pipe read,
  the child count unchanged) and that the command printed the refusal.
  Red first:
  today that list forks,
  prints the hand-over line and exits 1.
- Guest or fixtures:
  the crate's fixtures,
  with spawned children of the test's own.
- Waits for:
  nothing.

### Round B2: the child's own refusals are controlled (finding M5)

- Builds:
  the controls the release read's M5 names,
  and no release line:
  `the_acts_shapes_and_endings.rs` (`end_here`) is the guard `!(detached && half == SparedBy::RequesterUnit)`,
  and every control today passes `detached: false`,
  so the guard can be loosened to `!detached` with every test green.
- Changes:
  `the_acts_shapes_and_endings_tests.rs`,
  `the_weighing_the_act_makes_tests.rs` and `the_tasks_the_act_weighs_tests.rs`,
  adding a `detached: true` arm through `end_here`,
  and the three weighed refusals the read lists as untested
  (the locked unit of the account's own manager,
  an unreadable hold read,
  a blind record read).
- Must not touch:
  `the_acts_shapes_and_endings.rs`,
  whose guard and whose release lines this round reads and does not change,
  `the_childs_act_tests.rs`,
  which round B5 holds,
  and `the_never_end_set_tests.rs`,
  which a round running now writes for the empty own-group path it pins.
- Controls:
  each new control is shown red by loosening the guard it holds (`!detached`) or by removing the refusal it names,
  rebuilt,
  run and restored.
- Guest or fixtures:
  the crate's fixtures.
- Waits for:
  nothing.

### Round B3: the guest arm asserts what the weighing does (finding M6)

- Builds:
  the correction of the guest arm's third row.
  `src/native/binary/binary_zfs_removal_force_guest_holders_tests.rs`
  (the arm `zfs_removal_force_guest_a_holders_namespaces_arm`) requires a holder ended,
  exit 0 and the clone gone
  for a child in a private mount namespace that holds nothing through a path,
  which the weighing marks `DoesNotHold` and refuses.
  The arm is rewritten to assert what the weighing does,
  its `act-line` search is corrected to the sentence that exists now ("ended process"),
  and the README row that records the arm's result is re-taken at the arm's new commit.
- Changes:
  that guest test file,
  `package/git-policy/cli/e2e/README.md` (the row under "The typed command against a held clone,
  three shapes"),
  and `e2e/forced-act-guest.ts` where the arm's driver needs the same shape.
- Must not touch:
  any source file of `src/native/worktree_clone_forced_removal/`.
- Controls:
  the arm itself,
  red first against today's build (the holder is not ended,
  the exit is 1,
  the clone stands) and green when the arm asserts the refusal and the state.
- Guest or fixtures:
  a guest with a file-backed ZFS pool,
  through `mise run //package/git-policy/cli:e2e:forced-act`.
- Waits for:
  nothing.

### Round B4: the three refusals after the plan say what stands (finding M2)

- Builds:
  the sentence change the release read's M2 names,
  at the three sites it lists:
  `the_weighing_the_act_makes.rs` (a holder nothing shows to hold the clone),
  `the_act_the_removal_asks_for.rs` (a blind scan) and `the_acts_shapes_and_endings.rs` (a half the set never ends).
  Each says the clone has left its slot,
  that the plan stands,
  what was ended,
  and the way forward
  (`cancel-worktree-removal`),
  instead of "nothing else was changed".
- Changes:
  those three files,
  `the_refusal_sentences.rs` (a clause for this state,
  beside the two it holds),
  `the_weighing_the_act_makes_tests.rs`,
  `the_act_the_removal_asks_for_tests.rs`,
  `the_acts_shapes_and_endings_tests.rs`,
  `the_refusal_sentences_tests.rs`,
  and `removal_stop_sentences.rs` where the raw sentence is handed to a person.
- Must not touch:
  `the_act_the_removal_asks_for.rs` before B1 merges,
  which is why this round waits for it;
  `the_failed_acts_receipt_sentence.rs`,
  which round C7 holds.
- Controls:
  one control per site,
  each driving the refusal through the order and asserting the sentence names the unmounted clone,
  the standing plan and the command that puts it back.
  Red first:
  today all three say nothing was changed.
- Guest or fixtures:
  the crate's fixtures,
  with a plan the crate's own writer plants.
- Waits for:
  B1 and B2,
  whose test files it writes.

### Round B5: a detached removal keeps its report (finding M1)

- Builds:
  the loss the release read's M1 names.
  `removal_completion.rs` (`make_the_rest`) answers `TheRestOfTheAct::Done` and drops `TheRemovalDone`,
  and the child files only the act's own ending lines,
  so the report,
  the only trace of what a removal destroyed,
  is thrown away for a removed slot.
  The report travels to the child and is filed among its lines.
  The seam is a new method on `TheRestOfTheRemoval` with a default answer,
  so the six stand-in rests in other rounds' files need no edit.
- Changes:
  `src/native/foundation/the_holders_a_forced_removal_hands_over.rs` (the defaulted method),
  `src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs` (its live answer),
  `src/native/worktree_clone_forced_removal/the_childs_act.rs` (filing it),
  `the_childs_act_tests.rs` and `removal_completion_forced_arm_tests.rs` (the controls).
- Must not touch:
  `the_detached_child.rs` (round B6),
  `the_acts_shapes_and_endings_tests.rs` (round B2).
- Controls:
  a control that detaches over a removal with a bookmark and a blocked origin cleanup and asserts the lines
  file holds the report's text.
  Red first:
  today it holds only the endings.
  With the same control,
  one asserting the printed report of a removal that finished in the command is unchanged.
- Guest or fixtures:
  the crate's fixtures.
- Waits for:
  nothing.

### Round B6: the parent's wait for the child's first line has a bound (finding M8)

- Builds:
  the defect the release read's M8 names.
  `the_detached_child.rs` (`detach`) reads the child's first line with a blocking read and no deadline,
  and the child runs `take_claim_over` and `now_iso` before it writes that line,
  so a claim folder that blocks the takeover,
  or a slow fsync,
  leaves the command holding the terminal and the claim.
  The read gets a deadline from the crate's own window constants
  (`forced_arm_numbers.rs`,
  `TimeoutWindow`),
  and a child that says nothing within it answers a refusal that names the step and the state.
- Changes:
  `the_detached_child.rs` and `the_detached_child_tests.rs`.
- Must not touch:
  `the_childs_act.rs`,
  whose texts and refusals round B5 holds.
- Controls:
  a control whose claim folder blocks the takeover and asserts the command answers by a deadline rather than waiting.
  Red first:
  today the command waits until the test's own deadline ends it.
  A control that a child writing its line promptly is unaffected.
- Guest or fixtures:
  the crate's fixtures,
  with the blocking folder among them.
- Waits for:
  nothing.

### Round C1: the path holders of the command's own namespace are read

- Builds:
  the first piece of the design page's list (`:2569-2576`):
  this account's processes whose working directory,
  root,
  open file,
  running program (`exe`),
  mapped file (`map_files` and `maps`),
  thread working directory,
  or bound socket lies inside the clone,
  found in the command's own mount namespace,
  which no release code names today.
  It answers rows in the act's own shape (`AHolderTheScanNamed` is not it:
  those are namespaces),
  so the arm can weigh them without a second vocabulary.
- Changes:
  two new files,
  `src/native/worktree_clone_forced_removal/the_path_holders_in_the_commands_namespace.rs` and
  `the_path_holders_the_commands_namespace_has.rs`,
  `the_path_holders_in_the_commands_namespace_tests.rs` and `the_path_holders_the_commands_namespace_has_tests.rs`,
  `src/native/worktree_clone_forced_removal/mod.rs` (their lines,
  and the module doc's list),
  and `src/native/testing/items_nameable_from_outside_release.txt` where a name is published to the binary's tests.
- Must not touch:
  `the_tasks_a_holder_namespace_has.rs`,
  `the_live_process_table.rs` and `the_tasks_the_act_weighs.rs`,
  whose reads it may call and not change,
  and `the_act_the_removal_asks_for.rs`,
  which round B1 holds.
- Controls:
  one control per shape over a fixture `/proc` tree (a working directory,
  a root,
  an open descriptor,
  an `exe`,
  a mapping,
  a thread's own working directory),
  one for each exclusion (another account's process,
  a same-account process in another namespace,
  a process that holds nothing),
  and one for a bound socket.
  The socket control is settled first by a guest arm that asks whether a bound socket refuses an unmount at all:
  if it does not,
  the round records that and reads no sockets,
  because a read of a holder that no unmount refuses would end a process nothing needs ended.
  Each read-only control is shown red by removing the one read it names.
- Guest or fixtures:
  the crate's fixtures;
  one guest arm with a file-backed pool for the socket question only.
- Waits for:
  nothing.

### Round C2: the holders in place are ended before the plan

- Builds:
  the third piece of the list (`:2579-2580`),
  "the endings in place,
  which the act already makes for another namespace's tasks",
  for the rows round C1 names:
  the pin,
  `SIGTERM`,
  the wait,
  `SIGKILL` and the wait of `blocker_end.rs`,
  asked before the plan,
  with the never-end set's two halves weighed,
  a holder it may not end refused with the sentence that says nothing was ended,
  and one line for each ending it makes.
  The line reuses the act's own ending sentence,
  because the owner's second open point is the words of a line for an ending before the plan,
  and a sentence this build already prints is not a new decision
  (round C8 rewrites it if the answer asks for other words).
- Changes:
  `src/native/worktree_clone_forced_removal/the_path_holders_the_command_ends.rs`,
  `the_path_holders_the_command_ends_tests.rs`,
  `the_lines_of_the_endings_before_the_plan.rs` (where a pre-plan ending's line is built),
  `the_lines_of_the_endings_before_the_plan_tests.rs`,
  `src/native/worktree_clone_forced_removal/mod.rs`,
  and `src/native/testing/items_nameable_from_outside_release.txt`.
- Must not touch:
  `the_acts_shapes_and_endings.rs` and `blocker_end.rs`,
  which it calls and does not change,
  and `the_act_the_removal_asks_for.rs`.
- Controls:
  an ending of a fixture holder through the pin,
  with the line it printed;
  a refusal of a holder the set spares,
  with the sentence and the state;
  a holder that outlasts `SIGKILL`;
  a holder whose pin cannot be proved,
  which is never signalled.
  Each is shown red against the tree with its own change reverted.
- Guest or fixtures:
  the crate's fixtures,
  with children the test starts and ends on every path.
- Waits for:
  C1.

### Round C3: the removal is handed to a new program before the plan

- Builds:
  the fourth piece (`:2581-2585`):
  a pre-plan process made by starting the wrapper again,
  with a hidden word naming the slot,
  the forces and the caller's recorded identity;
  the claim taken over before anything else;
  the caller recorded;
  a refusal to repeat itself;
  and the child's own body,
  which is the same order the command runs
  (`removal_command_path.rs`,
  `complete_the_bound_clones_removal`),
  now under the claim it took over.
  The design page adopts the start-again shape over a `fork`
  ("What this page chose that the brief did not decide"),
  with the build's own note on why (`the_detached_child.rs`'s module doc).
- Changes:
  `src/native/worktree_clone_removal_proof_and_plan/the_start_before_the_plan.rs`,
  `the_start_before_the_plan_tests.rs`,
  `src/native/worktree_clone_removal_proof_and_plan/mod.rs`,
  `src/native/foundation/the_holders_a_forced_removal_hands_over.rs` (the seam the order asks it through),
  the wrapper's own word grammar
  (`src/native/invocation/management_arguments.rs` where a word is spelled,
  and `src/native/invocation/management.rs` where it is routed),
  and `src/native/main.rs` where the word is dispatched.
- Must not touch:
  `src/native/worktree_clone_forced_removal/`,
  which rounds C1,
  C2 and C4 hold in turn,
  and `the_failed_acts_receipt_line.rs`,
  which round C7 holds.
- Controls:
  the word starts the child and it takes the claim over (the claim's file names it and its moment);
  a second start of the same slot is refused before any signal;
  the child outlives a parent that ends at once;
  the word with a slot it does not know is refused;
  and a start whose claim was taken by another command stops before it acts.
  Each is red first,
  because no such word exists today.
- Guest or fixtures:
  the crate's fixtures for the word and the claim,
  and the binary's own test target (`native:rented:test:binary`) for the start of the built program.
  No guest.
- Waits for:
  B5 (the same seam file).

### Round C4: the arm weighs, ends and hands over before the plan

- Builds:
  the seam the order asks,
  and the design page's own trigger:
  the read of round C1,
  weighed against the never-end set and against the command's protected set,
  the endings of round C2 made in place,
  the hand-over of round C3 for a holder the command may not end
  (its own session leader,
  an ancestor,
  or a task of the unit that asked),
  and the command's own refusals from round B1 where the child cannot help,
  all before the plan,
  with nothing ended before the last refusal this removal can make from a read.
- Changes:
  `src/native/worktree_clone_forced_removal/the_holders_the_command_ends_before_the_plan.rs`,
  `the_holders_the_command_ends_before_the_plan_tests.rs`,
  `src/native/worktree_clone_forced_removal/mod.rs`,
  and `src/native/foundation/the_holders_a_forced_removal_hands_over.rs` (the arm's method for this question,
  beside `before_the_clone_leaves_its_slot`).
- Must not touch:
  `the_act_the_removal_asks_for.rs` (it calls round B1's function and does not change it),
  `removal_entry.rs` and `removal_resume.rs`,
  which rounds C5 and C6 hold.
- Controls:
  a route holder ends in place and the removal goes on;
  a protected holder goes to a new program and the command exits 1 after that program's first line;
  a manager-group holder is refused by the command (round B1's control,
  re-asked through this arm);
  a blind read refuses with nothing ended;
  and a removal that nothing holds starts no child and pays the read.
  Red first:
  the arm does not exist,
  and each control's subject is asserted against a tree where its call is taken out.
- Guest or fixtures:
  the crate's fixtures.
- Waits for:
  C2 and C3.

### Round C5: the entry asks the read before the lock answer and the unmount

- Builds:
  the two placements the session adopted
  (wrapper record,
  "Points of the unmount question's draft taken by the session,
  with the owner's veto open"):
  the read sits before the deletion of a person's lock,
  and it sits before the one unmount request this entry makes,
  at the fresh entry
  (`removal_entry.rs`,
  `prepare_the_removal_over_a_plan` and `enter_the_removal_over`).
  The shared preparation takes the two seams it needs and asks the read after the add's binding record is read and
  before `the_locks_answer`,
  so a refusal at the read leaves the lock where a person put it.
- Changes:
  `removal_entry.rs`,
  `removal_entry_tests.rs`,
  and the one constructor of `ThePreparedInputs` in `removal_resume.rs`,
  which the wider shape forces.
- Must not touch:
  the rest of `removal_resume.rs`,
  which round C6 owns after this one merges,
  and `removal_entry_unmount_and_plan.rs`,
  whose order this round leaves exactly as it is.
- Controls:
  a removal with a person's lock on the registration and a read that refuses:
  the lock still stands
  (red first:
  today the lock is deleted before any read);
  a removal that nothing holds pays the read and reaches the staging folder afterwards;
  a refusal at the read leaves no staging folder and no plan.
- Guest or fixtures:
  the crate's fixtures.
- Waits for:
  C4.

### Round C6: the resumed path asks the read before its own unmount

- Builds:
  the same at the resumed entry
  (`removal_resume.rs`,
  `adopt_the_removal`),
  which asks the handler a second unmount over a plan that stands:
  the read,
  the endings and the hand-over run there too,
  before that request,
  and the plan is not rewritten while a holder the read refuses stands.
- Changes:
  `removal_resume.rs` (its body after the shared preparation) and `removal_resume_tests.rs`.
- Must not touch:
  `removal_resume_live_intent.rs`,
  whose refusals the read leaves as they are,
  and `removal_entry.rs`.
- Controls:
  a resumed removal whose holder refuses ends nothing and does not rewrite the plan;
  a resumed removal whose route holder stands hands over and exits 1;
  the plan's nonce after an adoption is still the request the receipt answers.
  Red first by taking the call out.
- Guest or fixtures:
  the crate's fixtures.
- Waits for:
  C5.

### Round C7: a person learns how a handed-on removal came out

- Builds:
  the sixth piece (`:2588-2590`),
  "a reader that tells a person how a removal handed on before its plan came out,
  keyed on something other than the plan",
  and the owner's third open point,
  once answered.
  The reader a command already uses
  (`the_failed_acts_receipt_line.rs`) gains a path that starts from the slot's claim and the start's own record
  instead of the plan,
  matches the receipt and the lines by the start's nonce,
  prints the report of a start that finished,
  and prints the lines and the sentence of a start that stopped,
  at each command this repository forwards that reads a slot.
- Changes:
  `src/native/worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs`,
  `the_failed_acts_receipt_line_tests.rs`,
  `src/native/worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_sentence.rs`,
  `the_failed_acts_receipt_sentence_tests.rs`,
  `src/native/worktree_clone_removal_finish_pass/pass_over_the_plans.rs`,
  `src/native/worktree_clone_add_route/add_plan_stop.rs`,
  `src/native/worktree_clone_cancel_and_settle_commands/a_cancel_command_answered.rs`,
  `a_settling_command_answered.rs` and `the_receipt_of_a_failed_act_a_word_says.rs`.
- Must not touch:
  `the_start_before_the_plan.rs`,
  whose record shape it reads and does not change,
  and `the_childs_act.rs`,
  which round B5 holds.
- Controls:
  a failed start's answer prints at `git worktree add`,
  at the finish pass,
  at the cancel word and at the settling word,
  once per command and again on the next,
  as the plan's reader does today;
  a finished start prints its report;
  a slot with no start's record prints nothing;
  a start's record from another clone's GUID is not read as this slot's.
  Red first:
  today every reader starts from the plan and this state has none.
- Guest or fixtures:
  the crate's fixtures,
  with the account's own record folder among them.
- Waits for:
  C3 and B5.

### Round C8: the line for an ending before the plan says what the owner decided

- Builds:
  the second point the answer left open (`:4695`),
  as the owner decides it:
  the words of the line the removal prints for an ending it makes before its plan,
  which today are the act's own sentence reused.
- Changes:
  `src/native/worktree_clone_forced_removal/the_lines_of_the_endings_before_the_plan.rs` and
  `the_lines_of_the_endings_before_the_plan_tests.rs`.
- Must not touch:
  `the_path_holders_the_command_ends.rs`,
  which builds the ending and calls this file.
- Controls:
  one control per clause of the answered words,
  with the sentence quoted from the answer in the control,
  red first against the tree that still holds the act's sentence.
- Guest or fixtures:
  the crate's fixtures.
- Waits for:
  C2 and the owner's answer to round A2's second point.

### Round D1: the typed command meets a handed-on removal

- Builds:
  the end-to-end record the release read's M6 shows nothing of today:
  a shell standing in the clone,
  which holds it through the command's own namespace,
  typed at `git worktree remove --force --force <slot>` in a guest,
  which hands the removal to a new program,
  exits 1 with its line,
  and whose new program ends the shell and finishes the removal,
  with the next command printing the outcome.
  It is the arm the design page's option A describes under "What the person sees".
- Changes:
  a new guest test file beside the existing arms
  (`src/native/binary/`),
  `binary_tests.rs` where the folder's test modules are listed,
  `package/git-policy/cli/e2e/README.md` (the row it records),
  and `e2e/forced-act-guest.ts`.
- Must not touch:
  any release source file.
- Controls:
  the arm itself,
  red first against today's build (status 1 with the cancellation and the shell alive),
  and the same arm at a slot nothing holds,
  which must pay the read and finish in the command.
- Guest or fixtures:
  a guest with a file-backed ZFS pool.
- Waits for:
  C5,
  C6,
  C7 and B3.

### Round D2: the package's words say what the build does

- Builds:
  the documentation of every step the rounds above changed,
  in `package/git-policy/cli/README.md` and `SPEC.md`:
  the order the removal now takes,
  the read it makes and what it reads,
  the two ways it can hand a removal on,
  what a person reads at each,
  and the statuses.
  It changes no behaviour.
- Changes:
  `README.md`,
  `SPEC.md`,
  and the module docs a round left naming an order that has moved.
- Must not touch:
  any control file,
  and `the_failed_acts_receipt_line.rs`'s doc,
  which round C7 wrote.
- Controls:
  none of its own;
  each sentence it writes names the file and function that makes it true,
  and the package's Markdown lint and a rendered read are its check.
- Guest or fixtures:
  neither.
- Waits for:
  every round above.

## The order, and what may run beside what

The rounds fall into seven waves.
A wave may run whole at once,
and no round of a wave is a prerequisite of another round of the same wave.

- Wave one:
  A1,
  B1,
  B2,
  B3,
  B5,
  B6,
  C1.
- Wave two:
  A2,
  B4,
  C2,
  C3,
  C7.
- Wave three:
  C4.
- Wave four:
  C5,
  C8.
- Wave five:
  C6.
- Wave six:
  D1.
- Wave seven:
  D2.

The one place where a wave's members touch one file in turn is C5 and C6,
which both change how the shared preparation is called:
C5 widens `ThePreparedInputs` and with it the one constructor inside `removal_resume.rs`,
and C6 owns that file afterwards.
They are in different waves for that reason and not for a reason of subject.

A round whose wave has come may start as soon as every round it names under "Waits for" has merged,
which is what lets C2 start while C7 builds,
and lets D1 start only when the removal it types can hand itself on and say so afterwards.

## Where the six findings of the read of 0.6.1-alpha.59 go

The release read lists eight findings.
Two are being mended by rounds already running,
and their rounds are not this page's:

- M3,
  the hand-over line's reason,
  which is printed for a holder that is only in the command's own group:
  a round is running,
  as the brief for this page says,
  and it rewrites `the_childs_act.rs`'s three sentences
  (`the_line_naming_a_child`,
  and the two refusals of `detach_the_act`).
  Round C3 must not touch that file,
  and round C7's texts quote it only after M3's merge.
- M7,
  the package's words on two forces:
  a round is running,
  as the brief for this page says,
  and it rewrites `README.md`,
  `SPEC.md` and the module docs that contradict the code.
  Round D2 writes the passages for the new order only,
  after both have merged.

The other six are rounds of this plan:

- M1,
  a detached removal that finishes drops its report:
  round B5.
  It is not folded into a build round because the report is lost for a removal that finishes today,
  with no pre-plan child involved.
- M2,
  three refusals that say nothing else was changed after the unmount and the plan:
  round B4.
  It is its own round because the three sites are the act's and the weighing's,
  and the build rounds here add new sentences rather than rewrite those.
- M4,
  a refusal the command could make before it forks:
  round B1.
  It is its own round because round C4 calls exactly this refusal,
  and a refusal written inside a build round would arrive after the arm that needs it.
- M5,
  no control runs the child's own refusals:
  round B2.
  It is its own round and changes no release line,
  so it may run beside a round that changes those files' code.
- M6,
  a guest arm that asserts behaviour the weighing no longer has:
  round B3.
  It is its own round because it needs a guest,
  and every other round here needs none or one arm.
- M8,
  the child takes the claim over before its first line and the parent waits with no bound:
  round B6.
  It is its own round because the bound is on `the_detached_child.rs`,
  which no build round here changes,
  and because a builder of round C3 would otherwise change that file while chasing the same hang.

## The four points the answer left open

The wrapper record's own list is:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4694-4699 -->
```text
- the words of the line the command prints when it hands a removal on before any plan stands;
- the words of the line for an ending the removal makes before its plan;
- how a person learns how a removal handed on before any plan came out,
  which the question called separate work;
- the size of the read,
  which is not measured.
```

Each is written out below as a question with its options,
and each says first which rounds can be built without it.

### The first point: the words of the line for a removal handed on before any plan

The wrapper record (`:4694`) asks for it,
and no other record decides it.

- Rounds that can be built without it:
  every round but C8's subject,
  and C3's printing of this line.
  C3,
  C4,
  C5 and C6 build the hand-over itself and can be built and shown green with the line's place held by a
  sentence that is not shipped.
- Rounds that cannot land without it:
  C3,
  C4,
  C5,
  C6,
  C7,
  D1 and D2,
  because each prints or quotes this line,
  and a line whose words the owner has not chosen must not ship.
  So this answer is needed before wave two's C3 merges,
  and round A2 asks it first.
- Rounds that cannot even be built without it:
  none.

#### The context a person needs

A removal of a worktree on a ZFS clone ends the processes that hold the clone so that it can unmount.
One class of holder cannot be ended by the command that a person typed:
the command's own shell,
its session leader and its ancestors,
because ending them ends the program doing the work and the terminal it prints into.
The project decided that such a holder is ended by a second program,
the wrapper started again,
and that the first command hands the removal to it and exits
(design page,
"Option A:
before it asks for the first unmount",
and the wrapper record's answer).
What the first command prints at that moment is one of the four things the owner has not chosen.
Today there is no such moment at all:
a command that cannot finish a removal prints a cancellation and exits 1,
and its child exists only after the plan
(`the_childs_act.rs`,
`the_line_naming_a_child`).

#### Option 1: the act's hand-over sentence, corrected

How it works:
the sentence the build prints for today's hand-over is the starting text,
with the clauses that would be false removed (that the clone has already left its slot,
that the plan stands,
that the status is 0),
and three things named:
the process and its session that took the removal over,
the fact that nothing has been changed yet,
and where a person reads how it came out.
Example,
with the real sentence's marks filled by a real invocation:

```text
two forces were given, and a holder is this command's own shell, its session leader or one of its ancestors, so the
removal of the slot `.claude/worktrees/one` (pool/checkout/.claude/worktrees/one) went on in a child of its own session
(process 42118, session 42118, group 42118).
Nothing has been changed yet: the clone is still mounted at its slot, no destruction plan stands, and no process has
been ended. That child ends those holders and makes the rest of the removal, and files its answer where the next command
at this slot reads it.
This command ends here with status 1 and says nothing further.
```

What it changes for good:
one sentence shape for both hand-overs,
the one after the plan and the one before it,
so a person who has read one reads the other.
What it gives up:
the two states are not told apart by the sentence's shape,
only by its second line,
so a reader skimming three lines can mistake "nothing has been changed" for "the clone is gone".
The first line also has to carry a holder description that is true of three different causes.

#### Option 2: two sentences, one for the process and one for the state

How it works:
the first line names the process,
its session and the status,
in the shortest form the build can print;
the second line is the state paragraph,
and is chosen from the two states the removal can be in,
which is the shape `what_the_removal_has_changed` already has
(`the_refusal_sentences.rs`,
`NothingYet` and `TheCloneLeftItsSlotAndAPlanStands`).
Example:

```text
two forces were given, so the removal of `.claude/worktrees/one` went on in a child of its own session: process 42118,
session 42118, group 42118. This command ends here with status 1.
Nothing has been changed yet: the clone is still mounted at its slot, no destruction plan stands, and no process has
been ended. The next command at this slot says how the removal came out.
```

What it changes for good:
the state is one function's sentence for both hand-overs,
so the two cannot drift,
and a person who has read either state reads the same words next time.
What it gives up:
the sentence no longer says in one breath what the child will do,
which is the only place a person learns that their shell is the thing that has to go.

#### Option 3: the cancellation's own form, with the child named

How it works:
the sentence a person meets today for a clone a holder blocks is kept
(`the_cancelled_removal.rs`,
the sentence the recorded run in a guest quotes),
and one clause is added naming the process that went on.
Example:

```text
removal of `one` cancelled itself: the clone's unmount was blocked by a holder in another session, so nothing was
destroyed and every snapshot survives. The clone is mounted at its slot.
The rest of this removal went on in a child of its own session (process 42118), because the holder is this command's
own shell or one of its ancestors.
```

What it changes for good:
nothing:
a person who has met the cancellation meets it again,
and a script that matches on it keeps matching.
What it gives up:
the word "cancelled" is false of a removal that is still going on,
and the sentence's first clause names a cause ("blocked by a holder in another session") that is no longer the reason
the command stopped.

#### Ranking

Option 2,
then 1,
then 3.

- Option 2 over 1:
  the state paragraph is already one function's,
  printed after the plan today,
  so the pre-plan hand-over inherits a sentence that is true of the state it is in,
  where option 1 asks for a new sentence shape that has to be kept true by hand beside the old one.
- Option 1 over 3:
  option 3 keeps the word "cancelled" for a removal that is not cancelled,
  which is the defect the alpha.58 read found in the same sentence's neighbours,
  and a person who reads "nothing was destroyed" and then finds their worktree gone has been told the wrong thing.

### The second point: the words of the line for an ending before the plan

- Rounds that can be built without it:
  every round here,
  including C2,
  which ends the holders and prints the build's existing ending sentence,
  and C4,
  C5 and C6,
  which call it.
- Rounds that cannot land without it:
  C8,
  which is only its words,
  and none of the others.
  C2's line is the act's sentence,
  which the build already prints for an ending after the plan,
  so C2 ships a true sentence that the answer may replace.
- Rounds that cannot even be built without it:
  none.

#### The context a person needs

A removal ends processes,
and each ending is a process's unsaved work.
The build prints one line for each ending in its report,
and files the same line among the lines of a detached act,
so that a person can say which program went and why.
The sentence names the process by number and command word,
the mount namespace it stood in,
the path the clone was held at,
the read that showed it held the clone,
and the result of the signal.
An ending made before the plan has no report yet,
because the report is printed at the end of the removal and this ending comes before the removal's own writing.
The owner has not chosen whether such an ending gets this sentence,
a sentence of its own,
or none.

#### Option 1: the act's own ending sentence

How it works:
the line is the one the act prints today for an ending after the plan,
word for word,
printed by the command that ends the holder,
and filed among the lines when the child made the ending.
Example:

```text
two forces were given, so this removal ended process 42119 (sleep 600) in mount namespace mnt:[4026532001], which
held the clone at `/home/person/Monochromatic/.claude/worktrees/one` through its working directory (terminated)
```

What it changes for good:
nothing in the words;
one sentence serves both halves of the order,
so a person who greps for "this removal ended process" finds every ending.
What it gives up:
the sentence says "in mount namespace",
which for a holder of the command's own namespace is the namespace the command is in and tells a person nothing;
and the sentence's first clause is about the count of forces rather than about the state.

#### Option 2: a shorter sentence for a holder of the command's own namespace

How it works:
an ending before the plan gets its own form,
which names the process,
its command word,
the slot it stood in,
the read that showed it held the clone,
and the result,
and drops the namespace (a holder of the command's own namespace has none worth naming).
Example:

```text
this removal ended process 42119 (sleep 600), which stood in `.claude/worktrees/one` through its working directory
(terminated)
```

What it changes for good:
a second sentence shape in the crate's vocabulary,
which every reader of the act's lines has to learn.
What it gives up:
a script or a person who matches the act's sentence no longer finds these endings,
and the two shapes have to be kept true together.

#### Option 3: no line at the ending, one summary line later

How it works:
the command prints nothing for an ending it makes before the plan,
and the record keeps the ending;
the next command that reads the slot prints one line saying how many processes the removal ended and where the record
is.
Example,
at the next command:

```text
the removal of `.claude/worktrees/one` ended 2 processes before it wrote its plan; their numbers, commands and the
reads that showed them holding the clone are in the record at .../forced-acts/...lines
```

What it changes for good:
one place for the record of endings,
and no interleaving of endings with the removal's own report.
What it gives up:
a person who typed the command reads nothing about the processes it ended,
and the count is no use to anyone who has to know which program went.

#### Ranking

Option 1,
then 3,
then 2.

- Option 1 over 3:
  the person who typed the command reads what it did in the terminal they are looking at,
  and the report's own sentences already live there;
  option 3 sends them to another command to learn that two programs of theirs were ended.
- Option 3 over 2:
  option 2 adds a sentence shape whose only difference from option 1 is what it leaves out,
  and a vocabulary of two shapes for one act is the thing the crate's sentences exist to avoid;
  option 3 at least changes no vocabulary,
  it only moves where the record is read.

### The third point: how a person learns how a handed-on removal came out

The wrapper record (`:4696-4697`) asks for it,
and calls it separate work.

- Rounds that can be built without it:
  C1,
  C2,
  C3,
  C4,
  C5,
  C6,
  B1 to B6,
  and D2's later pass.
- Rounds that cannot land without it:
  C7,
  which is this point's build,
  and D1,
  whose arm records what a person sees after the hand-over.
  C7 cannot be built without knowing which mechanism the owner wants,
  because the three options below write different records and print at different commands.
- Rounds that cannot even be built without it:
  none besides C7's own shape.

#### The context a person needs

When a two-force removal hands itself on before its plan,
the command a person typed exits and its terminal's output ends there.
The new program ends the holders and makes the rest of the removal,
which may take a minute,
and it may finish the removal or stop at any of the steps the order has.
Nothing in a terminal is watching it.
The wrapper keeps records under the account's own folder:
the slot's claim,
the clone's `unmount` request,
the handler's receipt,
the forced act's receipt and its lines
(`worktree_clone_removal_proof_and_plan/forced_act_traces.rs`).
Today the only reader that turns those records into a sentence for a person starts from the destruction plan
(`the_failed_acts_receipt_line.rs`),
which a removal handed on before its plan does not have.
So today that person learns nothing,
and the question is what they see instead.

#### Option 1: the next command at the slot prints one line

How it works:
the new program files its answer and its lines where the act already files them,
keyed by the clone's GUID and the start's nonce,
and writes the start's own record beside the slot's claim;
every command the wrapper forwards that reads a slot
(`git worktree add`,
the finish pass,
`cancel-worktree-removal`,
the settling word) reads that record and prints one line of the answer,
again on every command while the record stands,
as the plan's reader does today.
Example,
at the next command:

```text
the removal of `.claude/worktrees/one`, handed on before its plan to process 42118, ended 2 processes and finished:
the clone's snapshots `one-2026-11-30` and its head were destroyed, and 1 bookmark went with the head and cannot be
restored. The record is at .../forced-acts/<guid>.lines.
```

What it changes for good:
a reader keyed on the slot's claim rather than on the plan,
and one more state every slot-reading command has to know.
What it gives up:
a person who never runs another command at that slot learns nothing,
and the line prints on every command until the record ends,
which a person who has read it once may find noisy.

#### Option 2: one command word that reads the record

How it works:
the record is filed as in option 1,
and one new word of the wrapper
(`git monochromatic-git-policy-cli the-removal-that-went-on <slot>`,
or a word of the existing cancel and settle grammar),
and it prints the whole answer,
its lines and its report.
No other command prints anything about it.
Example:

```sh
# in the checkout, after the command that handed the removal on had exited
git monochromatic-git-policy-cli the-removal-that-went-on .claude/worktrees/one
# the removal of `.claude/worktrees/one` finished: ...
```

What it changes for good:
a word a person has to know,
and a place where the whole answer is read rather than one line of it.
What it gives up:
the person has to know the word,
and nothing tells them the removal went on,
which is the state the question is about.

#### Option 3: the new program leaves a line in the journal and a desktop notification

How it works:
the new program writes its answer to its own standard error,
which under a unit is the journal,
and sends one desktop notification when it finishes or stops,
through the plugin that already sends notifications
(`package/pi-plugin/agent-settled-notification` is the project's pattern,
not a wrapper dependency).
Example,
on the desktop:

```text
the removal of `.claude/worktrees/one` finished: the clone and 2 snapshots were destroyed
```

What it changes for good:
the wrapper gains a bus client for one message,
and a dependency on a session bus being there when a removal ends.
What it gives up:
the notification is gone once it is dismissed and holds no record a person can read later;
the journal line is written only where the removal was started under a unit,
which a person's own terminal is not;
and the wrapper's own reading of a service manager is that a removal's program may ask nothing of one
(`src/native/service/systemd_dbus_session_address.rs` and the guard beside it).

#### Ranking

Option 1,
then 2,
then 3.

- Option 1 over 2:
  the state the question is about is a person who does not know the removal went on,
  and option 1 tells them at the next command they type at that slot,
  where option 2 requires them to know a word this build would be the first to have.
- Option 2 over 3:
  option 3's two channels are both gone from the machine's records once they pass,
  and the journal is written only where nobody typed the command;
  option 2 at least leaves the answer readable at any later time,
  which is what a removal's records are for.

### The fourth point: the size of the read

The wrapper record (`:4698-4699`) asks for it,
and says why it is open:
nobody measured it.

- Rounds that can be built without it:
  every round here.
  No control of theirs asserts a duration,
  and every one of them runs over fixtures.
- Rounds that cannot land without it:
  none,
  and D2 should quote the number.
- Rounds that cannot even be built without it:
  none.
  The measurement is round A1,
  and it answers the fact the point names ("the size of the read,
  which is not measured") without asking anything.

#### The context a person needs

The answered order reads this account's processes on every two-force removal before it asks for the first unmount,
including a removal that nothing holds (design page,
"What it gives up",
under Option A).
The read walks the process table,
reads each process's working directory,
root,
descriptors,
`exe`,
mappings and thread directories,
and compares each path with the clone's mount points.
The page records two figures as context and neither as this read's:
313,
360 and 398 ms for the repository's own walk of every process's open descriptors on 2026-11-07,
and 0.045 s for one pass over one account with no control arm
(design page,
"What this page did not verify").
Neither is this read's size.

#### Option 1: ship it as measured

How it works:
the read runs on every two-force removal,
in one pass,
with the bounds the crate's reads already carry (a mappings limit,
a namespace bound,
a task bound);
A1's number is recorded in the package's docs beside the read,
as `LQM` asks of a shipped limit.
What it changes for good:
every two-force removal pays what A1 measures,
and the number is a fact in the package's docs rather than a guess in a design page.
What it gives up:
a two-force removal of a slot nothing holds costs the read,
which is the price the answered option already accepts.

#### Option 2: ship it under a bound that refuses

How it works:
the read counts the processes and descriptors it would read,
and past a number A1 measured it refuses the removal with a sentence naming the number and the way forward
(run the removal with fewer processes of this account).
What it changes for good:
a bound in the release whose value A1's measurement sets,
and a new refusal a person can meet on a busy machine.
What it gives up:
a removal that would have worked on a busy machine is refused,
and the refusal is about the machine's load rather than about the clone.

#### Option 3: make the read cheaper before shipping it

How it works:
one more round,
after A1,
measuring each part of the read as A1 does and dropping or folding what costs without proving a holder:
read `cwd` and `fd` first and stop at the first hold,
read `maps` only where the smaller reads showed nothing,
read thread directories only where a process has more than one thread.
What it changes for good:
the read's shape,
before any removal pays it.
What it gives up:
a round of waiting,
and a read whose parts differ in what they prove,
which is one more thing a control has to hold.

#### Ranking

Option 1,
then 3,
then 2.

- Option 1 over 3:
  the answered order is a read before the first unmount,
  and a round spent making it cheaper delays the answer for a number nobody has yet needed;
  if A1's number turns out to be large,
  option 3 is still reachable,
  and it costs the same round either way.
- Option 3 over 2:
  option 2 turns a measurement into a refusal,
  which ends removals that would have worked,
  where option 3 spends a round and refuses nothing.

## That no two rounds which may run beside each other name one file

Each round's file list above is the set of paths that round may write.
A wave is a set of rounds that may run at once.
The check reads this page,
takes each wave's rounds' file lists,
and looks for a path two of them share.
The lists are written in this page as one `- Changes:` bullet per round,
so the check reads the page itself and not a second copy of the lists.

The command is kept as text beside this page
(`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds-evidence/check-file-lists.ts.txt`),
and it is run from the worktree's root at the tree this page was committed in:

```sh
# in the worktree, at the commit this page is in
cp doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds-evidence/check-file-lists.ts.txt ~/temp/agent/check-file-lists.ts
node ~/temp/agent/check-file-lists.ts doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md
```

The run's whole output is beside this page
(`check-file-lists-output.txt` in the same evidence folder),
and its first result is:

```text
no path is named by two rounds of one wave
```

A path two rounds of *different* waves share is allowed only where the later round waits for the earlier one,
and the same walk lists those ten so the two can be read side by side:

- `the_act_the_removal_asks_for_tests.rs`,
  `the_acts_shapes_and_endings_tests.rs` and `the_weighing_the_act_makes_tests.rs`:
  B1 and B2 in wave one,
  B4 in wave two,
  which waits for both.
- `src/native/worktree_clone_forced_removal/mod.rs`:
  C1 in wave one,
  C2 in wave two and C4 in wave three,
  each waiting for the one before.
- `src/native/testing/items_nameable_from_outside_release.txt`:
  C1 and C2,
  and C2 waits for C1.
- `src/native/foundation/the_holders_a_forced_removal_hands_over.rs`:
  B5 in wave one,
  C3 in wave two,
  and C4 in wave three,
  each waiting for the one before.
- `the_lines_of_the_endings_before_the_plan_tests.rs`:
  C2 in wave two and C8 in wave four,
  which waits for it.
- `removal_resume.rs`:
  C5 in wave four and C6 in wave five,
  which waits for it.
- `package/git-policy/cli/e2e/README.md` and `e2e/forced-act-guest.ts`:
  B3 in wave one and D1 in wave six,
  which waits for it.

Two things the check cannot see and this page says instead:

- A round that adds a release file holds its folder's `mod.rs`,
  and a list that named a new file without its `mod.rs` would hide a collision from the check.
  So every round here that adds a release file names its folder's `mod.rs` in its own list,
  and no two rounds of one wave name one `mod.rs`.
  The check would catch a shared `mod.rs` on its own,
  and the rule is what keeps the lists honest about it.
- A "must not touch" list is not part of the check,
  because it is a promise rather than a write;
  it is what keeps two rounds of different waves from colliding on a file one of them changes in a later wave.

## What this page did not verify

- No round was built.
  Every statement about the build is a read of the source at `e348b80d20`,
  and each one names the file and the function that carries it.
- No read's size was measured here.
  Round A1 is that measurement,
  and the two figures this page repeats are the design page's context,
  not this read's.
- The waves are reasoned from the file lists and not run:
  no pair of rounds was started in two worktrees to see the merges go in the order given.
- The guest arms of rounds B3,
  D1 and C1's socket question were not run,
  and the ZFS fixtures they name are the package's (`e2e/forced-act-guest.ts`,
  `e2e/removal-force-guest.ts`).
- The owner's four points are written as questions and ranked as this page reads them;
  none is decided here,
  and the page records no decision about any of them.
- The two rounds already running (M3 and M7) were not read:
  this page takes the brief's word that they are running,
  and names only what they will rewrite.

## What this page chose that the brief did not decide

- The number of rounds and their split.
  The design page's seven pieces could be built as seven rounds;
  this page splits them where a piece has a half that can be shown without the other,
  and merges the two places of the read at an unmount into two rounds only because the shared preparation makes them
  one file's work in turn.
  Way not taken:
  seven rounds,
  one per piece.
  Cost:
  a round of the design page's largest piece (the read,
  the endings and the child) would be four times the size of any other,
  and a single agent would have to hold the read,
  the endings,
  the start shape and the seam at once.
- Round B1 puts the pre-fork refusal in the act's own file as a `pub(super)` function.
  Way not taken:
  a file of its own,
  which reads better,
  and which would put the round on `worktree_clone_forced_removal/mod.rs`,
  where round C1 adds two files.
  Cost:
  one more function in a file that already holds the act's decision.
- Round B5 carries the report through a defaulted method on `TheRestOfTheRemoval`.
  Way not taken:
  a field on `TheRestOfTheAct::Done`,
  which is the shape the data wants,
  and which edits the six stand-in rests in other files,
  four of which rounds B2 and C4 change in the same waves.
  Cost:
  the report is not part of the value the child is handed,
  so a reader of that type cannot see that a report exists.
- Round C2 prints the act's existing ending sentence for an ending before the plan.
  Way not taken:
  printing nothing until the owner answers the second point,
  which would end processes with no line anywhere.
  Cost:
  a sentence whose first clause speaks of the force count where its subject is the state,
  which round C8 replaces if the answer asks for other words.
- Round C1 reads no sockets until a guest arm shows a bound socket refuses an unmount.
  Way not taken:
  reading sockets because the design page's list names them.
  Cost:
  a shape of holder the read does not name if the guest shows one can refuse the unmount,
  which the arm answers.
- Round A1 is a round with no source change.
  Way not taken:
  building a prototype inside the crate so the measurement's code could be reused by round C1.
  Cost:
  the measurement's program is not the shipped read,
  so the shipped read's own cost is measured again in C1's controls,
  and the number A1 reports is the prototype's.
- The waves are seven and not three or four.
  Way not taken:
  one wave of every independent round,
  which the `mod.rs` of two folders forbids,
  and one wave per piece,
  which would serialize rounds that share no file.
  Cost:
  seven merges of coordination rather than three.

## What this page did not run, and that nothing of it is left

No build,
no test,
no container and no guest ran for this round.
It compiled nothing,
changed no source file and no test,
and rented no machine.
What it ran was `git` with reading and committing verbs,
`rg`,
`sed`,
`awk`,
`wc`,
`cut`,
`date`,
`node` on its own check of this page's file lists,
`pandoc` to render this page,
and the repository's linter,
each inside a transient `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set,
and `--expand-environment=no`,
so each ended with its command and left no unit behind.

No process,
no unit,
no container and no guest of this round is left running,
and it started no guest to destroy.
