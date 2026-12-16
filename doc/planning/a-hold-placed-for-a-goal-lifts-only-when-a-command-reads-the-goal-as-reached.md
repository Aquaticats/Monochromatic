# A hold placed for a goal lifts only when a command reads the goal as reached

Written by the coordinating session on 2026-12-07,
after the Git wrapper's crate split was found unfinished.
Adopted by that session under the owner's words of the same evening,
with the owner's veto open on every part.
Nothing here is approved or final.

## The owner's words

Written on 2026-12-07,
recorded at 2026-12-07T19:18:54-05:00:

"Make decisions yourself until after the split.
And:
We already held everything for a long time before,
exactly for this specific split.
I thought we finished it,
yet it didn't.
And I didn't discover it until today.
Plan to make sure that doesn't happen again."

## What the records show

- The first hold.
  On 2026-11-25 at about 22:05 -05:00 the owner chose "Window after live rounds (Recommended)"
  (`doc/planning/cli-git-source-layout.md`,
  section "Splitting into crates (owner,
  2026-11-04)",
  the paragraph that quotes those words).
  The record of it says that no new round starts in `package/git-policy/cli`,
  that the split's rounds then run,
  and that the ZFS route's rounds resume on the new layout.
  It says when the hold starts.
  It names nothing a command can read to say when the hold ends.
- The order.
  On 2026-11-26 the split was written as thirteen rounds that run in order
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "Next").
- What merged in that window.
  Round 1 (`split-single-item-moves`) merged on 2026-11-26.
  The files over the line budget,
  round 2,
  merged as about sixty branches from 2026-11-25 to 2026-11-27,
  each with `split` in its name.
  Round 4,
  the call changes,
  merged on 2026-11-28 in two branches.
  Round 5 (`split-libraries-stand-alone`) merged on 2026-11-29.
- A merged round was not a finished round.
  Round 5's own page counted 56 uses in 28 files that still keep a library from standing alone,
  and counts 51 in 23 today
  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
  section "What is left,
  and what closing each use needs").
- The stop.
  Round 6,
  the removal of the flat re-exports,
  merged on 2026-12-07T16:24:48-05:00 as `882ec1ab4a`.
  Between round 5 and that merge two pieces of the plan merged under other names (`005e8d81e1`,
  `b715178d94`),
  and no round of the order did.
  Rounds 7 to 13 have no merge:
  the move of the files into their folders,
  the byte tests,
  the folder lists and links,
  the test-folders library,
  the lift of each library,
  the test waits,
  and the program crate as what is left.
- Round 6 is not finished by the tree either.
  A count on `main` at 2026-12-07T19:17 finds 846 `pub use` statements in 287 files outside `mod.rs`,
  of 4479 Rust files read under `package/git-policy/cli/src/`.
- No record closes the window.
  Wrapper feature rounds ran from 2026-11-26 on,
  and the handover's standing directions kept "The ZFS route comes first" through all of it.
- No record tells the owner that the order had stopped or how many rounds were left.
  The task list never held an entry for a remaining round of the order until 2026-12-07.
- The plan's own status section,
  "Where each step stands today (2026-11-26)",
  was written by hand once and stood eleven days.

## What is not known

- Why round 6 did not start on 2026-11-29.
  No record gives a reason.
- Whether round 3,
  the loop breaks,
  is finished.
  The search behind this page went by branch name and by commit message,
  and the measuring round of 2026-12-07 answers it from the tree.
- What made the owner take the split for finished.
  The records cannot show that.
  Three candidates,
  none of them a finding:
  about sixty merges of that week carry the word `split` and cut long files,
  which is another job than the crate split;
  rounds were told by their own number,
  with the total of thirteen nowhere beside it;
  and the status sat in one section of a planning document of more than eight thousand lines.

## What went wrong

Four things,
each of which a mechanism answers in "The plan".

- The hold named its start and never its end.
- Progress was told as rounds merged,
  and a merged round can leave its step unfinished.
- What was left stood only in prose written by hand,
  which nothing kept true.
- The stop was silent:
  work moved to other things,
  and nobody was told that the hold had ended with the goal unreached.

## The plan

### One command says whether the split is finished

Owed first,
as a round of its own,
built from the commands the measuring round of 2026-12-07 kept.

- A task of the package,
  `mise run //package/git-policy/cli:split:left`,
  prints one line for each of the order's thirteen rounds and exits 0 only when every line reads done.
- Each line comes from a predicate read from the tree,
  never from a merge,
  a branch name or a document.
  Examples of the shape:
  no `pub use` outside an index file;
  no line left in the layout allow-list;
  each library a package folder with a `Cargo.toml` of its own;
  the program's `Cargo.toml` without the dependencies the libraries took.
- It fails closed.
  Each predicate prints how many files it read,
  and a predicate that read none,
  or whose tool failed,
  is red.
  The first count for this page printed 0 through such a failure,
  which is why this is written down.
- Each predicate is shown able to fail by a planted fault before it is trusted.
- The plan's hand-written status section is replaced by this command's output,
  with the time it was taken.

### The hold is tied to that command

- Wrapper feature rounds that have not started wait in the held folder of the round queue.
- They are released when the command exits 0,
  or on the owner's word,
  and on nothing else.
  Until the command exists only the owner's word releases them.
- The scanner that starts waiting briefs queues a wrapper brief only when its name is on the list of the split's own briefs.
- Decided by the session,
  veto open:
  wrapper rounds already running finish and merge;
  a defect that loses work or leaves `main` red is fixed at once;
  rounds of other packages carry on.

### What is left stands on the task list

One entry for each remaining round of the order,
and one for the command.
An entry closes when the command's line for it reads done,
not when a branch merges.

### The owner is told without asking

- While the command is red,
  every answer the coordinating session gives the owner carries one line taken from it:
  how many of the thirteen rounds read done,
  and which is next.
  Until the command exists the line comes from the measuring round's report and says so.
- When a hold lifts,
  for whatever reason,
  the owner is told in that turn,
  with the command's output.
- Only the owner declares the split finished.
  When the command first exits 0 its output goes to the owner in the question tool.

### One numbering, and one meaning of the word

- Progress is told against the order's thirteen rounds and against nothing else.
- A branch that cuts one long file is named for the file and what leaves it,
  and does not carry the word `split`.

### The standing directions say it

The handover's standing directions name the split first,
ahead of the ZFS route,
and say that the session decides until the command exits 0
(`doc/handover/cli-git-rust-implementation.md`,
section "Standing directions").

### What "decide yourself" does not cover

Decided by the session,
veto open.

- No new crate name is published to crates.io on the session's own decision.
  An alpha release publishes no crate there,
  so the lifts need none while the wrapper stays on alpha versions;
  a lift that would need one stops and asks.
- The open points the plan kept for the owner are decided by the session when the round that needs each is next:
  which libraries are lifted,
  and how the group rule is worded.
  Each is recorded with its reasons where the plan asks the question.

### A tightening of `AGENTS.md`, proposed and not applied

The rule on waits covers a wait on a condition,
and says nothing of work held for a goal.
The proposed text,
for a fresh code picked when the owner takes it:

"Work held for a goal waits on a command that reads the goal from the tree,
never on merges;
the hold lifts on its exit 0 or the owner's word,
and the owner is told that turn."

It binds every session and is off the split's path,
so it waits in `doc/handover/questions-for-the-owner.md` until the split is finished.

## Corrections after the measuring round ended (2026-12-07T19:51:43-05:00)

- Round 3,
  the loop breaks,
  reads done for files:
  the file rule's allow-list holds no `file-uses` line.
- The count of 51 uses in 23 files is older than the merge `26bdf9994e`,
  whose round left 74 code lines in 27 files.
- The 4479 files of the `pub use` count leave out the index files,
  and the measuring round's 4549 holds them.
- Round 7 is one source folder of 67 into its hand move,
  and how it runs from here is in `doc/planning/cli-git-source-layout-target-tree.md`,
  section "How round 7 runs:
  one placement table and one mover".

## State on 2026-12-07T19:20-05:00

- The measuring round runs.
- Round 6's rest,
  the removal of `pub use` outside index files,
  can start:
  the last round it waited for merged at 19:16.
- Round 7's first folder is queued,
  and its `policy/` folder runs.
- Three wrapper feature rounds wait in the held folder.
- The command is not built,
  and its round is not written.

## The command is merged: its first reading on `main` (2026-12-07T21:45:22-05:00)

- `mise run //package/git-policy/cli:split:left` is on `main` since the merge `9ffd1b1a2e`.
  This replaces the last bullet of the section "State on 2026-12-07T19:20-05:00".
- The merge's reader ran it once from the main checkout after the merge.
  Its exit status was 1,
  and three of the thirteen rounds read done:
  the single-item moves,
  the loop breaks and the call changes.
  The output is kept in `doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`.
- From this merge on,
  the line the owner is told in every answer comes from this command run on `main`.
- The lines for the test-folders library,
  the lifts and the program's leftovers read the list of lifted libraries
  (`package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json`).
- The hold on wrapper feature rounds stands:
  the exit status is not 0.

What the session did with the points the merge's reader named.
Its first sizing,
written with the merge,
gave each one sentence and no round.
That was wrong for the lines the hold's release rests on:
what such a gap loses is a wrong exit status of 0,
which is the failure this page exists to prevent.
Corrected at 2026-12-07T22:03:34-05:00:

- The second run showed each of its fixes able to fail on its own code with the guard taken out,
  and on the first run's code for the linter's exit status only;
  each case fails by name on an assertion,
  and that is taken as the red the bar asked for.
- A round is queued that closes five places where a line could read done wrongly
  (`git-policy-cli-the-split-s-command-reads-a-sidecar-or-an-old-index-file-left-behind-and-a-list-with-no-lifted-library-as-not-done`):
  the line for the folder move leaves the test sidecars and the old index files out
  and compares a file's folder name and crate and not its whole path;
  a list with no lifted library has no case of its own;
  and the line for the oversized files,
  when the linter itself failed,
  still begins with a clause that says no file is over the budget.
  It merges before the folder move's own merge relies on that line.
- Two of the three lines that read done rest on a match of names,
  so the session checked both by hand:
  each of the five names of the single-item moves stands on code lines outside comments and tests
  (`worktree_command_facts` on 46 lines,
  `copy_file_exclusive` on 5,
  `rename_noreplace` on 26,
  `engine_failure_hint` on 8,
  `push_hint_field` on 9;
  `rg` over the crate's `src`,
  with lines that begin a comment left out);
  and the fifth call change,
  which the line for the call changes says it cannot name,
  is in the code as `SweepTheLocks` in `push/sweeping_the_locks_a_stopped_step_left.rs`,
  built by `09873593af`.
- The reading of 3 of 13 was taken on `main` at `9ffd1b1a2e`.
