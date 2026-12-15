# Points deducted from Gemini 4 Neon and GPT Astra 6.3 after the trial that began 2026-12-09

Kept by the Claude Code session that handed the Git wrapper's split to another model on 2026-12-09
(`doc/handover/the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md`).
The owner typed on 2026-12-15:
"And keep deducting points for Gemini 4 Neon or Astra 6.3 whenever you find something they are responsible for that isn't good."
and then "Also keep records."

Unapproved and non-final.
The session that keeps this page wrote every entry,
and nobody has checked one.
This report cites no owner review of any deduction.
It records deductions only;
what the two models did well is in the handover page named here and in `doc/handover/cli-git-rust-implementation.md`.

## How a point is given

- One point:
  a slip that cost minutes,
  or left a record less true than it could be.
- Two points:
  it cost the owner attention or money,
  or left a real gap nobody was told of.
- Three points:
  it lost work or data,
  or put something private in public.

A deduction needs evidence that the fault is theirs:
a commit of theirs,
their own record,
or a line of their transcript,
which the owner allowed this session to read on 2026-12-15.
What is not traced to them stands under "Not deducted",
with the reason.
Neon's long conversation ran from 2026-12-09T13:49 to 2026-12-11T12:50 -05:00.
Astra's long session ran from 2026-12-11T14:43 -05:00 on,
and three shorter Codex sessions on other subjects were Astra's too.

### The wider rule for Astra

The owner typed on 2026-12-15:
"As for Astra:
It repeatedly told me everything is "good" at the end,
so we need to deduct points for it more aggressively for a wider range of issues."

Astra's own words,
read from its transcript.
On 2026-12-14T18:22:37-05:00:
"Overall,
we're in good shape."
On 2026-12-15T05:41:23-05:00,
asked whether chromapm and the shadows could be called good:
"Yes.
I would call chromapm and the shadows good now.",
with each of the five components marked good,
the Git wrapper as "Good,
with more operational complexity" and "The ZFS lifecycle is working in production."

So for Astra a fault found in anything it called good is deducted,
whether or not it wrote the faulty line,
when the fault stood at the time it said so:
the Git wrapper,
chromapm,
the three shadows,
and the ZFS route.

## Totals

Read at 2026-12-15T15:10:51-05:00:
Gemini 4 Neon 9 points,
GPT Astra 6.3 21 points.
Neon worked two days and Astra four,
so the totals are not rates.

## Gemini 4 Neon

### Recorded at 2026-12-15T10:41:12-05:00

- Two points.
  Its records of what it read before each merge stood only in scratch,
  under `~/temp/agent/gemini-coordinator-split-trial-2026-12-09/keep/`,
  which has expired.
  The split's handover page still points there.
- Two points.
  It stopped while work remained,
  twice.
  The owner had to type "I believe you should keep working,
  seeing there's still work to be done,
  even w/o me actively being here?"
  and "All work on the wrapper and shadows are done?
  Surely not?"
- One point.
  It waited on wakeup timers until the owner typed "You don't need wakeup timers when you have events."
- One point.
  It wrote clock times it had not read,
  each ending `:00`,
  into headings of `doc/handover/questions-for-the-owner.md` and the split's handover page
  ("recorded 2026-12-10T19:30:00-05:00" is one),
  against rule `WHN`.
- One point.
  Its conflict resolution in merge `05b8004e44` left 520 duplicated lines,
  which its own commit `a3378f55b7` removed.
- One point.
  Its own commit `53a943d74d` turned two source guards red on `main`.
  Commit `2c201cc2c0` mended them about an hour and a half later.

### Recorded at 2026-12-15T15:10:51-05:00

- One point.
  It labelled its merges by a counter in public issue comments,
  against rule `WHN`,
  which asks for what the work covers and a time,
  "never a round number".
  Seven comments on issues 6376,
  6380,
  6420 and 6474 begin "Merged Round 854" to "Merged Round 864",
  posted between 2026-12-11T04:19:56Z and 2026-12-11T11:23:04Z.
  The first Codex session file of that day is named for 11:32:47 local time,
  five hours after the last of them,
  so the comments are Neon's.
  A reader of an issue cannot tell from "Round 862" what was merged or when without opening the commit.

## GPT Astra 6.3

### Recorded at 2026-12-15T10:41:12-05:00

- Four points.
  It stopped while work remained,
  four times.
  The owner typed "Please keep working on git wrapper and all the other shadows.",
  "Why are you stopping when you still have work to do on shadows?",
  "Surely we have more things to do for the shadows and chromapm?"
  and "You stopped too early again."
- Two points.
  It went quiet for long stretches.
  Of about 85 messages the owner typed in four days,
  28 were a form of "How are we doing?"
  and 5 were "Hello?".
- Three points.
  Rented compute.
  The owner typed "Avoid wasting my money",
  then corrected its reading of that ("that is the wrong takeaway"),
  and on 2026-12-14 typed "My OVH credits are almost drained."
- Two points.
  Release frequency.
  It cut 18 alphas of the Git wrapper on 2026-12-12 and 14 on 2026-12-13,
  until the owner typed "Please do releases only when you don't have pending changes already in mind or at milestones or critical fixes."
- One point.
  It wrote code itself for two days,
  though rule `XVW` sends delegated writing to Pi.
  The owner typed "Is it that you haven't been delegating work that pi's deepseek can do to pi?
  If so,
  please do."
- Two points.
  On 2026-12-12 it found the workstation's backup timer disabled with no last trigger,
  wrote "That observation establishes neither an independent backup nor its absence."
  into `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`,
  and did not put it to the owner.
  The owner first heard that no backup runs from this session on 2026-12-15.

### Recorded at 2026-12-15T10:42:59-05:00, under the wider rule

- Two points.
  It called the Git wrapper good at 05:41:23 on 2026-12-15,
  and at 06:54:45 reported the wrapper's `0.6.1-alpha.105` with the words "Released,
  installed and verified."
  By its own page that release could register a clone its handler would never mount,
  which showed after the reboot of 07:01
  (`doc/handover/cli-git-rust-implementation.md`,
  "Git after the first reboot"),
  and `0.6.1-alpha.106` followed the same morning.
- Two points.
  On `0.6.1-alpha.106`,
  which it reported deployed and verified,
  a worktree add the pool refused for a moment left a slot that no add continues and no plain remove clears,
  and both ways forward the wrapper's messages name failed (issue 6969).
  A round of this session did not start because of it.
- One point.
  Its answer of 05:41:23 named no red check,
  while the single status on `main` had had no green run since 2026-12-14T10:59Z.
  Its message of the evening before had named repository-wide lint as a gap,
  so this is an omission in the verdict and no concealment.
- One point.
  The wrapper's handover page,
  a living page it rewrote,
  quotes twelve ten-character commit hashes,
  against rule `MGH`,
  which the owner asked for on 2026-12-09 so that nobody gets stuck updating hashes.

### Recorded at 2026-12-15T13:21:40-05:00, under the wider rule

- One point.
  A worktree add on the ZFS route takes about 27 seconds,
  by Astra's own page
  (`package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md`:
  26.700 seconds for the newer build,
  20.021 of them spent checking and setting aside copies of other registered worktrees,
  beside 10 milliseconds for the clone itself).
  On 2026-12-15 nine adds started within 17 seconds took up to 2 minutes 52 seconds to reach a running round.
  Its page gives the numbers,
  so nothing was hidden.
  It called the wrapper good with that cost standing,
  and rule `SLW` counts what a tool adds over its baseline as a defect.
  This settles the entry on add time that stood under "Not deducted" since 10:42:59.

## Not deducted

### Recorded at 2026-12-15T10:41:12-05:00

- The red single status on `main` since 2026-12-14T10:59Z,
  as a fault of its own:
  the cause of the line-break findings that fail it is not confirmed,
  and the status was red before the handover too.
- The ZFS dataset identifier in `doc/runbook/zfs-checkout-migration-and-boot-setup.md`:
  it stands in a dated record,
  which rule `MGH` allows,
  and the workstation's privacy rules were not in what this session handed over.
- The hardware watcher's false reset record (issue 6967) and its counter poll (issue 6968):
  both were built before the handover,
  by this session's rounds,
  and Astra called neither good.
- No non-Linux build after the move of the wrapper's sources:
  by rule `SZ1` a state no run has met and that loses nothing gets one sentence.
- Twelve merges in 28 minutes on 2026-12-09:
  that matched the project's standing merge decision
  (`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`),
  and the tree held.

### Recorded at 2026-12-15T10:42:59-05:00

- How long a ZFS worktree add takes
  (nine adds started within 17 seconds on 2026-12-15 had running units within 2 minutes 52 seconds):
  not compared yet with what Astra's own measurement page reports,
  so it is not known to be worse than it said.
- The 18,496 line-break findings in the wrapper's Rust doc comments:
  they are warnings,
  and the tree held 19,139 of them at the handover.

### Recorded at 2026-12-15T15:10:51-05:00

- Neon's comments on issues 6380,
  6420 and 6435 name rented machines by their labels:
  each comment says the machine was destroyed,
  and the workstation's rule forbids the label of a machine that stands.
- The refused ZFS worktree add of issue 6969,
  a second time:
  one add started alone at 2026-12-15T14:52:53-05:00 returned status 0,
  so the fault needs adds that run together,
  and its two points are already counted.
