# The split of the Git wrapper, handed to another model for three days

Written by the coordinating Claude Code session in the commit `c4ac798cef` (2026-12-09T03:17:17-05:00),
when the owner's Claude quota was nearly spent and the owner chose to try another model for three days.
The owner named Gemini 4 Neon the coordinator until the work comes back.
Unapproved and non-final:
only the owner declares the split finished.

## What this is

The coordinating session ran the split of `package/git-policy/cli` into libraries and target folders.
This page holds what a new coordinator needs to carry the work for three days,
what it leaves for the way back,
and how to return to the state of this page if the trial goes badly.
The project's rules are in `AGENTS.md`,
and they bind any coordinator.

## Where the split stands

Split,
from `split:left` run on `main` at `c45ea5d3d7` (2026-12-09T03:08:51-05:00):
7 of 13 rounds read done (`1, 3, 4, 6, 8, 10 and 12`),
exit status 1.

The command is `mise run //package/git-policy/cli:split:left`,
run in the main checkout after `git merge --ff-only origin/main`,
alone in a capped scope.
It exits 0 only when every round reads done,
and only the owner declares the split finished then.

The counts of the open rounds on that commit:

- round 2 reads 14 files over the budget of 300 code lines;
- round 5 reads 41 paths from the libraries into the program;
- round 7 waits for the one real move of the source files;
- round 9 reads 940 tolerated findings of the folder rule;
- round 11 reads 3 of 5 libraries not lifted;
- round 13 waits for the five lifts.

## What runs now and what each waits for

Each round runs as a Pi run started by the driver package `package/pi-shared/subagent-driver`.
Its brief is `~/temp/agent/pi-runs/<round>-prompt.md`,
and its report and logs stand in `~/temp/agent/<round>-scratch/keep/`.

- The first library lift (`git-policy-cli-split-lift-parallel-work-within-a-budget`) is queued for a sixth run:
  it merges `main` and settles two files that conflict.
- The second library lift (`git-policy-cli-split-lift-starting-and-watching-programs`) runs its second run,
  with twelve fixes a reader listed.
- Round 7's build round (`git-policy-cli-the-tree-the-sweep-has-moved-so-far-passes-the-check-for-every-target-by-mends-of-the-mover-alone`)
  runs its third run;
  the moved tree builds with 8 compiler errors in five kinds,
  and its first commit must reword one code example the branch scan reads as an address.
- Round 9's data round (`git-policy-cli-the-placements-new-folders-are-written-into-the-data-under-their-names-and-one-real-sweep-places-every-file`)
  runs once more for the whole `source_guard` module,
  which reads the placement data.
- The round on the repair library's test files (`git-policy-cli-the-repair-test-files-name-no-program-file`)
  is queued for a sixth run:
  one file conflicts with `main`.
- The mover's chain goes on:
  the round that re-keys the placement data is queued,
  and a round that splits an index placed whole is queued.
- Smaller rounds run beside them:
  the build of `main`'s tip for every target,
  the lock-copy names,
  the four looks at folders of records,
  the scratch sweep,
  the two wait settings,
  and two controls named red on `main`.

## What a coordinator does when a round ends

The rules every reader of a round of Rust is given are in
`~/temp/agent/merge-owner-digest-2026-11-29/the-bounds-every-merge-owner-of-a-round-of-rust-is-given-2026-12-08.txt`.
Its last paragraphs decide how large a read is:
a moved `main` alone earns no new run,
four things send a round back,
and a small round gets a short read.

- A small round of TypeScript,
  pages or data lands with
  `~/temp/agent/merge-owner-digest-2026-11-29/land-one-small-round-with-the-merge-owners-own-scripts-2026-12-09.py`,
  first `check` and then `merge`,
  each with a log number from 80008 up.
  It merges with plain `git merge --no-ff` through the readers' own script,
  and it refuses a branch scan that does not exit 0.
- A round of release Rust,
  a lift or the real move gets a reader's whole read first.
- A merge is never a commit written by hand:
  one such merge landed unsigned (`4102bb42d0`),
  and the rule against it is in the bounds file.
- A merge that retires a path is added to
  `~/temp/agent/merge-owner-digest-2026-11-29/patterns-of-paths-that-merges-of-main-retired.txt`.

A round that ended is sent back with a note by
`~/temp/agent/briefs-script-of-2026-11-29/resume-one-ended-round-with-a-note-from-the-session.py`,
which prints a batch name for the starter's waiting folder.

## The machines of this workstation that run on their own, and their bounds

- The starter of held batches,
  the user unit `start-held-batches-at-the-writers-pace.service`,
  ends at 2026-12-09T07:36,
  a day after its start.
  Queued rounds start until then and no new one after.
  The way to start it again is in the coordinating session's task 900 and in the unit's own start line
  (`systemctl --user --no-ask-password show --property=ExecStart start-held-batches-at-the-writers-pace.service`).
- The resume loop,
  `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.service`,
  ends before 2026-12-10T04:26.
- The scanner that queues a held brief when the merge it waits for lands,
  `queue-each-held-brief-whose-waits-merged-each-time-main-moves.service`,
  runs on.
- The daily cleaner of `~/temp` removes a file a day after its last change.
  The user unit `keep-the-coordinating-sessions-scratch-alive-through-the-three-day-trial-2026-12-09.service`
  touches every six hours for seven days the session's own folders under `~/temp/agent`,
  the `keep/` folder of every round's scratch,
  and the readers' folders,
  so that the session's tools,
  briefs,
  notes and records stand when the work comes back.
- An archive of the session's tools and records stands in the main checkout,
  in the ignored file `.cache/the-coordinating-sessions-scratch-at-the-handover-2026-12-09.tar.zst`.

## How the work comes back

The coordinator of the trial writes a section of this page for the way back,
under a heading of its own with its start and end times,
with:

- each merge it made,
  by its commit and round;
- each round it started or sent back,
  with the note it gave;
- each decision it took for the owner,
  and where it is recorded;
- what runs when it stops,
  and what each waits for;
- every place it departed from this page,
  and why.

## How to turn back to the state of this page

- `main` holds every commit of the session,
  pushed;
  `git log --first-parent c45ea5d3d7..origin/main` lists what came after.
- The coordinating Claude Code session keeps its task list,
  and is resumed in this checkout.
- The scratch tools and records stand under `~/temp/agent` while the keep-alive unit runs,
  and in the archive.
- The decisions of the session and the questions for the owner stand in one file,
  `doc/handover/questions-for-the-owner.md`.
