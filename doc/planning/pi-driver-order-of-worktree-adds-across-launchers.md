# Ordering the worktree adds of starts that come from several lists

## Status

Proposal,
first written 2026-11-27T04:31:05-05:00
(when the file last changed before this revision,
reached `main` at 2026-11-27T04:48:21-05:00 as merge `cd418f9477`),
revised 2026-11-29T07:12:40-05:00 against a gate read of 2026-11-29,
and revised 2026-11-30T09:09:29-05:00 so that what it says about an add's bound,
its attempts and its cancellation is what the driver does,
for [issue 6563](https://github.com/Aquaticats/Monochromatic/issues/6563)
and [issue 6741](https://github.com/Aquaticats/Monochromatic/issues/6741).
Unapproved and non-final:
this revision builds nothing,
changes no code and no test,
and the owner decides what happens about starts.
The round of 2026-11-29 read the proposal,
the gate read,
the sources in its worktree and the records quoted below,
measured the one record that outlives its scratch folder,
and changed no behaviour.
It started no add,
no round and no launcher,
and ran no `git worktree` command.
The round of 2026-11-30 read the driver's own account of the add
and changed this page alone.
One thing this page treated as open is built,
and neither round built it:
the add's bound,
which `f5b16c52ba` (2026-11-29T22:45:28-05:00) made the wrapper's silence,
as "What is in force today" says.

What this revision is:

- the gate read's findings carried here in its own words,
  under "What the gate read found",
  each with what this round decided about it,
  because the folder the read lives in expires a day after its last change;
- a dated section of what is no longer true since 2026-11-27,
  checked merge by merge against `main`;
- the decisions already on record that bear on the answer,
  quoted and checked against their files by a script;
- the questions rewritten so each stands alone,
  with a context,
  each answer's mechanism and permanent effect,
  a real example,
  and a ranking whose every adjacent pair says what it delivers;
- the order the questions must be answered in,
  at the head of this page;
- what the driver does now about an add's bound,
  its attempts and its cancellation,
  in "What is in force today",
  each sentence naming the commit that made it so,
  and a mark with the commit and the date on every sentence of the page that still described the fifteen-minute clock.

Two reviews of an earlier version are folded in.
The independent one,
from another vendor (`neuralwatt/nw-large`,
through the repository's advisor),
found the measured section overreaching.
The other is a Claude Sonnet gate read of 2026-11-29,
a same-vendor second pass rather than an independent one.
Its findings are High 1,
Medium 12,
Low 3,
and this revision weighs each one under "What the gate read found".

What is still not known,
said again under "What the figures support,
and what they do not":

- the number of adds in flight at which an add starts to miss its bound,
  because the count of adds is one cause among others and the same shape of crowd spans
  22 s to 684 s of copy across one day on this machine.
  The bound this was measured against was a clock of fifteen minutes,
  and `f5b16c52ba` (2026-11-29T22:45:28-05:00) made it the wrapper's silence,
  so what a crowd has to do to end an add is now leave it a whole window with no sign of work;
- which part of the ignored-state copy holds the time,
  the walk of the source's tree,
  the staging of its entries,
  or settling their modes after they arrive;
- how far a killed add had got,
  because a kill writes no record of its steps;
- whether a cap of any figure would have held,
  because nothing in this round started or capped an add;
- the host's I/O pressure per add,
  which nothing sampled at the time.

## The order these questions are answered in

Answered first,
before any work on this page is started:
the hold of 2026-11-18,
asked as question 1.
It is first because it decides whether thirty rounds at once with a worktree each is work this project wants at all,
and every other question here is either moot or much narrower if it is.
The handover's own order names it the same way:
"The morning's numbered order was the hold" (`doc/handover/cli-git-rust-implementation.md:3182`).

Answered next,
and what the rest is weighed against:
question 2,
whether a moment has come for the checkout's move onto its own dataset.
If that moment is near,
the add becomes seconds long and questions 3 to 7 are about a wait that is ending;
if it is far,
they are about a wait that stays.

Then,
in this order:

- question 3,
  what holds the order of adds today and what should hold it,
  because the answer decides whether question 4's second attempt and question 5's move of the copy are working on a crowd or on nothing;
- question 4,
  the add's second attempt,
  because whether one start tries twice is decided by how a slow add is judged,
  and needs no figure from the order.
  The bound half of that question was the owner's,
  and the owner answered it on 2026-11-29
  ("How a slow `git worktree add` is judged:
  a bound on silence",
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`);
  `f5b16c52ba` (2026-11-29T22:45:28-05:00) built it;
- question 5,
  whether the ignored-state copy leaves the add's waiting path before the migration,
  because it is a stopgap for question 2's answer and it changes what a run starts with;
- questions 6 and 7,
  the 360-second ceiling on a copy one command did not start,
  and the bound on the wrapper's `--help` answer,
  which was ten seconds when this page was written,
  and is three minutes since `5a07c5c8f4` (2026-11-29T23:16:12-05:00),
  which stand alone and may be answered in either order or not at all.

Answered by the owner's words already on record,
and so not asked:

- the migration's procedure.
  "You pick,
  I prepare (Recommended)" (`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
  "The moments everything stops") settles who chooses the moment and who prepares it.
  Only the moment itself is open,
  which question 2 asks;
- that the add's bound is a wall clock at all.
  That was open when this page was written:
  changing it was question 4's third answer,
  and nothing recorded decided it either way.
  The owner answered it on 2026-11-29
  ("How a slow `git worktree add` is judged:
  a bound on silence"),
  and `f5b16c52ba` (2026-11-29T22:45:28-05:00) built the answer,
  so an add is now ended only after it has shown no sign of work for one of the wrapper's two windows.

Taken off the owner's list and named as work,
because they are a defect or the author's own to correct,
under "Work this page takes off the owner's list":
the accounting line an add should write when it is ended for showing no sign of work,
the launcher clearing what its own last attempt left,
and the four wrong or aged passages the gate read found.

## What the gate read found

The read is `/home/user/temp/agent/gate-review-of-pi-driver-order-of-worktree-adds-across-launchers-2026-11-29/keep/review.md`,
written by a Claude Sonnet session of the same vendor as this project's coordinating session,
so it is a second pass and not an independent review.
It read the proposal at `3487c07d65`,
which holds the same text as its last change,
`bb59c7c82b`.
Its verdict was that the page is not ready to put to the owner,
with the fewest changes that would make it so.
Each finding below is given in its own words,
then what this round did with it:
**held** and what changed in this page,
**not held** with the line that shows it,
or **held and left open** with what closing it needs.

Of the sixteen findings,
fifteen are held,
one of them as a finding this round leaves open (M3),
and one claim inside the read is not carried,
which the section after the Low findings says.
No finding was found untrue of the page it read.

### High

#### H1. A start order is already in force, and the proposal never mentions it

The read's passage:
"the handover says 'Every ready item gets its round in the same turn,
all in one start list.
One list,
because three lists side by side overlapped 27 worktree adds and sixteen of thirty starts failed (issue 6563).
A further list starts once `ps -eo args=` shows no `git worktree add` in flight.'"

Held.
Checked at `doc/handover/cli-git-rust-implementation.md:3409-3413`,
which says exactly that,
and at line 4849,
"Never several lists side by side".
The `ps` sentence came later than the proposal:
`git log -S` puts "Never several lists side by side" in `bf29f99017`
(2026-11-27T03:14:07-05:00),
before the proposal's first commit `d4e3a65c50`,
and the paragraph holding the `ps` sentence in `4bbd9168dc`
(2026-11-27T20:47:03-05:00),
after the proposal's last change `bb59c7c82b`.

What changed here:
"What is in force today" is a new section,
question 3 offers the habit as an answer in its own right,
and the cost line the read called untrue is gone:
this page no longer says "no rule keeps the morning's shape",
because a rule of practice keeps it and the shape has not recurred.

### Medium

#### M1. The cost of a figure was overstated, and an experiment was offered that the rules forbid

The read's evidence:
the wrapper's timing record is retained across its rotation and holds 1,577 adds,
where the proposal read about seventy;
real starts write a line every day,
so a first-order figure can be read without starting anything on purpose;
and `AGENTS.md` rule `NLG` has no owner override to grant.

Held.
The record now holds 1,584 rows over three files (this round's count,
`scripts/timing-record.ts`),
and this page no longer says a figure needs an experiment the owner must authorize.
Where a figure is offered it names the command that reads it,
and where the record cannot settle a question the page says so.

#### M2. Option A's example contradicted its own con, and its anchor was not "light load"

The read's evidence:
"thirty adds of seconds each" against the same option's "would still run after the route serves the add";
the 57.6 s sample is one add under diagnostics,
whose record says "under other load",
never "light load",
and does not date it 2026-11-23;
its three parts sum to 54.7 s,
not 57.6 s;
and with few rounds running an add's copy takes 5 s to 14 s.

Held.
This page measures lone adds from the record instead:
1100 of its 1,584 rows had no other returned add in flight at any moment of their life,
and on 2026-11-27 the 160 of them took 8.4 s to 514.9 s with a median of 13.0 s
(`scripts/timing-groups.ts`).
So the floor is about ten seconds and not "most of a minute",
and Option A's benefit now lies where the page says it does:
in the crowded regime,
which is unmeasured until step 22's storage half runs.
The contradiction is gone:
Option A's example now says what a person sees today,
which is a clone plus the copy.

#### M3. The central inference rests on a comparison with uncounted work

The read's evidence:
the 03:30 group is compared with 01:50 while sixteen restarted worktrees were making owed copies of their own,
which are not adds and write no timing line;
the "crowd of three" at 02:37 had 24 adds in flight by this page's own table;
and "forty-six rounds of other work running" is the issue's reading at 03:48,
eighteen minutes after the group.

Held and left open.
The trio's crowd of 24 is right and is now said plainly.
The 46 rounds at 03:48 come from the issue's comment,
which reads "measured on 2026-11-27 at 03:48-05:00 with 46 rounds running",
so this page now attributes that figure to its time and not to the 03:30 group.
On the confound itself the read is right that nothing here counts the owed copies:
the copy records under `monochromatic-git-policy-cli-worktree-copy/v1` name a worktree and hold no step times,
which this round checked by reading one,
so they cannot date a copy the way the read's check assumed.
The inference is therefore restated as what it is,
an inference with its confound named,
and the stronger evidence is the retained record:
same-second crowds of four or more adds on 2026-11-26 took 830 s to 2221 s per add,
against 15.2 s to 104.3 s for the same-second crowds of 2026-11-27 02:11 and 02:21.
That is a factor of twenty at a similar count,
which says the count is one cause and not the only one,
which is all this page needs.

What closing it needs:
the copies in flight at 03:30 rebuilt from the sixteen restarted runs' feeds.
This round did not run that check,
and the copy records cannot stand in for it,
so the finding stands as one this page answers in its own words and does not close.

#### M4. "None stood" was false, and the stage counts contradicted each other

The read's evidence:
fourteen stage folders born between 2026-11-26 21:26 and 2026-11-27 03:50 stand now.

Held.
`ls -ld --time-style=+%Y-%m-%dT%H:%M:%S .claude/worktrees/.cli-git-worktree-copy-*` lists fourteen,
born 2026-11-26T21:26:16 to 2026-11-27T03:52:46.
The page's "By 04:2x none stood" is gone,
and what a killed attempt leaves now says the stages stand.

#### M5. Several figures used a different day than the one named

The read's evidence:
53 rows by local day against the 70 by UTC day;
`git ls-files` and `git check-ignore` ranges taken from the 2026-11-26 evening;
and two different copy shares for one quantity.

Held.
This round's counts,
from the retained record (`scripts/timing-windows.ts`):

- the 2026-11-27 local day is 295 rows,
  of which 294 returned;
- of those 294,
  the copy is 22.1% to 98.6% of the add;
- of the 52 rows that the proposal could have read (the local day up to its own last change),
  the copy is 40.0% to 98.6%,
  which is where the page's old "40% to 96%" came from and where "22.1%" enters;
- `git ls-files` over the whole local day is 0.1 s to 21.3 s and `git check-ignore` 0.0 s to 7.1 s,
  so the old 159 s and 55 s were the 2026-11-26 evening's.

This page now states one range per quantity and names the day and the row count behind it.

#### M6. Question 3 stated its own numbers wrongly

The read's evidence:
twenty-four first attempts were killed,
so the second attempt rescued eight of twenty-four,
not eight of sixteen.

Held.
Question 4 says "eight of the twenty-four" and gives the retry's replacement as a reachable answer,
which the old question did not.

#### M7. The owner's records were cited in ways their text does not bear out

The read's evidence:
"B:
switch now" answered when to switch the session's wrapper build,
not why worktrees were still made the old way;
"which step 10's clone replaces" is the coordinating session's sentence;
the owner's words of 2026-11-26 were never quoted or linked;
and "the owner's own answer to the wait,
recorded twice" names two records that answer other questions.

Held.
Every passage this page rests on is quoted from its file under "The decisions already on record",
with the file and lines,
and a script checks each quotation against its file.
"Recorded twice" is gone,
and Option A's pro now says which of the owner's answers it rests on,
which is the answer about the checkout becoming its own dataset,
and not an answer about an add's wait.

#### M8. The questions were bundled and none stood alone

The read's evidence:
each question leaned on the page's own sections and on phrases defined elsewhere;
question 1 bundled who holds the order with whether the hold stands;
question 4 bundled moving the copy with the 360-second ceiling;
question 5 was not the owner's at all;
and no question let the owner pick D or E.

Held.
Every question below opens with plain words for a reader who has read nothing else,
its options carry the mechanism and what it gives up,
and the accounting question is now work rather than a question.
The ceiling has its own question.

#### M9. The options fell short of the rules on describing an option

The read's evidence:
Option A did not say what it changes for good and its example contradicted its con;
C bundled reporting with a growing bound;
D's and E's examples were abstract;
and none of C,
D or E showed the text a person would read.

Held.
C is split into two options,
each option's permanent change is stated,
and each option quotes a line this repository prints today where one exists.
Two options have no such line,
and they say so instead of inventing one.

#### M10. Some adjacent pairs were ranked by effort or by preference, not by delivery

The read's evidence:
"B needs no figure" is a cost;
C over D rested on the owner's words and on the inference of M3;
and D's numbered slots are a limit over the whole repository too.

Held.
The ranking below is by what a person gets;
each adjacent pair says what the higher one delivers that the lower does not;
and D's unit is stated precisely against E's,
which is where the difference lies.

#### M11. Options and pieces were missing

The read's evidence:
no bound on silence,
although the wrapper already ends a child after a silence;
no closed-loop stagger inside a list,
although the batch's twenty-second stagger is an open clock;
no option for the preflight's bound,
although it refused eight starts where the add has refused none since the incident;
and the sibling questions were not linked.

Held.
Options F and G are new,
the preflight has its own question,
and the sibling questions are named under "Related questions in the same file".

#### M12. Question 1's second branch was offered without the records that bear on it

The read's evidence:
the hold's record still says "The hold on other work stands",
the 64 was given under that hold,
and the owner asked on 2026-11-27 and again on 2026-11-29 to parallelize better.

Held.
Question 1 quotes all four of those records side by side and says that they can be read to answer it either way.

### Low

#### L1. The status time was after the file's last change

Held.
The status now gives the last change's time and the merge's.

#### L2. Citation slips

Held.
Every `path:line` this page cites is checked against its file by a script,
and the clone-route paragraph is cited at the heading that holds it,
`package/git-policy/cli/README.md:817`,
under "What it does" at line 139,
and not under "State on disk".
The free-space refusals between the preflight and the add are named in "A start waits on five things".

#### L3. Aged or uncited figures

Held.
The size of the move is stated in the units its record uses (5,546 MiB and 32,604 MiB measured 2026-11-18T21:05:28-05:00),
the 25 ms and the 46 rounds are attributed to the issue's comment,
and the counts that this round measured carry the command that measured them.

### What this round did not hold

One claim of the read is not carried:
its grouping of the record into "72 groups of four or more" adds started within 120 s.
This round's grouping gives 59 such groups,
8 of which hold an add of 600 s or more,
all between 2026-11-26 17:42 and 2026-11-27 03:30
(`scripts/timing-groups.ts`).
The read's conclusion survives the difference and is stated here with this round's count.

## What is no longer true since 2026-11-27, merge by merge

Everything below was checked against `main` as this round's worktree has it,
at `3911483996` (2026-11-29T06:48:38-05:00),
and the commands are named so a later reader can repeat each.

### The driver's add is unchanged

`git log --format=%h cd418f9477..HEAD -- <each file>` answers with no commit for `src/worktree-of-a-run.ts`,
`src/batch-list.ts`,
`src/going-runs.ts` and `src/git-wrapper-preflight.ts`.
So every line this page cites in those files still stood where it said at `3911483996`:
the twenty-second stagger at `package/pi-shared/subagent-driver/src/batch-list.ts:23`,
the fifteen-minute bound at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:48`,
the two attempts at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:64`,
and the ten-second preflight at `package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts:51`.
One driver file the page relies on did change,
`src/start-pi-run-in-a-worktree.ts`,
in `52fb850149` (2026-11-27T13:42:52-05:00),
which clears a finished run's scratch folder beside its `keep/`,
and it does not touch the add.

That check held at `3911483996`,
and the add has changed since.
`f5b16c52ba` (2026-11-29T22:45:28-05:00) rewrote the add's bound,
added the four files that read a sign of work,
and left the two attempts as they were;
`72b4a9b9c4` (2026-11-29T23:56:40-05:00) is what made the driver's own records say so.
So of the four lines named above:

- the fifteen minutes is no longer the add's:
  it bounds the `git worktree remove --force` that clears what an ended attempt left,
  at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:69`,
  and the line at `:48` now holds the TSDoc of `GitRunner.silenceWindows`;
- the add itself is judged by the wrapper's two quiet windows,
  `package/pi-shared/subagent-driver/src/quiet-windows-of-the-git-wrapper.ts:43` and `:49`,
  which `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:349` hands to it;
- the two attempts stand at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:86`;
- the line at `:64`,
  which the page cited for the attempts,
  is now blank inside the TSDoc above that constant;
- the twenty-second stagger stands at `package/pi-shared/subagent-driver/src/batch-list.ts:23`.

The preflight named above is a second thing this page is behind on,
and it is not this revision's:
`5a07c5c8f4` (2026-11-29T23:16:12-05:00) replaced its ten seconds with a silence of five that announces the wait
and an answer bound of three minutes,
so the line this page cites at `package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts:51`
is no longer that bound.
Question 7 still asks whether the ten seconds should stay,
and correcting it is left to a round of its own.

### The stage reaping is built, and no release carries it

`0f31ac0d9f` (2026-11-28T21:24:57-05:00,
which closes issue 6699) gives a stage a record of the process that made it,
in a `.maker` file,
and removes a stage whose maker is proved gone.
`6ca683b1f9` (2026-11-28T23:41:08-05:00,
issue 6703) stops that removal taking a stage a live command is filling.

Neither is in the release installed here:
`git merge-base --is-ancestor 0f31ac0d9f 4c12613fd1` answers no,
6ca683b1f9 likewise,
and `4c12613fd1` is `0.6.1-alpha.55`,
which is the release the record's newest rows report.
The fourteen stages standing now carry no `.maker` beside their claim:
the 505 files under `.git/monochromatic-git-policy-cli-worktree-copy/v1` are 14 `.add`,
14 `.stage` and 477 `pending`.

What that does to this page:
the issue's third owed item no longer needs a record designed,
a release carrying `0f31ac0d9f` reaps the stages a killed add leaves,
and Option D keeps its stale-claim problem,
because a claim still needs a proof that its owner is gone,
which the wrapper has now built once and another launcher could reuse.

### The fourteen stage folders still stand

`ls -ld --time-style=+%Y-%m-%dT%H:%M:%S .claude/worktrees/.cli-git-worktree-copy-*` lists fourteen,
born 2026-11-26T21:26:16 to 2026-11-27T03:52:46.
The handover says they are the coordinating session's next item and then the owner's
(`doc/handover/cli-git-rust-implementation.md:3365-3370`),
and the read of the owed-copy proposal comes first
(issue 6557).

What that does to this page:
what a killed attempt leaves says the stages stand,
and the accounting option no longer claims a kill costs nothing lasting.

### A start order is in force, as a habit

The handover holds the one-list practice at `doc/handover/cli-git-rust-implementation.md:3409-3413`,
and repeats it at line 4849.
It is not code and not an owner's decision:
`git log -S` gives `bf29f99017` for the one-list sentence and `4bbd9168dc` for the `ps` condition,
both the coordinating session's.

What that does to this page:
question 3 offers the habit as a real answer,
Option D is no longer the only way a count could hold,
and Option F is the smallest way to put the habit into code.

### An add is about ten seconds when nothing else runs, and 8.4 s to 514.9 s on one day

The record holds 1,584 rows over its file and its rotated `.6` and `.7`,
of which 1,565 returned (`scripts/timing-record.ts`).
Of those,
1,100 had no other returned add in flight at any moment of their own life.
On 2026-11-27 the 160 lone adds took 8.4 s to 514.9 s with a median of 13.0 s;
on 2026-11-28 the 78 took 8.7 s to 308.2 s with a median of 38.7 s;
on 2026-11-29 the 22 took 9.8 s to 105.3 s with a median of 12.7 s
(`scripts/timing-groups.ts`).

What that does to this page:
Option A's benefit is stated for the crowded regime and not as a floor,
and "even alone an add on this checkout pays most of a minute" is gone.

### Option A's route: pieces merged, nothing installed

Seven merges since 2026-11-27 build pieces of the route and reach no command.
Each one is named with its merge time,
because a reader checking the page against `main` meets them in that order:

- `18327d05f6`,
  2026-11-28T05:13:00-05:00:
  step 19's guest arms and its reboot arms;
- `b30ef786e0`,
  07:14:34:
  step 22's guest-half gaps;
- `871e0be314`,
  07:28:29:
  the shutdown unmount's body;
- `ce0d52a686`,
  08:01:21:
  the private propagation step;
- `75ef5f7304`,
  16:17:59:
  step 21's guest arms for dependency repair and watches;
- `418a5f0dc2`,
  16:56:18:
  the doctor's route facts,
  read from the live system;
- `1964c038f1`,
  23:10:51:
  the forced act threaded down from the crate root.

The three built ahead and unwired say so in their own merge subjects.
The statements this page relies on are all still where they were:
`package/git-policy/cli/SPEC.md:281` says of step 19's files that "no release installs them yet",
`package/git-policy/cli/README.md:3790` says the copy skip "is not built yet",
and the runbook's first section says so of the whole page of steps.
Nothing of the route is installed on this machine,
and every add the record holds still names `route: "Git's checkout"`.

What that does to this page:
Option A is unchanged in what it delivers and in what it waits for,
and its example keeps the two doors apart,
because the dataset door is still closed and the clone rung's door is open but declines here by its size rule.

### The clone rung declines on this tree by a size rule

Every add this machine records on this checkout names `route: "Git's checkout"` and carries a `slowRoute` note
whose template the wrapper builds at `package/git-policy/cli/src/native/worktree/worktree_clone_rung_limits.rs:397`:
"the clones would copy {} bytes of the tracked files of {},
below the {} a tree with changes needs on ZFS for the clone to be quicker than Git's own checkout".
The row this round read at 2026-11-29T06:53:40-05:00 fills those holes with 566137047,
the checkout's path and 762000000.
That boundary is `THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG`
(`package/git-policy/cli/src/native/worktree/worktree_clone_rung_limits.rs:124`),
which its own doc calls "Provisional and open to the project's veto,
and to a lower value once a size below this tree is measured a win on ZFS".

What that does to this page:
Option A now names two routes to a cheap add,
not one:
the ZFS dataset clone that question 2 is about,
and this clone rung,
which is built and declines here by a measured boundary.
Lowering that boundary is not an answer to any question below,
because it needs a measurement no round has taken,
and it is named so the owner knows the second door exists.

### Issue 6563 is open, with one comment

`gh issue view 6563` reads state OPEN,
one comment at 2026-11-27T08:53:41Z,
and no owner answer.
The questions file still holds this proposal's entry
(`doc/handover/questions-for-the-owner.md:499-515`),
which this round does not edit.

### No add is recorded as killed since the incident, and one came within 92 s of it

The start-failure logs under `~/temp/agent/pi-runs` hold sixteen blocks of an add that failed both attempts,
all written on 2026-11-27 between 10:02:20Z and 12:05:35Z,
and none later
(`scripts/start-failure-blocks.ts`).
The same logs hold eight blocks of a refused preflight,
the last at 2026-11-28T03:41:13Z.
From 2026-11-27T12:05:35Z on the record holds 421 adds,
one of them 600 s or longer,
the longest 808.1 s at 2026-11-27 23:02 with 19 rounds running,
92 s under the fifteen-minute bound the driver then had
(`scripts/timing-since-incident.ts`).

What that does to this page:
the morning's shape has not recurred in two days,
which is evidence about the habit and not about a bound,
and a slow add could still come within a tenth of its bound with almost no crowd of adds,
which is why the bound on silence was offered as an option.
The owner chose it on 2026-11-29
("How a slow `git worktree add` is judged:
  a bound on silence"),
and `f5b16c52ba` (2026-11-29T22:45:28-05:00) built it,
so an add is now waited for while it shows work and ended only after a whole window without any.

### What each change does to each option

Each option,
and the changes since 2026-11-27 that bear on it:

- Option A,
  the clone route:
the ZFS steps merged since build the route's pieces and install none of them,
so the first door still waits on the migration,
  a release and the skip;
the clone rung's size boundary is the second door,
  built and declining here;
and the lone-add figures put A's floor at about ten seconds and not a minute.
- Option B,
  the copy off the add:
`30d7ee55b8` keeps a stage that a live command is filling,
  by reading the `.taking` marker the claim already carries,
and no release carries it;
the thirteen unfilled worktrees remain the evidence of its cost.
- Option C1,
  the accounting line:
unchanged and unbuilt,
and the driver still reads `/proc/pressure` nowhere;
the 421 adds since the incident are the population in which a kill would be described.
- Option C2,
  a growing bound:
unchanged;
the eight survivors that ended three to 123 s inside the bound are what it aims at,
and no measurement has sized a function.
- Option D,
  a claim per add:
the wrapper now carries a proof of death for a stage's maker,
which D could reuse and which no release installs;
the by-hand `ps` condition is still the only count in force.
- Option E,
  one queue:
unchanged,
  and still barred by `NLK` as the rules stand.
- Option F,
  a closed loop inside a list:
the twenty-second stagger is unchanged,
so the second list of 2026-11-29,
  five adds with up to four in flight,
  is still what it would prevent.
- Option G,
  a bound on silence:
chosen by the owner on 2026-11-29 and built in `f5b16c52ba` (2026-11-29T22:45:28-05:00),
so this is the one option here that is no longer a proposal;
`CLI_GIT_CHILD_WAIT_SECONDS` still ends a child only after its silence,
and the 808.1 s add of 2026-11-27 23:02 came within 92 s of the fifteen-minute clock then in force,
  which G takes out of an add's fate.
- Every option that leaves a killed add as it is:
the fourteen stages still stand,
so a kill still costs a stage until a release reaps it,
and no killed add yet says what crowd it met.

## What the record already says about this

Four of the owner's own positions bear on the incident,
and none of them is an agent's reading.

The hold of 2026-11-18,
still unanswered in its record:
"We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper."
([the hold](../decision/heavy-worktree-use-waits-for-the-zfs-route.md),
"From lines 44596 to 44599 of the old handover").

Up to 64 rounds at once,
and,
in the same record,
"The owner set no start rule beside the 64."
([the decision](../decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md),
"What it means").

On waiting and locks,
standing:
"Use as few locks as possible.",
"You should (almost) never be waiting.",
"Avoid serializing embarrassingly parallel work."
(quoted in [the ignored-copy record](cli-git-main-worktree-ignored-copy.md),
"2026-11-03T02:42:59-05:00 The settlement lock is gone from worktree add").
`AGENTS.md` rule `NLK` says the same of a lock:
"an unavoidable lock covers the smallest unit,
never a whole repository,
with its reason written beside it."

So the incident is the shape the 2026-11-18 hold was about:
thirty rounds,
27 adds at once,
on an add whose wait is the per-entry copy of the checkout's ignored files.
The owner's recorded answer to that wait is the copy the ZFS clone replaces,
decided in outline on 2026-11-18
("A:
 Own dataset (Recommended)",
[the ZFS route record](../planning/cli-git-zfs-worktree.md),
"Owner's answers of 2026-11-18") and made the agent's act on 2026-11-26
([the host-setup decision](../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md)).
What is left to decide is not whether that route is wanted but when the migration runs and what
holds until it is in place.

## The decisions already on record

Each passage below is quoted from its file,
and `scripts/check-quotes.ts` finds every one of them in that file with whitespace collapsed.
For each,
the options it binds are named.

### The hold on heavy worktree use

`doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md` holds the owner's sentence verbatim at
"From lines 44596 to 44599 of the old handover":

> We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper.

Its own Status says of the hold:

> The hold on other work stands,
> and the owner is asked about it with these figures.

Binds:
question 1.
Drop it,
and the rest of this page is about all rounds;
keep it,
and the rest is about the ZFS route's own rounds only.
It amends no option below directly;
it decides whether any of them is needed.

### How wide worktree work runs under the hold

> Up to 64 rounds at once.

Recorded at `doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`,
"The answer".
Two sentences of that record's own reading,
not the owner's words,
bear on the options:

> The owner set no start rule beside the 64.

> watching makes no start wait

Binds:
question 3,
options D and E,
which add a wait the owner has not asked for,
and option F,
which is a wait too unless the owner says a list's entries may not start their adds together.

### Spacing and memory limits an agent applied unasked

> I didn't tell you to apply the 3 minutes apart and memory test rules.

> Just because the 1st pool is 5 at a time doesn't mean you gotta limit yourself.

Both are the owner's words of 2026-11-26,
quoted at `doc/planning/pi-round-start-failures-and-what-would-stop-them.md:52-58`.

Binds:
question 3,
where any answer that spaces starts by a clock,
option C2's growing bound and option D's count included,
amends the first of these.

### The migration's procedure and its owner

> You pick,
> I prepare (Recommended)

> A:
>  Own dataset (Recommended)

The first is at `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"The moments everything stops";
the second at `doc/planning/cli-git-zfs-worktree.md`,
"Owner's answers of 2026-11-18".

Binds:
question 2,
which therefore asks only whether a moment has come,
and Option A,
whose premise is the second.

### What the migration changes for good

> Two sibling datasets under the home dataset:
> `monochromatic-git-checkout`,
> mounted at the checkout path,
> and the unmounted container
> `monochromatic-git-worktree-clone-datasets`.

> The immutable flag on the checkout path's covered entry in the home underlay.

> The boot and shutdown units,
> their drop-ins,
> and the propagation pair.

`doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
"What this page changes",
which also says what it does not do:
"enable ZED,
write `sanoid.conf`,
set `zfs allow`,
change any other dataset,
or reboot."

Binds:
Option A,
which now states these as its permanent changes.

### The two pieces Option A still waits on

> and no release installs them yet;

`package/git-policy/cli/SPEC.md:281`,
of plan step 19's files.

> The skip of the separate ignored-file copy after a successful clone fill is not built yet,
> so every rung still copies the ignored files.

`package/git-policy/cli/README.md:3790`,
under "The clone route's repair and its watches,
built and reached by no command" at line 3778.
That line was wrong and is gone from `README.md` since 2026-12-11T12:37:28-05:00:
an add the route serves never copies its ignored files at all,
which is stated under the same heading now.

The second quotation's consequence is wrong for the same reason (note added 2026-12-11T12:37:28-05:00).

Binds:
Option A,
whose con is now these two lines and not a guess.

### The order the batch starts entries in, and what it does not know

> Milliseconds between starting one entry and the next,
> which is what keeps a batch's starts from all asking for a slot at once.

`package/pi-shared/subagent-driver/src/batch-list.ts:20-21`,
above `BATCH_STAGGER_MILLISECONDS = 20_000` at line 23.

Binds:
option F,
which changes when the next entry's add begins and not when the next entry begins.

### The bound the add was killed at

This is the state of the question when this page was written.
The add was ended at a clock of fifteen minutes then,
and `f5b16c52ba` (2026-11-29T22:45:28-05:00) replaced that with the wrapper's silence.

> How long `git worktree add` may take,
> in minutes:
> making a worktree on this machine copies the checkout's ignored state,
> and the
> wrapper says so while it copies.
> Fifteen minutes is a bound rather than a measurement,
> sized for a loaded machine:
> on
> 2026-11-11 several adds ran at once,
> the wrapper reported one still copying after 110 seconds,
> and the two-minute bound every
> other git question gets killed it,
> which lost two reviews.

`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:42-46`,
which held `const WORKTREE_ADD_MINUTES = 15;` before `f5b16c52ba`,
and holds `const WORKTREE_CLEAR_MINUTES = 15;` now,
at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:69`:
the same fifteen minutes,
over the clearing of what an ended attempt left rather than over the add.
The add's own bound is the wrapper's two windows,
at `package/pi-shared/subagent-driver/src/quiet-windows-of-the-git-wrapper.ts:43` and `:49`,
and "What is in force today" says how they end an add.

Binds:
question 4,
whose bound half the owner answered on 2026-11-29.

### The wrapper's own bound on silence, which is Option G's shape

> How long one Git process that the wrapper starts for itself may show no sign of work before it is ended.

`package/git-policy/cli/README.md:6577-6579`,
of `CLI_GIT_CHILD_WAIT_SECONDS`,
"default `60` for a quick query step and `300` for a bulk step".
When this page was written that passage stood at `package/git-policy/cli/README.md:6311-6314`,
and it has moved down since;
the round of 2026-11-30 read it where it stands now.
The two figures are the wrapper's and not this page's.
The file that decides them is `package/git-policy/cli/src/native/push/child_class.rs`:
`PLUMBING_QUIET_WINDOW` is `Duration::from_secs(60)` at its line 72,
`OBJECT_QUIET_WINDOW` is `Duration::from_secs(300)` at its line 79,
and `PLUMBING_SUBCOMMANDS` at its line 107 names the subcommands that make a step a quick query.
`package/pi-shared/subagent-driver/src/quiet-windows-of-the-git-wrapper.unit.test.ts`
holds the driver's own copy of all three to that file and to the wrapper's README.

Binds:
Option G,
which borrows it,
and question 7,
because the preflight is a fourth call with a wall clock of its own.
Since `f5b16c52ba` (2026-11-29T22:45:28-05:00) it is the add's own bound as well.

### The one-list practice in force

> A further list starts once `ps -eo args=` shows no `git worktree add` in flight.

`doc/handover/cli-git-rust-implementation.md:3413`.

Binds:
question 3,
whose first answer is that this stays as it is.

## What is in force today

### A start waits on five things, and the add is one

A start is refused or made to wait by five steps,
in this order:

1.  the pool gate,
    which counts runs and refuses when every pool is full;
2.  the question whether the `git` the session would run is this repository's wrapper,
    which is `monochromatic-git-policy-cli --help` bounded at three minutes on the answer,
    with a line at five seconds of silence saying the wait is still going on
    (`package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts:82` and `:68`);
    when this page was written that bound was ten seconds at line 51 of the same file;
3.  the other checks before anything is made,
    which `startRefusalsIn` reads
    (`package/pi-shared/subagent-driver/src/checks-before-a-start.ts:272`),
    among them a prompt file that is not there and a base that does not resolve;
4.  the worktree add,
    ended after it has shown no sign of work for one of the wrapper's two quiet windows,
    and tried twice;
5.  the run's unit and Pi's own start.

The second step fails starts of its own on a loaded host.
The issue's comment of 2026-11-27T08:53:41Z records two starts refused at 03:48 that day with
"`monochromatic-git-policy-cli --help` did not answer within 10000 milliseconds",
and three timings of that same call a minute later of 8.8 s,
9.36 s and 3.98 s,
against a 25 ms measurement on an idle host it also gives,
while 46 rounds ran.
Those forty-six rounds are the load the adds of this document met,
and that comment asks this proposal to count the wrapper's own start cost as part of what a start waits on.
The same logs hold eight refused-preflight blocks in all,
the last on 2026-11-28,
where no add has been recorded as ended by its bound
(`scripts/start-failure-blocks.ts`).
The second step has changed since this page was written:
`5a07c5c8f4` (2026-11-29T23:16:12-05:00) gave it a silence of five seconds after which the launcher says it is still waiting,
and a bound of three minutes on the answer,
so the `10000 milliseconds` of those refusals is what it did then and not what it does now.

### A list starts twenty seconds apart, and each list starts its own adds

`start-pi-runs-from-a-batch-list` pushes every entry's start and then waits,
so entries do not wait for each other:

```ts
// package/pi-shared/subagent-driver/src/batch-list.ts:20-23
/**
 Milliseconds between starting one entry and the next, which is what keeps a batch's starts from all asking for a slot at once.
 */
export const BATCH_STAGGER_MILLISECONDS = 20_000;
```

```ts
// package/pi-shared/subagent-driver/src/batch-list.ts:508
    await wait(BATCH_STAGGER_MILLISECONDS,);
```

The entry's own start is pushed at `package/pi-shared/subagent-driver/src/batch-list.ts:500`,
and the loop that holds both is the one the lint comment above it explains.

The comment says why the stagger exists.
`README.md`,
"`start-pi-runs-from-a-batch-list`",
says only that entries start twenty seconds apart,
and nothing in the batch command knows another batch command exists.
That is the open clock option F closes:
it is safe while an add takes less than twenty seconds,
which is what the first list of 2026-11-29 saw (twelve adds of 9.8 s to 18.1 s),
and unsafe above it,
which is what the second list saw (five adds of 56.0 s to 141.5 s,
up to four in flight).

A start can also spend time in the pool gate before it makes anything,
so twenty seconds apart is the starts' spacing and not the adds'.
That morning the adds began 0 s to 7 s after their start's own schedule,
and every one of the thirty was in flight within three and a half minutes of the first.

### The add, its bound, and its second attempt

The add is `git worktree add` through the Git policy wrapper.
Since `f5b16c52ba` (2026-11-29T22:45:28-05:00) it is ended on silence and never on a clock:
an add that keeps showing work is waited for however long it takes,
and one that shows none for a whole window is ended.
The windows are the wrapper's own,
60 seconds for a quick query step and 300 for a bulk one
(`package/pi-shared/subagent-driver/src/quiet-windows-of-the-git-wrapper.ts:43` and `:49`),
quoted from `package/git-policy/cli/src/native/push/child_class.rs`,
and `CLI_GIT_CHILD_WAIT_SECONDS` gives both one figure of the person's own.
The launcher reads them from its environment and hands them to the add:

```ts
// package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:347-349
        // The add is judged by the wrapper's windows and never by a clock, so an add that keeps showing work is waited for
        // however long it takes (issue 6563).
        silenceWindows: windows,
```

What counts as a sign of work is `package/pi-shared/subagent-driver/src/signs-of-work-an-add-shows.ts`:
every line that is not one of the wrapper's two timer notices is one,
a timer notice is read for the step or the child it names and never for the seconds it counts,
and so are the bytes the add's process tree moves,
counted by `package/pi-shared/subagent-driver/src/disk-bytes-an-add-moved.ts`.
The add runs through `runWatchedCommand`,
which reads its lines as they arrive,
looks at its process tree every second,
and ends it with `SIGKILL` once a whole window has passed with nothing
(`package/pi-shared/subagent-driver/src/an-add-watched-while-it-runs.ts:386`).

One start still tries twice,
and that is what it did before `f5b16c52ba` too:

```ts
// package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:81-86
/**
 How many times one start tries to make its worktree. A first attempt ended for showing no sign of work leaves a partly made
 worktree and a registered path behind, so the next attempt starts by clearing what this start made, and one end does not lose the
 run.
 */
const WORKTREE_ADD_ATTEMPTS = 2;
```

Between the attempts the launcher clears what the ended one left,
and that clearing is another program with another job,
so it keeps a clock of its own:

```ts
// package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:55-69
/**
 How long the clearing of what a killed `git worktree add` left may take, in minutes.

 It bounds `git worktree remove --force` and never the add itself. The add's bound became progress on 2026-11-29
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "How a slow `git worktree add` is judged: a bound on silence"), whose deciding sentence is that "the add's bound is progress and no
 longer a clock", so a clock left over the add would make that sentence false. The clearing is another program with another job,
 reads no progress of its own here, and keeps the figure the two shared until then: a removal of what a killed add left took 25 to
 124 seconds on 2026-11-27, and this is a bound rather than a measurement, sized for a loaded machine.

 The history the two shared while the figure was the add's: fifteen minutes rather than a measurement, because on 2026-11-11
 several adds ran at once, the wrapper reported one still copying after 110 seconds, and the two-minute bound every other git
 question gets killed it, which lost two reviews.
 */
const WORKTREE_CLEAR_MINUTES = 15;
```

```ts
// package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:354-367
      // A failed add may have made the folder and registered the path before it was ended for showing no sign of work. Both are
      // this start's own, because the folder held no worktree when this began, so they are cleared and the attempt is made again.
      await git({
        folder: checkoutFolder,
        words: [
          'worktree',
          'remove',
          '--force',
          worktree,
        ],
        // The clearing is another program with another job, whose own progress this launcher does not read: it keeps a bound of
        // its own, which is a clock, and never a bound the add's decision covers.
        timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
      },);
```

So the fifteen minutes this page recorded is `WORKTREE_CLEAR_MINUTES` now,
`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:69`,
and it never touches the add:
`f5b16c52ba` (2026-11-29T22:45:28-05:00) moved it there,
and `72b4a9b9c4` (2026-11-29T23:56:40-05:00) is what made the package's README and these comments say so.
The line a start prints when an add is ended for its silence names the add,
the step it last said it was in,
the window that held,
and `CLI_GIT_CHILD_WAIT_SECONDS` as what changes it
(`package/pi-shared/subagent-driver/src/the-line-a-launcher-writes-when-an-add-shows-no-work.ts`).

### What a killed attempt leaves

The driver ends the wrapper with `SIGKILL` once the add has shown no sign of work for a whole window
(`package/pi-shared/subagent-driver/src/an-add-watched-while-it-runs.ts:386`),
so the wrapper never reaches its own cleanup,
and the machine keeps:

- the worktree folder and its registration in Git,
  because the second attempt's `git worktree remove --force` is what would clear them,
  and the last attempt is never followed by one
  (`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:351` is the condition,
  and the return is at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:352`);
- the branch the start made.
  The driver's `README.md`,
  "`start-pi-run-in-a-worktree`",
  says "when both attempts fail the branch the first one made is removed too",
  at `package/pi-shared/subagent-driver/README.md:1122`,
  and that is what the launcher tries.
  That morning it could not:
  every one of the sixteen failure lines ended "git refused to delete it (git branch --delete answered 1:
  error:
  cannot delete branch ... used by worktree at ...)",
  because the folder of the second attempt still had it checked out.
  So the record's expectation and the morning's outcome differ,
  and the folder is why;
- the stage folder `.claude/worktrees/.cli-git-worktree-copy-<id>`.
  Fourteen of them stand now,
  and the installed wrapper names each at every worktree command:
  "was left by an interrupted `git worktree add` and was not changed:
  no record of the object its creation made stands beside its claim;
  remove it yourself once nothing needs it".
  A release that carries `0f31ac0d9f` reaps the next ones,
  as "What is no longer true" says;
- the worktree's ignored state as a debt the wrapper records and later commands resume,
  in the wrapper's own words
  (`package/git-policy/cli/src/native/worktree_copying/worktree_copy_owed_copy_notices.rs:39`):
  "the first command run in that worktree makes it,
  and this command does not wait for it".

### Which step of an add waits

Issue 6563 quotes two wrapper lines that name steps,
one naming `git check-ignore` and one naming a bulk `git ls-files --others`,
and concludes the wait is after the copy the stage folder shows.
The wrapper's own record says otherwise about those two steps:

- `git ls-files` inside an add took 0.1 s to 21.3 s over the local day 2026-11-27,
  and 0.5 s to 3.1 s for this incident's adds;
- `git check-ignore` took 0.0 s to 7.1 s that day,
  and 0.1 s to 2.7 s for this incident's adds;
- Git's own checkout of the 26,850 tracked files (this round's count of the tree at that hour,
  `git ls-tree -r --name-only` at the commit before 02:37) took 6.5 s to 35.8 s for this incident's adds,
  and 200.5 s to 259.3 s for the four adds at 03:18;
- the ignored-state copy took 40.0% to 98.6% of the 52 adds the proposal could read,
  and 22.1% to 98.6% of the 294 that returned over that local day.

The wrapper's own `README.md`,
"What it does",
says what that copy is:
"the wrapper copies the ignored state of the source worktree into it without any lock",
and "State on disk" says it "clones files with a copy-on-write request,
in parallel on a large tree".
The checkout's ignored state was 39,692 entries that morning by the issue's own count;
the same read today gives 284,432 ignored paths by `git ls-files --others --ignored --exclude-standard -z`,
and 843 by the same call with `--directory --no-empty-directory`,
which count different things and neither confirms 39,692.
So thirty adds ask the same source for thirty copies of that tree,
and 27 at once ask for a million clone and record steps against one tree,
whatever the entry count is at the moment.

The project measured what one copy of that tree costs on 2026-11-20,
in a single add under diagnostics:
the copy of 38,700 ignored entries 57.6 s (walk 3.1 s,
copy by eight workers 18.4 s,
settling and modes 33.2 s;
32,404 entries cloned),
"under other load" by the record's own words
([the hold](../decision/heavy-worktree-use-waits-for-the-zfs-route.md),
"MEASURED ON ONE REAL ADD AFTER THE SWITCH").
Its three parts sum to 54.7 s,
and the record does not say why the whole is 57.6 s.
What the record does say is that settling the modes after the entries arrive is more than half of the copy.

## What was measured

Every figure in this section is a reading of what the machine did on 2026-11-27,
when the add was still ended at a clock of fifteen minutes.
That clock is gone from the add since `f5b16c52ba` (2026-11-29T22:45:28-05:00),
so a kill counted here is what the driver did then and not what it does now:
an add is ended today only after it has shown no sign of work for a whole window.
The figures stand as the record of that morning,
and "What is in force today" is where today's behaviour is.

### Where the figures come from

Everything here is read off what the machine left on 2026-11-27,
and off the wrapper's retained record,
which this round read again on 2026-11-29.
No add was started for this measurement,
and no cap,
delay or order was tried,
because an experiment of overlapping adds is synthetic load and this round's rules forbid it.

- `journalctl --user` for the three batch units of 02:37 and the restart unit,
  bounded by `--since`,
  `--until` and one unit at a time;
- the three batch lists' `.out` files under `~/temp/agent/pi-runs`;
- the run folders under `~/temp/agent/pi-runs`:
  a start makes its run folder 8 ms to 97 ms after its add returns,
  so a run folder's birth is when its add had ended;
- the birth times of the worktree folders `.claude/worktrees/pi-*`,
  which is when Git created the destination,
  0.3 s to 8 s after the add began;
- the birth times of the stage folders `.claude/worktrees/.cli-git-worktree-copy-*`;
- the wrapper's copy records in the checkout's Git directory,
  `monochromatic-git-policy-cli-worktree-copy/v1`,
  whose `.add` and `.stage` files name the worktree each copy was for,
  and whose `.maker` file,
  once a release writes one,
  names the process that made the stage;
- the wrapper's per-add timing record,
  `<the checkout>/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`,
  which holds one line per add that exited with the milliseconds of each step.
  It rotates by size,
  so a reader who comes later may find these lines gone;
  what this record uses from it is quoted here.
  This round read the live file and its rotated `.6` and `.7`,
  1,584 rows in all,
  and did not read `.1` to `.5`.

The limits of those sources:

- an add killed at its bound writes no timing line:
  the record holds a line for each of the fourteen adds of this round that returned and one for none of the forty killed.
  So nothing here knows how far a killed add had got,
  and today an add ended for its silence leaves the same gap:
  the wrapper's timing record is written by the wrapper when an add exits,
  and `SIGKILL` gives it no chance to write one;
- the birth time of a worktree folder is exact,
  and a first attempt's folder is deleted before its second attempt's is made,
  so for a worktree made twice the standing folder is the second attempt's;
- for the twenty-four first attempts that were killed,
  the folder is gone and the add's start is the batch's schedule,
  to within a few seconds;
  for the twenty-four second attempts the folder's birth less 0.3 s places the add.
  Every in-flight count beside a killed add carries that;
- the wrapper's copy records name worktrees and their maker,
  and say nothing about when a copy started or how far it got before a kill;
- the four `.unfilled` records that named thirteen worktrees without their ignored state at 04:2x have since been settled,
  so that figure is a one-time reading of 2026-11-27 and cannot be repeated:
  no `.unfilled` record stands under `monochromatic-git-policy-cli-worktree-copy/v1` today.

### What one add cost that day, and what it met

The wrapper's record for the local day 2026-11-27 holds 295 lines,
294 of which returned,
and beside each the copy's share of it.
Read in the order the adds began:

- 01:26 one add,
  36.0 s;
- 01:32 one add,
  110.4 s;
- 01:45 one add,
  66.5 s;
- 01:50 three adds that began together,
  27.9 s each,
  the copy 21.8 s of it;
- 01:51 two adds that began together,
  83.5 s each;
- 01:53 three adds that began together,
  60.6 s to 60.7 s each;
- 02:05 and 02:06 one add each,
  28 s and 26.8 s;
- 02:11 six adds that began together,
  98.0 s to 104.3 s each,
  the copy 93.9 s to 99.3 s;
- 02:18 one add,
  15.2 s;
- 02:21 six adds that began together,
  145.3 s to 151.5 s each,
  the copy 137.2 s to 140.3 s;
- 02:27 one add,
  28.1 s,
  the copy 40% of it,
  the least of the day;
- 02:37 to 02:56 the incident's own fourteen,
  153.6 s to 896.8 s;
- 03:11 one add of 360.1 s,
  and four started over 62 s from 03:18:26 to 03:19:28,
  of 716.1 s to 746.1 s each,
  with Git's own checkout 200.5 s to 259.3 s of those four,
  and the copy 62% to 70% of them;
- 03:30 and 03:31 five adds that began over 49 s,
  659.4 s to 795.1 s each,
  the copy 536.2 s to 683.5 s of it,
  with no more than those five of the record's own adds overlapping,
  while the issue's reading of the machine eighteen minutes later was 46 rounds;
- 04:10 one add,
  514.9 s,
  the copy 448.4 s of it.

Two things follow from that ordering,
and the second is the one this proposal turns on:

- the copy is the add at nearly every hour of the day,
  from 40.0% of one add at 02:27 to 98.6% of one at 02:56;
- the count of adds is one cause of its cost and not the only one.
  Three adds that began together at 01:50 cost 21.8 s of copy each;
  three that began together at 02:37 cost 143.4 s to 145.3 s;
  five that began together at 03:30 cost 536.2 s to 683.5 s,
  while the machine carried work the issue counted as 46 rounds later that hour,
  and while owed copies of sixteen restarted worktrees were running,
  which this record cannot count.
  The same shape of crowd spans a factor of thirty across the day,
  and what moved with it is the work the rest of the machine was doing.

### The thirty starts of 02:37

- Three lists of 11,
  8 and 11 entries,
  units started at 02:37:23.115,
  02:37:24.174 and 02:37:25.317.
- Their first adds began at 02:37:29.45,
  three of them within 42 ms of each other,
  and the thirtieth began at about 02:40:45 (its list's schedule,
  to within a few seconds).
- The most adds in flight at one moment:
  27,
  from about 02:40:45 to 02:43:24.
  Then 26 until 02:52:14.
- First attempts:
  6 returned,
  taking 153.6 s,
  154.0 s,
  154.7 s,
  339.5 s,
  865.9 s and 869.5 s;
  24 were killed at 900 s.
- Those 24 first attempts began between 02:38:03 and 02:40:45,
  with 7 to 27 adds in flight;
  none of them returned.
- Second attempts:
  24 began between 02:54:52 and 02:56:27,
  25 s to 124 s after their own first attempt was killed,
  a gap holding the removal of what that attempt left and the start of the next;
  8 returned,
  taking 776.7 s to 896.8 s,
  and 16 were killed at 900 s.
- The sixteen that failed both attempts were started again at 03:12:25 from one list,
  which needed no add at all,
  because each worktree was already there,
  and their runs began between 03:13:10 and 03:17:29.
- At 04:2x,
  13 of the round's 30 worktrees still lacked the checkout's ignored state:
  eleven of the sixteen restarted ones and two that had started on their second attempt.
  Their records gave two causes:
  "the ignored-state copy did not finish within the {seconds}-second ceiling one command holds for a copy it did not start,
  so it was stopped and its worktree's ignored files are still missing",
  which is the ceiling's own sentence at
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_ceiling.rs:123` with `{seconds}` filled as 360,
  and "ignored-state copy would overwrite differing destination entry" naming
  `.cache/cargo-shadow/stamps/package__git-policy__cli.json`,
  `.cache/cargo-shadow/lock` and `.cache/monochromatic-git-policy-cli-bin/git`.
  That reading is the one this page cannot repeat,
  because those `.unfilled` records have since been settled.
  So the issue's "the wrapper makes the owed copy at the first command in each" is true of the attempt and
  not of the outcome:
  the attempt was made and did not finish.

### Each add, and what was in flight during it

`A`,
`B` and `C` are the three lists,
the digit is the entry's place in its list,
and `add` says which attempt it was.
`began` and `ended` are local times on 2026-11-27,
`seconds` is the add's own length,
`at start` is how many adds were in flight at the moment it began,
`peak` the most that were in flight while it ran,
and `mean` the average over its own life.
A `seconds` of 900.0 is the bound that was in force that morning,
not a measurement of how long the work needed.
The times of an add that returned are the wrapper's own record of it,
exact;
the times of an add killed at its bound are the batch's schedule and the bound,
to within a few seconds.
This round checked the fourteen returned rows of this table against the retained record
and found each one at the second and to a tenth of a second.

```text
start  add  began     ended     seconds  at start  peak  mean
C1   1 02:37:29 02:40:04   154.7        1    24  13.8
B1   1 02:37:29 02:40:03   154.0        2    24  13.8
A1   1 02:37:29 02:40:03   153.6        3    24  13.7
A2   1 02:37:45 02:52:14   869.5        5    27  24.3
C2   1 02:37:45 02:43:24   339.5        5    27  21.7
B2   1 02:37:48 02:52:14   865.9        6    27  24.4
C3   1 02:38:03 02:53:03   900.0        7    27  24.7
B3   1 02:38:04 02:53:04   900.0        8    27  24.7
A3   1 02:38:05 02:53:05   900.0        9    27  24.7
C4   1 02:38:23 02:53:23   900.0       10    27  25.0
B4   1 02:38:24 02:53:24   900.0       11    27  25.0
A4   1 02:38:25 02:53:25   900.0       12    27  25.0
C5   1 02:38:43 02:53:43   900.0       13    27  25.1
B5   1 02:38:44 02:53:44   900.0       14    27  25.1
A5   1 02:38:45 02:53:45   900.0       15    27  25.1
C6   1 02:39:03 02:54:03   900.0       16    27  25.1
B6   1 02:39:04 02:54:04   900.0       17    27  25.1
A6   1 02:39:05 02:54:05   900.0       18    27  25.1
C7   1 02:39:23 02:54:23   900.0       19    27  25.0
B7   1 02:39:24 02:54:24   900.0       20    27  25.0
A7   1 02:39:25 02:54:25   900.0       21    27  25.0
C8   1 02:39:43 02:54:43   900.0       22    27  24.7
B8   1 02:39:44 02:54:44   900.0       23    27  24.7
A8   1 02:39:45 02:54:45   900.0       24    27  24.7
C9   1 02:40:03 02:55:03   900.0       24    27  24.4
A9   1 02:40:05 02:55:05   900.0       23    27  24.4
C10  1 02:40:23 02:55:23   900.0       24    27  24.3
A10  1 02:40:25 02:55:25   900.0       25    27  24.2
C11  1 02:40:43 02:55:43   900.0       26    27  24.1
A11  1 02:40:45 02:55:45   900.0       27    27  24.1
A4   2 02:54:52 03:09:52   900.0        9    24  23.3
B3   2 02:54:52 03:09:52   900.0        9    24  23.3
C3   2 02:54:52 03:09:52   900.0        9    24  23.3
B4   2 02:54:52 03:09:52   900.0       10    24  23.3
C4   2 02:54:52 03:09:52   900.0       11    24  23.3
A3   2 02:54:52 03:09:52   900.0       12    24  23.3
B6   2 02:55:02 03:10:02   900.0       13    24  23.4
C5   2 02:55:02 03:10:02   900.0       14    24  23.4
A5   2 02:55:02 03:10:02   900.0       15    24  23.4
B5   2 02:55:02 03:10:02   900.0       16    24  23.4
C6   2 02:55:02 03:10:02   900.0       17    24  23.4
A6   2 02:55:06 03:10:06   900.0       16    24  23.3
B8   2 02:55:20 03:10:20   900.0       17    24  23.2
A8   2 02:55:20 03:10:20   900.0       18    24  23.2
C8   2 02:55:21 03:10:21   900.0       19    24  23.2
C9   2 02:55:28 03:10:28   900.0       18    24  23.1
A7   2 02:55:38 03:10:35   896.8       19    24  23.0
A9   2 02:55:39 03:10:34   894.8       20    24  23.1
B7   2 02:55:45 03:10:34   888.5       19    24  23.1
C10  2 02:56:05 03:10:35   870.5       20    24  23.1
A10  2 02:56:10 03:10:36   865.4       21    24  23.2
C11  2 02:56:23 03:09:20   776.7       22    24  24.0
A11  2 02:56:26 03:09:46   799.6       23    24  24.0
C7   2 02:56:27 03:09:57   810.3       24    24  23.9
```

The eight second attempts that returned all ended between 03:09:20 and 03:10:36,
three to 123 s inside their 900 s bound,
and five of them 6 s to 8 s after the sixteenth killed add hit its bound.
That is the sign that the kills freed the host for the survivors,
which is why the bound on silence below is offered beside the retry.

### The stage folders, and what they say about the copy

The wrapper's copy records name the worktree each stage was filling,
so the pairing is read rather than guessed.
That corrects an earlier reading of this document:

- the four stages born at 02:39:39 were filling 6541,
  6540,
  6534 and 6536,
  which were not the three adds that began at 02:37:29 but four whose first attempts had begun 56 s to 76 s earlier;
- the five born at 02:56:15 were filling 6548,
  6537,
  6542,
  6546 and 6536,
  second attempts that had begun 55 s to 73 s earlier;
- for the adds that began at 03:30:37,
  the stage folder appeared 2 s after their copies began,
  and their copies ran for 536.2 s to 683.5 s.

So a stage folder appears somewhere between 2 s and 70 s into a copy,
and most of a copy's time passes after its stage exists.
The wrapper's own split of a copy of this tree agrees:
of 57.6 s,
the walk was 3.1 s,
the copy by eight workers 18.4 s,
and settling and modes 33.2 s.
Which of those the crowd stretches is not known,
and the record does not separate staging from settling.

At 03:46:25,
19 stage folders stood in `.claude/worktrees`,
nine of them born inside the incident's window:
four at 02:39:39,
and five of the six born at 02:56:15.
Fourteen stand now by `ls -ld` of the folder,
born from 2026-11-26T21:26:16 to 2026-11-27T03:52:46,
and what holds them is that no record of a maker stands beside their claim,
which the installed release cannot read.

### What the figures support, and what they do not

Supported:

- An add's own Git checkout is a small part of it in most adds,
  and the copy is nearly all of it,
  in every add that returned but the four at 03:18,
  where Git's own checkout took 200.5 s to 259.3 s of 716.1 s to 746.1 s.
- The copy's cost rose through that day by far more than the count of adds rose:
  21.8 s for three adds that began together at 01:50,
  93.9 s to 99.3 s for six at 02:11,
  137.2 s to 140.3 s for six at 02:21,
  143.4 s to 145.3 s for three at 02:37,
  and 536.2 s to 683.5 s for five adds that began together at 03:30,
  while the machine carried work the issue counted eighteen minutes later as 46 rounds.
- Every first attempt that began with seven or more adds in flight that morning was killed at its bound;
  the six that returned had all begun with one to six.
  That is one morning's line,
  not a threshold:
  three adds of 2026-11-28 began with 7,
  8 and 9 recorded in flight and returned in 197 s,
  262 s and 254 s.
- The second attempt rescued eight starts and lost sixteen;
  the eight it rescued took 776.7 s to 896.8 s,
  meeting the second wave's crowd of up to 24 adds rather than the first wave's 27.
- An add that hits its bound leaves its folder and its branch,
  writes no timing record,
  and its stage stays until a release that reaps it is installed;
  the sixteen failures cost the two waves plus the restart list,
  whose sixteen runs began within five minutes of its start.
- The copy's cost is not a per-add constant:
  three adds that began within four seconds of each other took 302.8 s,
  833.3 s and 833.5 s.
- Same-second crowds on 2026-11-26 took 826.0 s to 2221.0 s per add,
  against 15.2 s to 104.3 s for the same-second crowds of 2026-11-27 02:11 and 02:21,
  which is a factor of twenty at a similar count.

Not supported:

- A figure at which an add starts to miss its bound.
  The counts rose while every add ran,
  the same group spread over a factor of 2.75,
  and the same shape of crowd spans 21.8 s to 683.5 s across the day.
  A bound taken from these figures would be a guess,
  which is what the owner's words of 2026-11-26 refuse for a rule about starts.
- That the count of adds is what sets an add's cost.
  Five adds at 03:30 cost 536.2 s to 683.5 s of copy with the machine carrying work the issue read as 46 rounds,
  and three adds at 01:50 cost 21.8 s each while owed copies of restarted worktrees ran that this record cannot count.
  A cap on adds bounds one of the causes the figures show and not the one that moved most.
- Any claim that a cap of N would have held.
  No capped run was measured,
  and a cap moves the queue from the disk to the launcher without making the copy cheaper:
  thirty adds at four at a time still move the same entries,
  and the last of them starts after the first has finished rather than beside it.
  It does bound the kills,
  which is a different claim and not measured.
- Which part of the copy dominates,
  and what a killed add had done when the bound ended it.
  A kill writes nothing,
  so the issue's reading of the stage folders and this document's reading of the timing record cannot be reconciled.
- The in-flight figures of a killed add to better than a few seconds.
  An add that returned is placed by the wrapper's own record to the millisecond;
  a killed add's first attempt is placed by its list's schedule.
- What the host's I/O pressure was per add.
  The only reading is the issue's own (`some avg10=75.07` at 02:44),
  and nothing sampled per add.
- The number of entries of the checkout's ignored state as of 2026-11-27.
  The 39,692 is the issue's count,
  and the two calls this round ran today count different things.

### What this document corrects in the issue

- Twenty-four first attempts were killed,
  not thirty:
  six returned,
  three of them in 153.6 s to 154.7 s and three in 339.5 s to 869.5 s.
- The adds in flight read 26 at 02:44 and 24 at 03:03 by this reconstruction,
  against the issue's own `ps` readings of 27 and 26.
  The difference is what those readings counted and this one cannot:
  a `git worktree remove --force` of a killed attempt's leftovers copies and deletes as much as an add,
  and this reconstruction counts adds only.
- "the wrapper makes the owed copy at the first command in each" is right about the attempt and
  wrong about the outcome:
  13 of the round's 30 worktrees still lacked the ignored state at 04:2x,
  with the 360 s ceiling and "would overwrite differing destination entry" in their records,
  which is a reading of that morning and not of today.
- The killed attempts left stage folders that still stand:
  fourteen by `ls -ld` of `.claude/worktrees`,
  not none.

### What this round's evidence outlives

The journal read,
the stage and copy records,
the birth times and the four scripts this round wrote are in this round's scratch folder,
which expires a day after its last change.
What must outlast it is in this document,
and the wrapper's timing record is the one durable source,
rotating by size.

## What the issue owes, and what each thing needs

The issue lists four things as owed.
Only the first is about ordering,
and the other three are smaller and separate:

- shared order for adds,
  bounded by a measured figure.
  The options below are about this,
  and the figures above are what can be measured from what is left.
  What the order should be is question 3;
  that it needs no figure is what this page argues,
  and Option F is the way it needs none.
- an add ended for showing no sign of work says how many adds were in flight and what the host's I/O pressure was.
  The issue wrote this as "an add ended at its bound",
  which was the fifteen-minute clock then.
  An add that is ended writes no record,
  so the sentence has to come from the driver,
  which sees the add return or be ended and can count the adds in flight and read `/proc/pressure/io` at that moment
  (the driver reads `/proc/pressure` nowhere today:
  `grep -rn pressure src/` in the package finds nothing).
  This needs no figure decided and no owner's word,
  so it is work,
  under "Work this page takes off the owner's list".
- a start that fails after its attempts leaves no stage behind,
  or says which stages it left.
  The wrapper's own record now does what this item asked for,
  in `0f31ac0d9f` and `6ca683b1f9`,
  which reap a stage whose maker is proved gone and keep one they cannot judge;
  what is missing is a release that carries them.
  The narrower change,
  the launcher removing what its own last attempt left,
  is still worth doing and is also work.
- a control with a stand-in `git` that takes longer when more are in flight.
  No such control exists,
  and it would prove a bound only once a bound exists.
  The add has one since `f5b16c52ba` (2026-11-29T22:45:28-05:00),
  and `package/pi-shared/subagent-driver/src/an-add-watched-while-it-runs.unit.test.ts`
  drives it with the stand-in at `package/pi-shared/subagent-driver/src/stand-in-git-add-plays-fixture.ts`.
  A control could equally show the opposite,
  which is what this round's figures do:
  an add lengthens with what the machine is doing,
  and the count of adds is one part of it.
  Nothing here asks the owner about it.

## Options

Each option is designed until its problems show,
with its mechanism,
what it changes for good,
its pros,
its cons,
and what a person starting thirty rounds would see.
Effort to build is a cost stated,
and not what ranks it.
Where this repository prints a line that shows the option,
the line is quoted from a real run;
where none exists,
the option says so.

### Option A: an add cheap enough to need no order

Make the add a clone of the checkout instead of a checkout plus a copy of the ignored files.
There are two doors to that,
and this page names both.

The first is the route the wrapper takes before any other rung,
on a checkout that is the mount of the ZFS dataset named `monochromatic-git-checkout`:

```text
package/git-policy/cli/README.md:817-822, under "What it does"
On a checkout that is the mount of the ZFS dataset named `monochromatic-git-checkout`,
an add at `.claude/worktrees/<name>` takes a different route before any rung:
the slot is registered in Git first and locked with one sentence computed from the add's random nonce,
the checkout is snapshotted and cloned with `mountpoint=legacy`,
```

The second is the clone rung that already runs on any checkout,
and that declines here today by a size rule,
in the note the wrapper writes beside every add,
whose template is at `package/git-policy/cli/src/native/worktree/worktree_clone_rung_limits.rs:397`
and whose 2026-11-29 rows fill it with 566137047 bytes and 762000000.

What it changes for good,
for the first door,
in the runbook's own list:
two sibling datasets under the home dataset,
an immutable flag on the checkout path's covered entry in the home underlay,
`snapdir=disabled` on both,
root-owned configuration and the checkout record,
the boot and shutdown units with their drop-ins and the propagation pair,
and a root-owned ZED hook with its link.

Where its problems show:

- The migration stops every session in the checkout,
  so it runs at a moment the owner picks,
  and the decisions of 2026-11-18 and 2026-11-26 already make the preparing the agent's act.
  Until it runs,
  the first door delivers nothing.
- That route's remaining pieces are named,
  not built:
  plan step 19's files are installed by no release
  (`package/git-policy/cli/SPEC.md:281`),
  and the wrapper's `package/git-policy/cli/README.md:3790` says "the skip of the separate ignored-file copy after a successful clone fill is not built yet,
  so every rung still copies the ignored files".
  So the copy this document measured would still run after the route serves the add,
  until that skip lands,
  and an add on the clone route today is a clone plus the full copy.
  Nothing here says what that costs.

Note added 2026-12-11T12:37:28-05:00:
the consequence above is wrong.
`run_served` asks `run_a_zfs_add` first and returns its answer,
so an add the route serves never reaches the ladder's separate ignored-file copy,
and `README.md` and `SPEC.md` have said that since this note's moment.
A clone-served add has never been a clone plus the full copy.
The comparison drawn in this section therefore already holds for every add the route serves,
and a checkout the route declines still copies its ignored files.
- The second door needs no migration and is held back by a boundary its own doc calls provisional,
  and no measurement below this tree exists to move it.

What a person starting thirty rounds would see:
today,
a clone plus a copy,
which is what the record shows for every add on this machine;
once the skip lands and the migration has run,
adds of seconds each,
in any order,
with no wave to wait out and nothing to queue.
The nearest measured thing to that is plan step 22's guest half,
which measured a whole clone add on a small tree at a median 534 ms against ordinary Git's 352 ms
(`doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
"The add against ordinary Git"),
and that tree held no ignored entries.

Pros:
it removes the cost instead of ordering it,
which is the only option here that makes thirty starts faster;
it is the owner's own answer to the checkout's size and the wait,
recorded as "A:
 Own dataset (Recommended)",
and the hold's record names the same copy as what step 10's clone replaces;
it removes the stage folders and the owed copies a kill leaves,
once the reaping is in a release;
and it needs no figure for a start rule,
so the question the owner refused on 2026-11-26 does not arise.

Cons:
it waits on a host migration and on one piece not yet built;
its benefit lies where many rounds run,
and there it is unmeasured until step 22's storage half runs after the migration;
at rest it removes about eight seconds,
because a lone add is already about ten;
and it does nothing for a checkout that is not that dataset's mount,
which is what the second door is for.

### Option B: the copy off the add's waiting path

Leave the add its checkout and let the copy be somebody else's work.
The add returns once Git's own checkout is done,
records what it owes,
and the copy runs from a later command in that worktree,
which the wrapper already does for a copy a kill interrupted,
or from the commit service,
which already runs the pnpm relink from a record after the add returns.
The project has walked this way twice before,
in [the package-repair record](cli-git-worktree-add-package-repair-off-the-waiting-path.md)
and [the stand-ins record](cli-git-worktree-add-stand-ins-off-the-waiting-path.md).

What it changes for good:
the add stops holding the copy,
so the bound stops deciding a start's fate,
and the owed-copy record becomes the only thing that says a worktree is incomplete.
The second of those three landed without this option:
`f5b16c52ba` (2026-11-29T22:45:28-05:00) took the clock off the add,
so what B still changes is that the add waits for Git's own checkout alone.
That record already exists and already prints its line,
quoted above from `package/git-policy/cli/src/native/worktree_copying/worktree_copy_owed_copy_notices.rs:39`.

Where its problems show:

- The run starts without its dependencies.
  At 04:2x on 2026-11-27,
  13 of that round's 30 worktrees lacked the ignored state,
  and their runs were working in them.
  A run whose first commands need `node_modules` then pays the copy itself,
  under its own wall clock,
  which the driver's `package/pi-shared/subagent-driver/README.md:1200` names as a risk of the relink and not of this:
  "a run whose first commands need `node_modules` may read it while it is being rewritten".
- The copy then competes with the builds it was meant to unblock,
  so the machine's I/O does not fall,
  it moves.
- Something has to decide who runs the copy and when it is abandoned;
  the wrapper's 360-second ceiling for a copy one command holds is what failed those 13,
  so the ceiling is part of the design,
  and it is question 6 whether or not this option is taken.

What a person starting thirty rounds would see:
every start returns in the time of Git's own checkout,
6.5 s to 359.3 s that day by the record,
and each run's first minutes carry a copy it may not need yet.

Pros:
it needs no host change and no figure;
it is the smallest step toward Option A's shape,
since it moves the same work;
and it removes what still makes a start wait minutes,
which is the copy the add holds while it runs.

Cons:
the wait moves into the runs,
where it is bounded by a run's wall clock instead of the add's;
it makes a run's own report carry a failure it did not cause;
and the 13 unfilled worktrees show what an unfinished copy costs a run today.

### Option C1: accounting at the bound

Keep the add's shape and change what its end says.
An add that is ended for showing no sign of work writes how many adds were in flight and what `/proc/pressure/io` read,
in the line the driver already prints for a failed start.
No figure is decided,
no bound changes,
and nothing waits.
When this option was written the end was the fifteen-minute clock;
since `f5b16c52ba` (2026-11-29T22:45:28-05:00) it is the silence,
and the line a start prints when an add is ended already names the add,
the step,
the window and the variable,
so what C1 would add to it is the crowd and the pressure.

What it changes for good:
every ended add leaves a record of the crowd and the pressure it met,
which is what every later option needs to show itself,
and what the issue's second owed item asks for.

Where its problems show:

- It is a field and a count,
  and it makes nothing faster.
- The count is the driver's own and not the machine's,
  so a copy run by a restarted worktree,
  which is what confounded this page's own inference,
  is still outside it unless the wrapper counts too.

What a person starting thirty rounds would see:
the same wait as that morning,
with fewer mysteries on the next read.
A real line of the shape is in the logs of 2026-11-27
(`~/temp/agent/pi-runs/issue-6534-trash-removal-control-holds-threaded-start-failure.log`):

```text
GitCommandFailedError: git worktree add failed for /home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded after 2 attempts: Command failed: git worktree add /home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded fix/git-policy-cli-issue-6534-trash-removal-control-holds-threaded
```

The crowd and the pressure would join that line,
in the words the package's own `README.md` uses for a wait it names.

Pros:
it is the smallest change here,
it decides no figure,
it keeps every promise about not waiting,
and its record is what the other options would need to prove themselves.

Cons:
nothing a person feels gets faster;
and a killed add still leaves its folder and its branch.

### Option C2: a bound that grows with the crowd

Keep the add's shape and make the bound a function of how many adds are in flight,
so a crowded add may take longer than a lone one.

What it changes for good:
the bound stops being one number,
and every review of a kill has to read the function.

Where its problems show:

- The figures cannot size the function:
  the same group of three spread over 302.8 s to 833.5 s,
  and five adds at 03:30 took 536.2 s to 683.5 s of copy.
  A bound that grows with the count grows by a number nobody can state.
- A bound that grows with the load says the machine may be as slow as it likes,
  which is the shape of rule the owner refused on 2026-11-26.
- It reduces no work,
  stops no wave,
  and turns a killed add into a later-killed one.

What a person starting thirty rounds would see:
about as long a wait as that morning,
with fewer kills.
No line of this repository shows it,
because nothing prints a bound that changes.

Pros:
it would kill fewer working adds,
which is what the eight survivors of the incident suggest.

Cons:
the function is a guess dressed as a number;
and a killed add still leaves its folder and its branch.

### Option D: a claim per add that every launcher takes

Every add takes one of a fixed number of numbered slots before it starts,
and the number of slots is the bound.
The claim is a file made with `O_EXCL` or an atomic rename in a folder beside the worktrees,
named for its slot rather than for its worktree,
because a name per worktree never collides and bounds nothing;
an add that finds every slot taken recounts and waits.
The count is readable without a lock,
which is the shape the package already uses for pools:
`goingRunsNow` (`package/pi-shared/subagent-driver/src/going-runs.ts:342`) builds its list of holders
from `systemctl --user list-units --state=active,activating`,
which it asks at `package/pi-shared/subagent-driver/src/going-runs.ts:379`,
and from the launcher processes in `/proc`,
and reads each run's pool from the run's own command line,
which `package/pi-shared/subagent-driver/src/going-runs.ts:398` names.
A launcher could equally count live `git worktree add` processes,
which needs no claim file and no stale-claim proof,
and which is what the coordinating session does by hand today.

What it changes for good:
a number,
in one file beside the measured record of why it is that number,
and a wait in every add that finds the slots full.

Where its problems show:

- It must be taken by every launcher,
  including a person's own `git worktree add`,
  or it bounds only the launchers that know about it.
  Taken in the wrapper,
  the wait lands inside the add's own bound,
  so a queued add that shows no sign of work for a whole window is ended while it waits;
  taken in the driver,
  it covers the driver's launchers only,
  and a launcher waiting for a slot still holds its pool slot.
- A stale claim bounds somebody else's work forever unless its owner can be proved gone.
  The wrapper has that proof now,
  in `maker_standing`
  (`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_maker_standing.rs`),
  and reusing it is a design and not a file and a counter.
- Its unit is one slot per add,
  which is smaller than a queue:
  two adds never contend for one file,
  because each claims its own name.
- The figure is a rule about starts,
  which is the owner's to give,
  and the owner's standing words are "You should (almost) never be waiting" and
  "Avoid serializing embarrassingly parallel work".
- It bounds a cause the figures show is not the only one:
  five adds took 536.2 s of copy while the machine carried other work,
  and three adds took 21.8 s while owed copies ran.

What a person starting thirty rounds would see:
the batch printing how many slots stand and which worktree holds each,
entries starting in list order four at a time,
and thirty rounds beginning over eight rounds of whatever the copy costs at four.
No line of this repository prints that today:
the batch's own `WAITING:` line exists for the pool gate only
(`package/pi-shared/subagent-driver/src/retry-start.ts:319`),
and no batch of 2026-11-29 printed one.

Pros:
it bounds adds whoever takes it,
lock-free if the slots are numbered,
with a counting shape the package already uses;
each add's wait is visible where it happens;
and the figure sits in one file beside the measured record of why it is that figure.

Cons:
every launcher must take it,
so the wrapper or a shared package has to own it;
stale claims need a proof of death;
it adds a wait to a program whose documented promise and whose owner's words are that adds do not wait on each other;
and it bounds one cause of the cost among several.

### Option E: one queue that one command owns

One command owns a queue,
and every start asks it for a turn.
The queue is one folder,
each waiting entry a file named for its order,
and the command moves one entry per free slot from waiting to running,
the way a commit service works through the records left for it.

What it changes for good:
one setting and one printed position for the whole repository's adds,
and every add passing through one folder.

Where its problems show:

- It bounds only what asks it,
  so a start from another launcher,
  or a person's own `git worktree add`,
  is outside it.
- The queue is a lock over a whole repository's adds,
  and `AGENTS.md` rule `NLK` allows one only over the smallest unit,
  "never a whole repository",
  so this option is barred as the rules stand unless the owner changes that rule.
  Where Option D's unit is one file per add,
  this option's unit is the queue itself,
  and that is what makes the difference under `NLK`.
- A stuck entry stops the queue rather than one batch.

What a person starting thirty rounds would see:
one list,
one queue,
a printed position for each entry,
and a number it was told to keep.
No line of this repository shows it,
because nothing prints a queue position.

Pros:
the ordering is visible in one place,
the figure is one setting,
and the printed queue would have the shape of the `WAITING:` line the retrying start already prints.

Cons:
it is a repository-wide lock;
it bounds only the launchers that use it;
and it duplicates the counting the pool gate already does.

### Option F: a closed loop inside one list

Keep every other shape and change when an entry's add begins:
an entry's add starts when the previous add of the same list has ended,
or while fewer than a stated number of that list's adds are in flight.
The twenty-second stagger stays for the entries' own starts,
so runs still begin close together,
and only the adds queue behind each other.

What it changes for good:
the batch command's clock becomes a feedback loop,
so a list can never pile more adds on the machine than its own loop allows,
whatever an add's cost is,
and no claim file and no stale-claim proof is needed.

Where its problems show:

- It bounds one list and not the machine.
  Three lists still make three adds at once,
  which is what the incident's three lists did,
  and the coordinating session's `ps` condition covers the rest by hand.
- The number of that list's adds in flight is a figure,
  unless the answer is one,
  which needs no measurement because it is the count of lists.
- A run whose add waits still holds its pool slot,
  so a long list holds its slots longer.

What a person starting thirty rounds would see:
the entries' runs still starting twenty seconds apart,
each waiting for its own add rather than for the machine,
so the second list of 2026-11-29,
whose five adds took 56.0 s to 141.5 s,
would have taken about five add-lengths instead of seeing four in flight.
The first list of that morning,
whose twelve adds took 9.8 s to 18.1 s,
would look the same,
because an add shorter than the stagger is already its own order.

Pros:
it needs no figure if the loop is one add per list;
it is the handover's habit moved into the command the incident used;
it covers the launchers that use the batch command,
which is what all three lists of 2026-11-27 were;
and it costs a wait only where an add outlasts the stagger.

Cons:
it is a wait in the program,
which the owner's words discourage;
it covers no other launcher and no person's own add;
and a long add used to pass the fifteen-minute bound and be killed,
which `f5b16c52ba` (2026-11-29T22:45:28-05:00) took away,
so what is left of that con is that F answers no part of question 4.

### Option G: a bound on silence instead of on length

The owner chose this option on 2026-11-29
("Bound on silence (Recommended)",
"How a slow `git worktree add` is judged:
  a bound on silence"),
and `f5b16c52ba` (2026-11-29T22:45:28-05:00) built it.
The text below is the option as it was put,
which offered to keep the add's fifteen minutes as a backstop:
the build read that as the bound of the clearing,
not of the add,
because the answer's own "Changes for good" says the add's bound is progress and no longer a clock,
and a clock left over the add would make that sentence false.
So the fifteen minutes now bounds the `git worktree remove --force` that clears what an ended attempt left,
`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:69`,
and the add itself is bounded by the wrapper's two windows.

Keep the add's fifteen minutes as a backstop and stop killing an add that is working:
an add is ended only after it has shown no sign of work for a window,
which is the rule the wrapper already applies to the Git processes it starts,
`CLI_GIT_CHILD_WAIT_SECONDS` of "default `60` for a quick query step and `300` for a bulk step"
(`package/git-policy/cli/README.md:6577-6579`),
and the add already prints the signs that rule would read:

```text
monochromatic-git-policy-cli: `git worktree add` is still running after 5 seconds; it is in Git's own `git check-ignore`.
monochromatic-git-policy-cli: still waiting for git ls-files --others --exclude-standard --directory --no-empty-directory -z, a bulk step (process 930303) after 10 seconds; it is ended only after 300 seconds with no sign of work (CLI_GIT_CHILD_WAIT_SECONDS changes this).
```

Those two lines are copied from
`~/temp/agent/pi-runs/issue-6534-trash-removal-control-holds-threaded-start-failure.log`,
and the first is built at `package/git-policy/cli/src/native/worktree/add_standing_notice.rs:465`.

What it changes for good:
the add's bound stops being a wall clock,
and the rule that decides a kill becomes progress,
which the repository already uses for every other Git call it makes.
That is what the driver does since `f5b16c52ba` (2026-11-29T22:45:28-05:00).

Where its problems show:

- It needs a decision about what counts as work for an add:
  the wrapper's step notices are its own,
  and a copy that moves bytes slowly would be kept alive.
- It leaves the crowd uncounted and the wait long:
  an add would take 800 s and live.
- It changes the driver's kill and not the wrapper's,
  so the wrapper still has its own copy ceiling,
  which is question 6.

What a person starting thirty rounds would see:
the same long wait,
and no add killed while it was working,
which is what would have saved most of the twenty-four of 2026-11-27,
whose eight survivors ended three to 123 s inside the bound.

Pros:
it prevents the failure the issue records,
for every launcher and for a person's own add;
it reuses a rule the wrapper already applies;
and it needs no figure about how many adds run.

Cons:
a stalled add is still bounded,
so a wedged copy takes the silence window before it is ended;
it makes a heavily loaded machine take longer rather than fewer;
and it does nothing for the crowd.

## Ranking

Ranking:
A > G > F > B > C1 > D > C2 > E.

A above G:
A removes the copy,
so no add approaches any bound and a start waits seconds;
G only stops the kill of an add that is working and leaves the wait in the crowded band this page measured,
659.4 s to 795.1 s for the five adds of 2026-11-27 03:30.

G above F:
G prevents the failure the issue records even when the crowd comes from several launchers or a person's own add,
because it changes how an add is judged rather than who may add;
F bounds one list's own adds and leaves the wait of a crowded machine where it is,
which G does not shorten either.

F above B:
F keeps the copy on the add's path and stops a list piling adds on the machine,
so the copy stays near what one add costs;
B moves the same copy into the runs,
where a run pays it under its own clock and may start without `node_modules`.

B above C1:
B changes what a person's start waits for,
and C1 changes only what a killed add says.
Both leave the copy where it is,
and B's cost is that the wait moves into the runs,
which C1 does not do.

C1 above D:
C1 delivers the record every later option needs and adds no wait;
D delivers a cap,
and pays for it with a wait in every add and a figure nobody can size,
while it bounds a cause the figures show is not the only one.

D above C2:
D's bound is a count a person can state and see,
and C2's is a function of load the figures cannot size.

C2 above E:
C2 keeps adds parallel;
E serialises the whole repository's adds behind one queue,
which rule `NLK` bars as the rules stand,
and a stuck entry stops it rather than one batch.

The order is by what each delivers for someone starting many rounds on a loaded host.
A delivers the most and waits on a host migration;
G delivers no killed add and no speed;
F delivers a bounded pile per list;
B delivers a fast start and a slow run;
C1 delivers a record;
D and C2 deliver a bound and a wait;
E delivers a queue the rules bar.

A and B are not alternatives to each other only:
B is a stopgap for the wait A removes,
and questions 2 and 5 make "B now,
A when it arrives" reachable.

## Questions only the owner can answer

Each question below stands alone.
Each opens with plain words for a reader who has read nothing else in this page,
gives every answer's mechanism and what it changes for good,
and quotes an example from this repository's own history.
The option names A to G are this page's own labels,
and each question repeats what the option it names does.

### Question 1. Does the hold of 2026-11-18 still bind work that is not the ZFS route's own, and how wide may worktree work run?

Plain words:
on 2026-11-18 you wrote that this project should not use worktrees heavily before the ZFS parts of the Git wrapper exist.
Those parts are not installed yet,
and the wrapper still copies every worktree's ignored files one entry at a time,
which is the wait that hold is about.
Since then you have twice asked for more parallelism,
and 30 to 60 rounds at once have run with a worktree each,
in one start list rather than three.
The question is whether the hold still says something about that work.

The four records,
quoted:

- "We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper."
  (2026-11-18,
  `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md`),
  whose Status still says "The hold on other work stands,
  and the owner is asked about it with these figures."
- "Up to 64 rounds at once."
  (2026-11-23,
  `doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`),
  given under that hold,
  with no start rule beside it.
- "Update handover,
  tasks list,
  and parallelize better."
  (2026-11-27,
  `doc/handover/cli-git-rust-implementation.md:110-112`).
- "Can we parallelize better?"
  (2026-11-29,
  `doc/handover/cli-git-rust-implementation.md:3180`).

The answers:

- The hold stands for rounds that are not the ZFS route's own.
  Mechanism:
  no round outside the ZFS route starts a worktree until the route serves one.
  What it changes for good:
  the ZFS route's own rounds keep running under the 64,
  and every other kind of round waits.
  What it gives up:
  most of the parallel work of 2026-11-27 to 2026-11-29;
  such rounds wait in the questions file,
  where owner questions off the ZFS path already wait.
  Example:
  on 2026-11-27 thirty rounds of this project's wrapper and ZFS work ran in three lists and sixteen failed;
  under this answer they would have run one at a time.
- The hold no longer binds,
  and the 64 is the limit.
  Mechanism:
  nothing changes in code;
  the 64 stands and rounds of every kind run to it.
  What it changes for good:
  the hold's record gains the answer that closes it.
  What it gives up:
  nothing recorded,
  and the cost is the one 2026-11-27 showed when starts overlap,
  which question 3 is about.
  Example:
  2026-11-29 05:46,
  twelve rounds of mixed work started in one list and every one had a unit two minutes later.
- Leave it as it is:
  the hold is unanswered and nothing changes.
  Mechanism:
  the coordinating session keeps starting one list at a time and keeps owner questions off the ZFS path waiting.
  What it gives up:
  the record stays unanswered,
  and this question comes back.
  Example:
  the hold has stood unanswered since 2026-11-18 while 30 to 60 rounds at once ran with a worktree each.

A wrong answer changes how much work runs and not data.
It is a preference only you can state,
and the facts around it are records you already wrote.

### Question 2. Has a moment come for moving the checkout onto its own dataset?

Plain words:
the checkout could become its own ZFS dataset,
so that a new worktree is a clone of it rather than a checkout plus a copy of its ignored files,
which is why an add takes 8.4 s to 514.9 s alone on this machine and minutes when many run,
and why thirty adds at once passed the fifteen-minute bound the driver then had.
That bound is no longer a clock:
since `f5b16c52ba` (2026-11-29T22:45:28-05:00) an add that keeps showing work is waited for,
so a crowded host makes a start longer instead of killing it.
The steps that must exist first are listed in the handover (the route wired,
a release carrying it,
that release installed,
the removal in place,
plan step 19's migration run on this host),
and none of them is installed today.
Your standing answer about the moment is "You pick,
I prepare (Recommended)",
so the question is whether you want the moment picked as soon as those exist.
Two records speak to who runs it and they do not read alike:
the runbook says "Nothing in this page has been applied to this machine,
and no round applies it:
the migration,
the units and the property changes are the owner's acts",
and the decision of 2026-11-26 makes the preparing the agent's
("You apply,
logged (Recommended)").
This page follows the later decision,
and says so rather than hiding the runbook's sentence.

The answers:

- Yes,
  as soon as the preconditions are met.
  Mechanism:
  the coordinating session prepares each precondition and tells you when the moment is ready;
  you name the moment and it runs the migration while every session in the checkout is stopped.
  What it changes for good:
  the two datasets,
  the immutable flag on the checkout path's covered entry,
  `snapdir=disabled`,
  the boot and shutdown units and their drop-ins,
  the propagation pair,
  and a root-owned ZED hook,
  all listed in the runbook's "What this page changes".
  What it gives up:
  a stop of every session in the checkout,
  and a move of about 5,546 MiB without the worktrees (32,604 MiB with them,
  measured 2026-11-18T21:05:28-05:00),
  and a reboot on this machine's SSD can make uncommitted data unreadable,
  which is why everything is committed and pushed first.
  Example:
  the same route on 2026-11-26 already had the owner's answer for its host setup,
  "You apply,
  logged (Recommended)",
  and no step of the route is installed on this machine.
- No,
  at a moment you name later.
  Mechanism:
  nothing is prepared beyond what is already prepared,
  and the moment stays open.
  What it gives up:
  adds stay at about ten seconds with nothing else running and minutes with many,
  and questions 3 to 6 stay about a wait that is not ending.
  Example:
  every add this machine records on 2026-11-29 still names `route: "Git's checkout"` and copies the ignored state.
- Leave it as it is:
  the procedure stands and no moment is picked.
  Mechanism:
  the same as the answer above,
  said as a decision rather than as a waiting.
  Example:
  plan step 19's files were installed by no release on 2026-11-27 and by none on 2026-11-29
  (`package/git-policy/cli/SPEC.md:281`).

A wrong "now" is the one answer here that could lose data,
which is why the preparing is the agent's and the moment is yours.

### Question 3. What holds the order of adds today, and what should hold it?

Plain words:
on 2026-11-27 three start lists ran side by side and 27 worktree adds ran at once.
Each add copies the checkout's ignored files,
the copy gets slower as the machine is busier,
and an add was killed at fifteen minutes then;
twenty-four first attempts were killed and sixteen of thirty rounds failed to start.
That clock is gone from the add since `f5b16c52ba` (2026-11-29T22:45:28-05:00),
which ends an add only after a whole window with no sign of work,
so what the order still buys is a shorter wait and not a start that fails.
Since then the coordinating session has started rounds in one list and started a further list only when no add is running,
which is written in a handover and in no code and no decision record.
The question is what should hold that order.

The answers:

- Leave it as it is:
  the coordinating session's habit,
  written in the handover and in no code.
  Mechanism:
  one start list at a time,
  and a further list after `ps -eo args=` shows no `git worktree add` in flight
  (`doc/handover/cli-git-rust-implementation.md:3413`).
  What it changes for good:
  nothing;
  the habit is a person's.
  What it gives up:
  it binds only that session;
  another session and a person's own `git worktree add` are outside it,
  and a wait you have not decided is in force.
  Example:
  the second list of 2026-11-29 started 16 minutes after the first list's last add ended,
  which the habit decides and no program does.
- Record it as the project's rule,
  in a decision record.
  Mechanism:
  the same two sentences move from a handover into `doc/decision/`.
  What it changes for good:
  a rule about starts,
  with the failure it prevents on record.
  What it gives up:
  a rule you refused when it was an agent's guess on 2026-11-26,
  and it binds people rather than programs.
  Example:
  the "3 minutes apart and memory test" rule of 2026-11-26 was exactly a rule about starts that an agent made up and you withdrew.
- Make the driver keep the order within a list (Option F):
  an entry's add waits for the previous add of its own list.
  Mechanism:
  the batch command's twenty-second clock becomes a loop,
  so an entry's add begins when the previous add of the same list has ended,
  or while fewer than a stated number of that list's adds are in flight.
  What it changes for good:
  the batch command can never pile a list's adds on the machine,
  whatever an add costs,
  and no claim file and no proof of a dead owner is needed.
  What it gives up:
  a wait in the program,
  which your words discourage;
  coverage of that command's launchers only;
  and a long add used to pass the fifteen-minute bound and be killed,
  which `f5b16c52ba` (2026-11-29T22:45:28-05:00) took away,
  so F answers no part of question 4.
  Example:
  the second list of 2026-11-29 had five adds of 56.0 s to 141.5 s with up to four in flight,
  where a loop would have had one.
- A count every launcher takes (Option D):
  a fixed number of numbered slot files,
  one per add.
  Mechanism:
  an add makes one file named for its slot with `O_EXCL` or an atomic rename,
  recounts when all are taken,
  and removes its file when it ends;
  a slot whose owner cannot be proved gone is left alone.
  What it changes for good:
  a number in one file beside the record of why it is that number,
  and a wait in every add that finds the slots full.
  What it gives up:
  every launcher must take it or it bounds only those that do;
  a stale claim needs a proof of death,
  which the wrapper now builds for stages and which the driver would have to build again;
  and it bounds a cause the figures show is not the only one.
  Example:
  the pool gate already counts runs this way,
  from `systemctl --user list-units` and `/proc`
  (`package/pi-shared/subagent-driver/src/going-runs.ts:342`),
  and the coordinating session's `ps` condition is this option done by hand.
- Nothing:
  no order,
  and overlapping lists allowed again.
  Mechanism:
  nothing.
  What it gives up:
  the morning's shape can return,
  and this time no habit stands in its way.
  Example:
  2026-11-27 itself.

A wrong answer changes what a person's start command does (the third and fourth) or only words (the first and second).
It destroys no data:
an add ended for its silence leaves a worktree with an owed copy,
and the wrapper refuses to overwrite a differing destination entry.

### Question 4. Is the second attempt of an add worth keeping, and should its bound stay a wall clock?

What the owner answered,
and what the code does now.
The bound half was answered on 2026-11-29:
"Bound on silence (Recommended)",
"How a slow `git worktree add` is judged:
  a bound on silence",
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
`f5b16c52ba` (2026-11-29T22:45:28-05:00) built it,
and the second attempt stays as it was,
`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:86`.
So the two halves of this question have parted:
the question's own words below are the ones put when its bound was a clock,
and its bound half is no longer the owner's to answer.
The second attempt's half is still open,
and so is the sentence in "Work this page takes off the owner's list" about the launcher clearing what its last attempt left.

Plain words:
when this question was put,
an add that passed fifteen minutes was killed,
what it left was removed (another copy-sized wait,
25 s to 124 s that morning),
and the add was tried once more.
It is not what the driver does now:
an add is ended only after it has shown no sign of work for a whole window,
the wrapper's own 60 seconds for a quick query step and 300 for a bulk one,
and `CLI_GIT_CHILD_WAIT_SECONDS` changes both
(`package/pi-shared/subagent-driver/src/quiet-windows-of-the-git-wrapper.ts:43` and `:49`).
An add that keeps working is waited for however long it takes.
The fifteen minutes is now the bound of the clearing alone,
`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:69`,
so the clearing of what an ended attempt left waits no longer than that.
On 2026-11-27 the first attempts were killed twenty-four times;
the second attempt saved eight of those twenty-four and lost sixteen,
and keeping it failed 16 of 30 starts where dropping it would have failed 24.
The eight it saved ended three to 123 s inside the clock that was then in force,
five of them within 8 s of the sixteenth kill,
which suggests that the kills themselves freed the machine.
Those figures are what the second attempt's half of this question rests on,
and the clock's removal does not change them:
such an add would not be killed today.

The answers:

- Keep two attempts,
  and keep the wall clock.
  Mechanism:
  nothing changes.
  What it changes for good:
  nothing.
  What it gives up:
  sixteen starts waited thirty minutes before failing on 2026-11-27.
  Example:
  the failure line of 2026-11-27 quoted under Option C1.
  The clock half of this answer is no longer available:
  `f5b16c52ba` (2026-11-29T22:45:28-05:00) ended the add on silence,
  and putting a clock back over it would make the owner's "the add's bound is progress and no longer a clock" false.
- Drop the second attempt.
  Mechanism:
  one attempt,
  and a failure the moment the bound passes.
  What it changes for good:
  one attempt per start and no removal between attempts.
  What it gives up:
  the eight starts of twenty-four that the second attempt saved.
  Example:
  the same morning,
  where eight of twenty-four second attempts returned in 776.7 s to 896.8 s.
- Replace the wall clock with a bound on silence (Option G):
  an add is ended only after it shows no sign of work for a window.
  This is the answer the owner gave on 2026-11-29,
  and it is built:
  `f5b16c52ba` (2026-11-29T22:45:28-05:00).
  Mechanism:
  the rule the wrapper already applies to the Git processes it starts,
  `CLI_GIT_CHILD_WAIT_SECONDS`,
  "default `60` for a quick query step and `300` for a bulk step",
  applied to the add,
  reading the progress lines the add already prints,
  and the bytes its process tree moves on the disk beside them
  (`package/pi-shared/subagent-driver/src/an-add-watched-while-it-runs.ts`).
  What it changes for good:
  the bound stops being a clock and becomes progress.
  What it gives up:
  a decision about what counts as work for an add,
  and a heavily loaded machine takes longer rather than failing.
  Example:
  the wrapper already ends a child only after that silence,
  and an add prints `git worktree add` is still running after N seconds;
  it is in Git's own `git check-ignore`.
- A bound that grows with the crowd (Option C2).
  Mechanism:
  the bound becomes a function of how many adds are in flight.
  What it gives up:
  the function's size,
  which the figures cannot state (a factor of 2.75 inside one group),
  and a rule that lets the machine be as slow as it likes.
  Example:
  none,
  because nothing prints a bound that changes.

A wrong answer changes what a start does (fails or not) and not data.

### Question 5. Should the copy of ignored files leave the add's waiting path before the migration?

Plain words:
the add would return once Git has checked the files out,
and the copy of the ignored files (`node_modules`,
the build folders,
the toolchains' launchers) would run afterwards,
from the first command in that worktree or from the commit service.
A run would start sooner and might start without its dependencies.
Thirteen worktrees of the morning of 2026-11-27 still lacked them at 04:2x,
and their records blamed the 360-second ceiling one command holds for a copy it did not start,
which is question 6.

The answers:

- Yes,
  move it (Option B).
  Mechanism:
  the add records what it owes and returns,
  and the copy runs from a later command,
  as the wrapper already does for a copy a kill interrupted.
  What it changes for good:
  the owed-copy record becomes the only thing that says a worktree is incomplete,
  and a start waits for Git's own checkout alone.
  What it gives up:
  a run may meet a missing `node_modules` in its first minutes,
  and somebody has to decide who runs the copy and when it is abandoned.
  What it no longer buys:
  the clock's removal already took the add's own bound off a start's fate
  (`f5b16c52ba` of 2026-11-29T22:45:28-05:00),
  so B's gain is the copy itself and not a kill avoided.
  Example:
  the two earlier times this project moved work off a waiting path,
  [the package-repair record](cli-git-worktree-add-package-repair-off-the-waiting-path.md)
  and [the stand-ins record](cli-git-worktree-add-stand-ins-off-the-waiting-path.md).
- No,
  wait for the migration (question 2).
  Mechanism:
  nothing changes.
  What it gives up:
  adds stay as slow as the host until the route serves them.
  Example:
  every add this machine records today.
- Leave it as it is.
  Mechanism:
  the same as the answer above,
  said as a decision.
  Example:
  every add this machine records today keeps the copy on its own path,
  at 5.5 s to 859.1 s of copy on 2026-11-27.

A wrong answer changes what a person's run sees and not data:
the wrapper refuses to overwrite a differing destination entry.

### Question 6. How long may a copy that one command did not start hold on?

Plain words:
when a worktree was left without its ignored state,
the wrapper remakes that copy at the first command run in the worktree.
One command holds such a copy for at most 360 seconds,
and on 2026-11-27 that ceiling is what the records blamed for thirteen worktrees whose copy never finished.
This question stands alone:
it applies today,
whatever is answered about question 5.

The answers:

- Leave it at 360 seconds.
  Mechanism:
  nothing changes.
  What it gives up:
  a copy of a large tree on a busy host can fail the same way again.
  Example:
  the record text "the ignored-state copy did not finish within the 360-second ceiling one command holds for a copy it did not start",
  read on 2026-11-27 and not repeatable today,
  because those records have been settled.
- Raise it to a named figure.
  Mechanism:
  one constant,
  with the measurement beside it.
  What it gives up:
  a longer hold on the command that is waiting,
  and a figure that needs a measurement this page does not have.
  Example:
  none,
  because no copy on this tree was timed under that ceiling.
- Judge it by progress,
  like the add (Option G's rule).
  Mechanism:
  a copy that is moving bytes is not ended;
  one that is silent for the window is.
  What it gives up:
  a decision about what counts as work for a copy.
  Example:
  `CLI_GIT_CHILD_WAIT_SECONDS`,
  the rule the wrapper already applies to its own Git children.

A wrong answer changes what a run's first minutes look like and not data.

### Question 7. Should the wrapper's ten-second `--help` preflight stay a wall clock?

Plain words:
before a start makes anything,
the launcher asks `monochromatic-git-policy-cli --help` whether the `git` it would run is this repository's wrapper,
and refuses the start if that call has not answered in ten seconds.
The ten seconds are no longer what the launcher uses:
`5a07c5c8f4` (2026-11-29T23:16:12-05:00) made a call still running say so at five seconds of silence
and end the question at three minutes,
with a late answer still read as the wrapper and the sentence that ends the wait saying so,
so the two figures in the sentences below are the ones the launcher used when this question was put.
The question stands as it was put,
and bringing it up to the code is a round of its own.
On 2026-11-27 the same call took 8.8 s,
9.36 s and 3.98 s under load,
against 25 ms on an idle host,
so a loaded host passes or fails a start by chance.
Eight starts are recorded as refused this way,
the last on 2026-11-28,
where no add has been recorded as ended by its bound,
and the refusal's message explains a wrong link where the cause was a busy host.

The answers:

- Leave it at ten seconds.
  Mechanism:
  nothing changes.
  What it gives up:
  a loaded host keeps refusing starts at random.
  Example:
  the two refusals at 03:48 on 2026-11-27,
  tried again at 03:53,
  which the issue's comment describes.
- Lengthen it to a named figure.
  Mechanism:
  one constant,
  with the measurement beside it.
  What it gives up:
  a start that waits longer before it is refused,
  and a figure that needs a measurement taken under load.
  Example:
  the three timings above,
  which are the only readings of that call under load on record.
- Judge it by progress,
  like the add (Option G's rule).
  Mechanism:
  a `--help` call that is running is not ended;
  one silent for the window is.
  What it gives up:
  the same decision about counting work,
  for a call that prints nothing while it works.
  Example:
  `CLI_GIT_CHILD_WAIT_SECONDS`.
- Reword the refusal so it names the load as a possible cause beside a wrong link.
  Mechanism:
  a message change only.
  What it changes for good:
  a reader of the message learns both causes.
  What it gives up:
  nothing,
  and it leaves the bound where it is.
  Example:
  the message the eight refusals printed,
  quoted above under "A start waits on five things".

A wrong answer changes whether a start is refused and not data.

## Work this page takes off the owner's list

Each of these is a defect or an author's own to correct.
None needs a figure,
an owner's decision or a new design,
and the repository's own rules on diagnostics already ask for the first.

- The accounting line an add writes when it is ended for showing no sign of work (Option C1).
  The issue's second owed item asks for it,
  `AGENTS.md` rule `DGT` asks a diagnostic to name what happened,
  and the driver has no read of `/proc/pressure` and no count of adds in flight today
  (`grep -rn pressure package/pi-shared/subagent-driver/src/` finds nothing).
  The line it would join already names the add,
  the step,
  the window and the variable,
  `package/pi-shared/subagent-driver/src/the-line-a-launcher-writes-when-an-add-shows-no-work.ts`,
  so what this item adds is the crowd and the pressure.
  It needs no figure and no owner's word.
- The launcher removing what its own last attempt left.
  Its `git worktree remove --force` already runs between attempts
  (`package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:354-367`) and could run after the last,
  which is the narrower half of the issue's third owed item.
- The four wrong or aged passages the gate read found,
  corrected in this revision:
  "none stood" for the stage folders,
  the day behind the 70 rows,
  "eight of the sixteen" for the second attempt,
  and "light load" for one add's copy.
- The refused-preflight message's explanation,
  which names a wrong link where the cause was a busy host.
  Question 7 offers rewording it as one answer among four;
  if the owner's answer is one of the first three,
  the rewording is still worth doing and is not theirs.

## Related questions in the same file

These are open in `doc/handover/questions-for-the-owner.md` and bear on this page:

- issue 6555's bound on the Git calls before a command,
  which offers judging a call by the progress meter instead of a wall clock,
  and is the same shape as Option G here;
- issue 6557's ignored-state copy owed to a worktree that is gone,
  which counted twenty stage folders at 2026-11-27T03:56:10-05:00
  and is where the fourteen standing folders' removal waits;
- issue 6559's push the server refuses with `GH009`,
  which is unrelated and listed only so the set is whole.

## What this proposal does not do

- It builds nothing and changes no code and no test.
- It changes no bound,
  no stagger and no attempt count.
- It starts no add,
  and runs no experiment of overlapping adds,
  because that experiment is synthetic load.
- It does not decide any figure in the questions above.
- It leaves issue 6563 open.
  When this page was written the owner's choice was what would close it;
  that choice was made on 2026-11-29 and built in `f5b16c52ba` (2026-11-29T22:45:28-05:00),
  and the issue still stands open,
  with a title that names the fifteen-minute bound its fix removed.
- It does not edit `doc/handover/`.

## Where the checks live

This round's scripts,
its measurements and the raw reads behind the figures are in this round's scratch folder,
which expires a day after its last change;
no figure above rests on one of them alone.
What a reader of this page needs survives here:

- the figures with the command that reads them,
  named beside each;
- the quotations with their files and lines,
  under "The decisions already on record";
- the gate read's findings in its own words,
  under "What the gate read found";
- and the two checks that guard this page,
  which are described in this round's report and are not part of the page.
