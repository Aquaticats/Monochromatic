# Three places where a recorded answer and the code disagree: the question owed, and the two a record answers

**Unapproved and non-final.**
Written by an agent (a Pi run),
for the coordinating session to act on.
It decides nothing,
and only the owner declares anything final or approved.

Read from 2026-12-02T19:41:00-05:00,
in a worktree made from `main`,
which was fast-forwarded to `origin/main` `351aa1fe18` at 2026-12-02T21:58:48-05:00.
Nothing of the repository was changed,
nothing was built or run,
and no commit of this run exists.
Every quotation in a block quote was checked against its file by the script `quote-check.ts`,
whose output is `keep/quote-check.txt`,
and the files and lines this page cites were printed again after the merge (`keep/main-check.txt`).

The run that wrote this page was ended by a provider's server error on 2026-12-02 at 21:15 and resumed,
and nothing of its reading was lost with the pause.

## Counts

Of the three subjects,
1 needs a question,
2 are already answered by a record,
and 0 have no decision owed now.

Counted by reading each section's verdict line (`rg '^### Verdict' keep/questions.md`).

- Needs a question (1):
  6440.
- Already answered by a record (2):
  6383,
  6427.

## How to read a section

Each subject has one section,
in the order the brief gives them.
A section holds,
in this order:
the verdict,
the ages with their commits,
what `main` does today with file and line and the control or `NONE`,
whether a real run has met the state and what is lost when it is met,
the question as the owner would read it,
the options each with its mechanism and its example,
the ranking with a reason for every adjacent pair,
and what could not be sourced.
A section whose verdict is "a record already answers it" holds,
in place of the question and the options,
the record that decides,
the answer it selects,
and the work that follows.

## Subject 1 (issue 6440): the whole-toolchain-folder removal by free space, beside the removal of a build unit by age

### Verdict: needs a question, one decision

The two older answers stand on the record and nothing withdrawn them.
`main` has,
since 2026-11-29,
a second rule over the same bytes that they did not know,
and the two disagree about one state:
a whole folder may hold a unit that the newer rule protects.
Which protection governs is not decided anywhere,
and it decides whether a round builds the folder step at all.

### The ages

The older answers,
both of which the folder step rests on:

- 2026-11-13,
  asked at about 18:28,
  and moved into the record verbatim on 2026-11-23:

  > Asked at about 18:28 whether the folders of 2026-11-10 and 2026-11-11 may be deleted (both watched,
  > the older alone,
  > or wait for the new drive):
  > "Delete both,
  > watched.
  > and make our mpm-shadow auto cleanup old toolchains by size + last modified time."

  > Source:
  > `doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:17-23`

  and the session's own restatement in the same record,
  which is what assigns `cargo-shadow` the build folders:

  > So each tool removes,
  > by itself,
  > what it itself made,
  > chosen by size and last-modified time:
  > mpm-shadow the old versions it installed,
  > cargo-shadow the build folders of old toolchains.

  > Source:
  > `doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:31-36`

- 2026-11-15,
  the four values that the folder step ships,
  approved as one question,
  and written down at 2026-11-15T20:40:01-05:00:

  > cargo-shadow's cleanup limits (296 GiB free,
  > six hours,
  > thirty minutes,
  > pinned toolchains included when old):
  > **"Approve as proposed (Recommended)"**.

  > Source:
  > `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:53-57`

The branch that builds those answers,
newer than both and never merged:

- `57a78d9940` (2026-11-13T20:46:42-05:00),
  "the build folders of old toolchains are removed by the toolchain,
  by free space and own time",
  whose message gives its reason in these words:

  > A toolchain folder is now decided with one lstat of the folder and one statvfs of the volume,
  > and removed whole.

  > Source:
  > `git show --format=%B 57a78d9940`,
  > paragraph 1

  and,

  > Pinned names are not a reason to keep a folder:
  > 53 worktrees pinned nightly-2026-11-10 on 2026-11-13 while none of them built,
  > and that kept 1.17 TB of its folders.

  > Source:
  > `git show --format=%B 57a78d9940`,
  > paragraph 2

- Its tip `b4984b5749` (2026-11-16T05:56:49-05:00),
  6 commits ahead of `origin/main` and 14,979 behind,
  both counted at 2026-12-02T22:09:00-05:00 against `351aa1fe18` (`git rev-list --count` in both directions,
  and the numbers move with every merge of `main`).

The newer mechanism,
newer than all of the above:

- The owner's answer of 2026-11-28,
  which sends age-based removal into the cleanup tool as a different object:

  > Then I write a proposal for cargo-shadow's cleanup to remove a build unit whole (fingerprint and outputs together)
  > once it was not built for a day,
  > under cargo's own lock,
  > have it gate-read,
  > and bring it to you.

  > Source:
  > `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2537-2541`

- The same answer says what it leaves open,
  and none of the three open points is the folder step:

  > The proposal is not written.
  > The answer accepts no design:
  > what "not built for a day" reads,
  > which lock is taken and what a build that meets it does,
  > and what happens to a unit another unit still links against are the proposal's to state and the owner's to accept.

  > Source:
  > `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2562-2566`

- The owner's answer of 2026-11-29 on what the day reads,
  whose reason is the sentence the two rules disagree through:

  > With access times on,
  > the file system itself records that a file was read,
  > whoever read it,
  > so a build that only reuses a unit leaves a mark without any cargo setting,
  > and builds that go around the shadow and container builds leave it too.

  > Source:
  > `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1218-1223`

  and the bar it sets:

  > "not used for a day" is read as an access time more than two days old,

  > Source:
  > `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1235`

- The code that answer was built into:
  `63fed65186` (2026-11-29T20:32:35-05:00),
  "the units pass removes a build unit whole once nothing read it for the bar",
  whose message gives its reason:

  > The owner asked for a unit removed whole once it was not built for a day,
  > under cargo's own lock,
  > and then chose what the day reads:
  > `relatime` on the build folder's dataset,
  > so the file system records a read.
  > The chosen floor is the newer of that access time and the file's status-change time.

  > Source:
  > `git show --format=%B 63fed65186`,
  > paragraph 1

Which is newer:
the mechanism `main` has is the newest thing in this section (2026-11-29 for the rule,
2026-11-30T21:03:47-05:00 at `63af7df64c` for the clock it weighs ages on),
and it was built thirteen days after the branch's tip and fourteen days after the 2026-11-15 answer.
Neither of the two older answers was withdrawn,
amended or narrowed by any record:
a search of every file of `doc/decision/` for `toolchain folder`,
`296 GiB`,
`free space` and `by size` returns the two records quoted above and no third (`rg --line-number -i 'toolchain folder|296 GiB|free space|by size and last' doc/decision/`).

### What `main` does today

`main` has no rule that reads the build volume's free space:

- `free_bytes` exists and is reported,
  never acted on:
  `package/cargo-shadow/cli/src/lean_run_report.rs:29` defines it,
  and its only two callers are `:73` and `:91`,
  which print the space before and after a place (`rg --line-number 'free_bytes\(' package/cargo-shadow/cli/src` prints those two lines and its definition).
- A run takes five mechanisms and none of them is a folder step:
  `package/cargo-shadow/cli/src/lean_run/mechanisms_and_options.rs:76`,
  `RUN_ORDER` holding `Records`,
  `Toolchains`,
  `Podman`,
  `Trees` and `Units`.
- No source file of the package names a retiring folder:
  `rg --count-matches 'RETIRING_DIRECTORY_NAME|lean_toolchain' package/cargo-shadow/cli/src` prints no file.

What `main` has instead,
over the same bytes:

- A size cap of one profile directory,
  evicting oldest units first,
  and never an entry inside the grace:
  `package/cargo-shadow/cli/src/lean_size_caps.rs:1-14` (mechanism E),
  with `HOST_PROFILE_CAP_BYTES` at `package/cargo-shadow/cli/src/lean_policy.rs:137` and `IN_TREE_PROFILE_CAP_BYTES` at `:126`.
  This is the only place a "size" is weighed on `main`,
  and it is a folder's own size,
  never the volume's free space.
- A build unit removed whole once nothing read it for the bar of two days:
  the rule is `package/cargo-shadow/cli/src/lean_age_plan.rs:1-20`,
  the bar is `UNIT_AGE_BAR_SECONDS` at `package/cargo-shadow/cli/src/lean_policy.rs:50`,
  and the control that pins the bar is `the_bar_is_the_owners_day_plus_the_window_relatime_may_hide_a_read_behind` at `package/cargo-shadow/cli/src/lean_age_plan_tests.rs:386`.
- A dated nightly a checkout pins is not retired,
  so its folder has nothing removed from it by that mechanism:
  `package/cargo-shadow/cli/src/lean_run/retired_toolchains.rs:59-63`,
  and the control `a_nightly_a_checkouts_lock_pins_is_kept` at `package/cargo-shadow/cli/src/lean_rustup_toolchains_tests.rs:472`.
- The three numbers the 2026-11-15 answer approved are not shipped.
  `package/cargo-shadow/cli/src/lean_policy.rs` holds no free-space bound,
  no six-hour age and no thirty-minute pass;
  the bars it ships are `UNIT_AGE_BAR_SECONDS` (`:50`,
  two days),
  `GRACE_SECONDS` (`:83`,
  seven days),
  `TREE_IDLE_SECONDS` (`:88`,
  seven days),
  `UNIDENTIFIED_TREE_IDLE_SECONDS` (`:95`,
  twenty-one days) and `RUN_DEADLINE_SECONDS` (`:192`,
  five hours).

A control that asserts the absence of the folder step:
`NONE`,
because no test of `main` names a folder,
a free-space bound or a retiring folder.

### Whether a real run has met the state, and what is lost

The state S2 protects has been met by real runs,
and the records name them:

- The build volume held 6.5 MB free on 2026-11-11 at 13:13,
  hours before the daily pass:
  `package/cargo-shadow/cli/src/lean_service_units.rs:14`,
  and the same reading with its date at `package/cargo-shadow/cli/src/lean_policy.rs:157` and `package/cargo-shadow/cli/README.md:3046`.
- On 2026-11-13 two passes judged 60,400 and 62,259 trees and kept every one,
  so the volume got nothing back (issue 6440's own figures,
  which this survey did not re-read from the service's journal).
- 53 worktrees pinned `nightly-2026-11-10` while none of them built,
  which kept 1.17 TB of its folders (issue 6440,
  and the branch's own commit message above).

What is lost when the state is met:
the space,
and with it the runs on that volume.
The 6.5 MB reading is the record of a day the volume ended other work.

The third state the older answers fix,
a pinned toolchain's old folder going,
costs a rebuild of the units in it,
which the owner accepted on 2026-11-15 in the words "pinned toolchains included when old".

Searched for other records of the state:
`gh issue list --state all --search 'cargo-shadow toolchain folder free space'` answers issue 6440 alone,
and the issue's own comment of 2026-12-02 says in the coordinating session's words that no round builds the three states until the owner has said whether the older answers still stand.

### The question as the owner would read it

On 2026-11-13 you asked for the build folders of old toolchains to be cleaned up by size and last-modified time,
and on 2026-11-15 you approved four values for that cleanup:
296 GiB free,
six hours,
thirty minutes,
and pinned toolchains included when old.
A branch was built to that answer and never merged:
while the build volume has fewer than 296 GiB free,
it removes the whole folder of the toolchain whose own modification time is oldest,
a shard at a time,
keeping the folder the pass itself runs under,
one younger than six hours,
and one a running process works in.

On 2026-11-28 you asked for a different removal inside the same build folder:
one build unit,
fingerprint and outputs together,
removed once nothing read it for a day,
under cargo's own lock.
`main` has had that rule since 2026-11-29,
and it keeps a unit whose own read is newer than two days,
weighing the read the file system records,
whoever made it,
including a build that goes around the shadow.

The two rules disagree about one state:
a build that goes around the shadow reads a unit and moves no folder's modification time,
so a folder older than six hours can hold a unit that was read ten minutes ago.
The folder rule would remove that unit and charge a rebuild;
the unit rule keeps it.
Your 2026-11-15 answer was given before the unit rule existed,
and no record says which of the two protects a unit when they disagree.
Does the whole-folder removal still stand,
and in which form?

### The options

The numbers in the examples below are made for this page and are not measurements,
except the ones the records name:
the 2026-11-11 volume's 6.5 MB,
and the 1.17 TB a pinned nightly kept.

#### Option 1: the two answers as worded (Recommended)

How it works:
the folder step is built as the branch has it.
When the volume's free space is under 296 GiB,
the toolchain folders are listed oldest first by their own modification time,
and each is claimed by a rename into a retiring folder under the build base and removed one shard at a time,
with a write-and-sync reading of the drive before the first shard and after each,
stopping when the volume has its space back,
at the pass's thirty-minute bound,
or on two slow readings in a row,
and finishing an earlier pass's claim before judging a new one.
Kept:
the folder the pass itself runs under,
one younger than six hours,
and one a running process works in or holds open.
Pinned folders are not a keep.
What it stores or changes for good:
the values are three constants in `package/cargo-shadow/cli/src/lean_policy.rs` beside their measurements and the 2026-11-15 answer,
and the mechanism joins `RUN_ORDER`,
which is a list of five today.
What it gives up:
a unit read within the two days the newer rule protects is removed with its folder and rebuilt,
for a build that goes around the shadow;
and the removal takes no cargo lock,
so what keeps a build in flight safe is the process scan and the shadow's own handing of a fresh folder to a build that meets a removal,
not cargo's lock files.
Example:
the build volume has 290 GiB free,
`toolchain/nightly-2026-11-16` was last built into seven hours ago and holds a unit a plain `cargo build` read ten minutes ago;
the folder is claimed and removed,
the volume gains its 41 GiB back,
and that plain build's next run compiles that unit again.

#### Option 2: the free-space bound stays a trigger, and what it removes is the units pass's decision

How it works:
the volume's free space is read where the units pass already reads the profile directories,
and while it is under 296 GiB the units pass evicts oldest-first as its size caps already do,
through the same claim,
trash and profile locks,
keeping every unit read within the two-day bar and skipping a profile directory whose lock is held.
The six-hour,
thirty-minute and 296 GiB values become the trigger's and the pass's;
the pinned folder is not special,
because the unit rule already protects a unit a pinned nightly's build read.
What it stores or changes for good:
the size caps gain a second reason to evict,
the free-space reading moves from a printed line to a deciding one,
and the folder unit and its retiring folder are not built at all.
What it gives up:
space comes back unit by unit and only from profile directories whose locks are free,
so a volume filled by a few freshly-read units gets back less than Option 1 would,
and a build that never stops leaves its directory skipped for a whole cycle.
Example:
the same 290 GiB free and the same seven-hour-old folder;
the ten-minute-old unit is kept,
the units beside it that nothing read for two days are removed,
and the volume gains what those were rather than the folder's 41 GiB.

#### Option 3: keep what `main` does today, and close the branch

How it works:
nothing is built.
The units pass's two-day bar and the size caps are the only rules over those bytes,
and the folder step's branch is closed with a note that the answer of 2026-11-15 was overtaken.
What it stores or changes for good:
the branch and its six commits are deleted;
the two answers are recorded as overtaken by the answer of 2026-11-28.
What it gives up:
nothing gives a short volume its space back from an old folder;
a volume whose units are all fresh stays full,
which is the 2026-11-11 state,
and the three numbers the owner approved are never shipped.
Example:
the same 290 GiB free and the same seven-hour-old folder;
nothing is removed,
the volume keeps filling,
and the next runs on it end as they did on 2026-11-11.

### The ranking

Option 1 > Option 2 > Option 3.

Option 1 first because it is the two answers taken as worded,
it is the only option that gives a short volume a whole folder's space back at once,
and the state it prevents has been met by a real run that ended other work on that volume,
while the newer answer never names a folder or a volume's free space,
so nothing on the record narrows the older approval.
Option 2 over Option 3 because it keeps the free-space trigger the owner asked for,
so a short volume still gets space back,
where Option 3 gives the trigger up and leaves a volume that fills with an age rule that keeps every fresh unit.
Option 2 ranks after Option 1 only because it gives less space back in the state the older answer was written for:
unit by unit,
under locks a busy directory holds,
rather than a folder's whole space in one claim.

If the owner weighs the newer answer's protection of a freshly-read unit above the space coming back whole,
Option 2 is first.
If the owner wants no free-space rule at all,
Option 3 is the answer,
and the two older records are to be marked overtaken.

### What I could not source

- Whether the branch builds and its 885 tests pass today,
  and whether it still merges:
  the survey of 2026-12-02 measured six conflicted files at the tip,
  and I did not re-measure,
  because building and merging were not this run's work.
- Whether any real run has removed a folder that held a unit read within the newer bar:
  no record names one,
  and the cleanup service is disabled on this machine (`systemctl --user --no-ask-password is-enabled cargo-shadow-lean.service` answers `disabled`,
  `is-active` answers `inactive`),
  so no pass runs to meet it.
- What "size" meant in the 2026-11-13 answer on its own.
  The words name a size and a last-modified time without saying whose,
  and `main`'s size cap is a folder's own size;
  the 2026-11-15 approval of "296 GiB free" is what makes it the volume's free space,
  and that is one question later than the sentence.
- Whether the units pass has ever removed anything on this machine,
  because the service that runs it is off.
- The two passes' figures of 2026-11-13 from the service's journal:
  they are quoted as issue 6440's own,
  and I did not read the journal.

## Subject 2 (issue 6383, state R9): the saved copy of a nested repository a forced clean would delete

### Verdict: a record already answers it

The owner answered this exact state on 2026-11-15,
four days after the code that keeps the copy was built,
and the answer is the latest word on it.
No question is owed:
what follows is one round that removes the move and writes the line the answer names.

### The ages

The code that keeps the copy,
older than the answer:

- `0886cd8a84` (2026-11-11T03:57:11-05:00),
  "a clean keeps a nested repository it would delete",
  the first control;
- `b5d4dcb27a` (2026-11-11T06:41:57-05:00),
  "move a nested repository a clean would delete beside the audit log",
  the move itself;
- `6c0fabe3b4` (2026-11-11T11:32:51-05:00),
  "keep every nested repository a clean deletes",
  the shape `main` has today.

Found by `git log --format='%h %cI %s' -S'saved-nested-repository' -- package/git-policy/cli`.

The answer,
newer by four days:

> - **A forced `git clean` that would delete a nested repository**:
> "Delete and log (Recommended)".
> The clean deletes it as real Git does and the wrapper logs the command and what went;
> no saved copy.
> The owner was shown the three records that disagreed (the answer of 2026-11-10 on a clean of ignored files,
> the rule of 2026-11-12 that the wrapper moves nothing aside,
> and the morning's answer on the worktree removal)
> and the branch's save.

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:481-489`

The last two lines are the answer's way of being asked,
in a section whose heading gives the date,
2026-11-15,
written here at 11:07:00-05:00:

> Two questions through the question tool,
> about the guard on discarding commands

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:460-463`

The round that met the state and left it,
newer than the answer,
with its own reason for leaving it:

> R8 (the plain alias)
> and R9 (forced clean of a nested repository)
> were deliberately NOT changed

> Source:
> `git show --format=%B 66d4fb8765`

and its record page says the same in its own words:

> R9,
> a forced clean that takes a nested repository.
> `main` moves the repository below the clone's lost-and-found folder,
> where the record of 2026-11-15 says "Delete and log (Recommended)".
> The move also serves the clone route's preflight,
> so removing it is a wider decision than this issue.

> Source:
> `package/git-policy/cli/doc/the-states-issue-6383-leaves-free-2026-12-02.md:57-62`

Which is newer:
the answer,
by four days over the code.
The round's page is newer than both,
and it is a reading,
not an answer:
it says a decision is owed,
and it gives one reason for that,
which the next paragraph checks.

The reason the round gives does not hold by reading:
the move has one production caller,
`package/git-policy/cli/src/native/policy/policy_linked_worktree_nested_repositories.rs:218`,
and every other mention of `set_nested_repositories_aside` is a test (`rg --line-number 'set_nested_repositories_aside' package/git-policy/cli/src`).
The clone route's preflight does not move anything:
it calls a different function,
`repositories_beneath`,
to decline a source whose copy its clean cannot empty (`package/git-policy/cli/src/native/worktree_clone_add_route/add_source_the_restore_cannot_prove.rs:34` and the function that uses it at `:186`).
So what the two share is the finder of nested repositories,
not the move,
and removing the move leaves the preflight as it is.
That is my reading of the source,
not a run.

No later answer names this state.
The sections of the same record dated 2026-11-16 are about a relink in an add,
a record that cannot be judged,
and a wait on an add,
and none of them mentions a nested repository,
a saved copy or a clean (`rg --line-number -i 'nested repositor|saved cop'` over that one record prints the two lines quoted above and nothing else).

### What `main` does today

`main` moves the repository whole to `<common git dir>/monochromatic-git-policy-cli/discarded/<stamp>/<path below the worktree>` and prints a notice before Git runs:

- the decision:
  `package/git-policy/cli/src/native/policy/policy_linked_worktree_nested_repositories.rs:155-246`,
  the move at `:218`,
  and the three outcomes (`Nothing`,
  `Saved`,
  `Refused`) at `:102-125`;
- the specification,
  in its own words:

  > A clean in a linked worktree that deletes ignored files with two or more `-f` keeps every nested Git repository first.

  > Source:
  > `package/git-policy/cli/SPEC.md:27568`

  and,

  > Only the outermost of two repositories is kept,

  > Source:
  > `package/git-policy/cli/SPEC.md:27603`

  and,

  > and the audit line carries `outcome` `saved-nested-repository` with one `copies` entry per repository,

  > Source:
  > `package/git-policy/cli/SPEC.md:27627`

- the pruning that a line of that shape pins:
  `package/git-policy/cli/SPEC.md:26299`,
  `:28463` and `:28474`,
  and `package/git-policy/cli/README.md:5003`.

The controls that assert it:

- `a_clean_that_would_delete_a_nested_repository_keeps_it_whole` at `package/git-policy/cli/src/native/binary/binary_discard_tests.rs:869`,
  asserting the saved place holds the repository's own history:

  > "the kept repository lost its own history"

  > Source:
  > `package/git-policy/cli/src/native/binary/binary_discard_tests.rs:917`

- and the same assertion for the clean that also deletes untracked files,
  at `package/git-policy/cli/src/native/binary/binary_discard_tests.rs:1151`.

### Whether a real run has met the state, and what is lost

A real run met it,
and the record holds the run itself,
of the built wrapper `0.6.1-alpha.15` on `git clean -ffdX` over an ignored nested repository:

> The nested repository was gone from the worktree in both runs;
> below the common Git directory the wrapper's copy held `nested/only-here.txt` and `nested/.git`.
> Real Git deletes the only copy;
> the wrapper moves it beside the audit log and lets the clean run.

> Source:
> `doc/planning/cli-git-save-and-go-on-behaviours-and-their-refusals.md:108-111`

What is lost under `main` today:
nothing.
The copy is kept and the place is pruned by age and size.

What is lost when the answer is applied:
the nested repository's only copy,
which is the loss the owner was told about when the answer of the same day was given for the worktree removal:

> The owner was told that a review had deleted the only copy of a commit this way.

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:450`

So the state has been met by real runs,
the loss is on the record,
and the owner decided it on 2026-11-15 knowing it.
By the project's own sizing rule that is a fix with a control,
not one stated sentence,
and the control exists on the branch the issue names.

### The question as the owner would read it

No question is drafted.
The answer of 2026-11-15 selects the third of the three shapes the owner was shown,
and it is the latest word on the state.

### What the answer selects and what work follows

The answer selects:
the clean deletes the nested repository as real Git does,
one audit line is written before Git runs,
and the audit line names the command and what went.

One round on the wrapper's discarding guard does it:

- replace the move with one audit line written before Git runs,
  in `package/git-policy/cli/src/native/policy/policy_linked_worktree_nested_repositories.rs`,
  and drop the notice that names a place;
- decide what becomes of `set_nested_repositories_aside` (`package/git-policy/cli/src/native/conflict/discarded_nested_repository.rs:73`)
  and of the two helpers whose only production caller it is,
  `prune_after_save` and `fresh_saved_directory` (`rg --line-number 'prune_after_save|fresh_saved_directory' package/git-policy/cli/src` prints that caller and tests);
  the folder of saved copies itself stays,
  because `doctor` still prints its section and reads its limits (`package/git-policy/cli/src/native/health/doctor.rs:41`,
  `package/git-policy/cli/src/native/health/doctor_config.rs:27`);
- mend every specification and README passage that promises the copy (`package/git-policy/cli/SPEC.md:27568`,
  `:27603`,
  `:27627`,
  `:26299`,
  `:28463` and `:28474`,
  and `package/git-policy/cli/README.md:5003`);
- take the branch's own tests as the controls,
  the six the survey of 2026-12-02 lists for this state,
  of which `a_clean_that_would_delete_a_nested_repository_deletes_it_and_names_it` is the first;
- leave the interactive clean's transform alone:
  `package/git-policy/cli/SPEC.md:27626` runs such a clean with `--no-force -f` so Git keeps every nested repository itself,
  which saves no copy and prevents a deletion,
  and no answer speaks of it;
- leave the clone route's preflight alone,
  for the reason given under "The ages".

### What I could not source

- Whether the branch's six controls still pass,
  or even compile,
  against `main`:
  nothing was built.
- Whether any script or task of this repository reads a `saved-nested-repository` audit line (`rg --line-number 'saved-nested-repository' .` prints `package/git-policy/cli/README.md:5003`,
  the specification and the package's own records,
  and no script).
- What the audit line's field for "what went" is to be called:
  the answer names the content of the line and not its shape,
  and the round that writes it chooses the field with the audit record's existing vocabulary.

## Subject 3 (issue 6427): the two SPEC lines that say a process whose working folder cannot be read keeps its worktree

### Verdict: a record already answers it

The owner answered this on 2026-12-02 at about 21:56,
before this page was resumed,
and the two lines fall inside the very passage the answer names to be rewritten.
No question is owed,
and the question the session's handover said the questions round would carry has already been put.

### The ages

The passage on `main`,
with the two lines in it:

> The removal guard leaves out the command's own chain of parents (2026-11-14,
> answered by 18:19-05:00)

> Source:
> `package/git-policy/cli/SPEC.md:7959`

and,

> - The guard that refuses to remove a worktree a process works in leaves out the wrapper's own process and each of its parents,
> and no other process.
> - What stays:
> a process that is not one of those parents and whose working folder cannot be read still keeps its worktree.

> Source:
> `package/git-policy/cli/SPEC.md:7970-7973`

The answer the passage records is the owner's of 2026-11-14,
"Skip own parent chain":

> the owner chose "Skip own parent chain".

> Source:
> `package/git-policy/cli/SPEC.md:7968`

The code,
in its own words at the head of the module that decides it:

> This command's own process is read like every other one:

> Source:
> `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:120`

and,

> and taken to be outside when it started before the worktree was made,

> Source:
> `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:79`

The age rule entered at `b5e9eb9731` (2026-11-11T01:06:14-05:00),
"a process that hides its working folder keeps the worktree it could be in",
whose message gives its reason:

> worktree_process_inside.rs skipped every process whose /proc/<pid>/cwd could not be read,
> so a worktree was removed under a live process

> Source:
> `git show --format=%B b5e9eb9731`

Its doc was amended to name the miss as an open question at `2bfd8be2b2` (2026-11-15T09:58:13-05:00),
"the age that turns an unreadable read into "outside" is a guess at which processes move in,
not a proof";

the read of the mount table was added at `0ddeec6b268` (2026-11-30T13:06:49-05:00),
"a hidden process standing in its own mount namespace no longer keeps a landed worktree";

and the passage that states the age rule and the gap was added by the docs round `f3a66c20ad` (2026-12-02T19:12:55-05:00),
which is the merge that reported the two lines:

> ### A process older than the worktree,
> and the gap that is accepted

> Source:
> `package/git-policy/cli/SPEC.md:7980`

and its own merge message names the two lines it left:

> the report finds SPEC.md lines 7812 and 7813 contradicting the age rule it states under a heading of its own,
> left unchanged for the owner

> Source:
> `git show --format=%B f3a66c20ad`

Those two numbers do not hold at the merge.
7812 and 7813 are the lines in the round's own tree,
which is based on `9d6aeef2e9`,
where the sentence stands at `7813` (`git show 9d6aeef2e9:package/git-policy/cli/SPEC.md | rg --line-number 'still keeps its worktree'`).
At the merge `f3a66c20ad` the same sentence stands at `7897`,
because `main` had added 119 lines to that file between the round's base and the merge's first parent `b3721ef7bf`,
and on `main` today it stands at `7973`.
So the brief's "lines 7812 and 7813 at that merge" are the round's numbering,
not the merged tree's,
and the two lines are the same two lines in all three trees.

The answer,
the newest of all of these,
put to the owner through the question tool and read at 2026-12-02T21:56:46-05:00:

> The owner chose "Keep the code (Recommended)":

> Source:
> `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7226`

with the option's own text naming the passage and the rewrite:

> `SPEC.md:7959-7976` is rewritten to say what the guard does:
> it counts the command's own process and its parents,
> judges a process it cannot read by mount table and start,
> and records that this supersedes the 2026-11-14 answer and why.

> Source:
> `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7229-7232`

and,

> This answer supersedes the answer of 2026-11-14 for the removal's own process and its parents.
> What follows:
> one round rewrites the passage of `SPEC.md` the option names and changes no code.

> Source:
> `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7245-7247`

Which is newer:
the answer of 2026-12-02 is the newest thing in this section.
It supersedes the answer of 2026-11-14 in so many words,
which is why the two lines that carry the 2026-11-14 answer are the ones to be rewritten.

### What `main` does today

Two things,
and the two lines are wrong about both:

- The command's own process and its parents are counted,
  not left out:
  `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:120-131`,
  with the control `this_command_working_in_the_folder_keeps_it` at `package/git-policy/cli/src/native/worktree/worktree_process_inside_tests.rs:341`.
- A process whose working folder cannot be read is judged by its mount table and by when it started,
  and one that started before the worktree was made is taken to be outside it:
  `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:70-92`,
  `package/git-policy/cli/src/native/worktree/worktree_process_mount_namespace.rs`,
  with the controls `a_hidden_process_older_than_the_worktree_does_not_count` at `package/git-policy/cli/src/native/worktree/worktree_process_inside_tests.rs:937`,
  `a_hidden_process_younger_than_the_worktree_keeps_it` at `:956`,
  and `a_hidden_process_in_a_copy_of_these_mounts_keeps_the_worktree` at `:777`.

So the two lines are mended to say what the code does,
and the code is not changed to say what they do.
That is the answer the owner gave.

### Whether a real run has met the state, and what is lost

The state the code answers has been met by real runs,
and each has a record:

- The desktop's login services hide their folders,
  which is why the age rule exists at all (measured 2026-11-11 and again 2026-11-30,
  `doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md:468-480`,
  and `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:93-98`);
- a hidden process standing in a copy of the command's own mount namespace was read as outside and the worktree was removed under it,
  which is issue 6824,
  mended at `0ddeec6b268`;
- and while a screen stays locked,
  every merge that lands a branch leaves its worktree behind,
  which is the state the 2026-12-02 routing table records for the same guard (`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/` `routing-table-of-open-wrapper-issues-that-a-merge-names-slice-4-of-5.txt:520-524`).

What is lost when the state is met:
nothing is deleted that a person made,
because the rule errs toward keeping the worktree;
the cost is a folder left standing,
which a person removes by hand.
The other direction is the miss the owner accepted on 2026-11-15,
a hidden process that changes into a worktree after its start,
whose loss is the folder under it:

> a hidden process older than the worktree can open a file in it later,
> or change its working folder into it,
> and the removal does not see either,

> Source:
> `package/git-policy/cli/SPEC.md:7987-7989`

Searched for other records:
`gh issue list --state all --search 'working folder cannot be read worktree'` answers issues 6790,
6428,
6824,
6703 and 6791,
and none of them is this passage;
6824 is the mount-namespace state,
mended.

### The question as the owner would read it

No question is drafted.
The owner answered the state on 2026-12-02,
with the passage named in the option's own text,
and the two lines are inside that passage.

### What the answer selects and what work follows

The answer selects:
`SPEC.md:7959-7976` is rewritten to say what the guard does,
it records that this supersedes the answer of 2026-11-14 and why,
and no code changes.

One round does it:

- rewrite the section's heading,
  which says "leaves out the command's own chain of parents",
  and the two bullets at `:7970-7973`,
  so the passage says the guard counts the command's own process and its parents and judges a process whose folder it cannot read by its mount table and start;
- keep the passage's account of the cost the 2026-11-14 option carried,
  which no longer applies,
  as the record of why the answer is superseded;
- point at the age-rule passage at `:7980-7992` rather than repeat it,
  since that passage already says the gap the owner accepted on 2026-11-15;
- leave every control alone,
  `this_command_working_in_the_folder_keeps_it` among them,
  because the code is not touched.

### What I could not source

- Whether the 2026-11-14 answer's session wrote the same reading anywhere else that outlives it:
  `doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md` may hold one,
  and I read only its sections on the mount table,
  the gap and the cleanliness,
  not the whole page.
- Whether the round that rewrites the passage is queued:
  the handover's entry for the answer says "No round is briefed for either yet" (`doc/handover/cli-git-rust-implementation.md`),
  and that is the session's record,
  read at 2026-12-02T22:02:00-05:00.

## Seen on the way

- The round on issue 6383 gives,
  as its reason for leaving R9 open,
  that the clone route's preflight "shares `set_nested_repositories_aside`";
  by reading,
  the preflight shares the finder and not the move,
  and the sentence is worth correcting in that round's record page.
- `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:89-92` and `:116` still call the miss "an open question for the owner",
  where the owner accepted the gap on 2026-11-15 and the SPEC says so;
  the round that rewrites the passage may take the two doc sentences with it.
- The issue 6427 body's section "SPEC.md does not state the accepted gap" names the SPEC's silence,
  and the age-rule passage `f3a66c20ad` added on 2026-12-02 answers it;
  the age-rule passage `f3a66c20ad` added on the same evening answers the second half,
  and the first half is the code's own reading of the mount table.
