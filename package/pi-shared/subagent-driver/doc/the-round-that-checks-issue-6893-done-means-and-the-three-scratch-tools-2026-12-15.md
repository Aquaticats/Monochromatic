# The round that checks the done means of issue 6893 and judges the three scratch tools written again on 2026-12-15

Unapproved and non-final.
The owner declares completion.
Written by this round,
an agent;
every claim in this page says what it rests on:
a real invocation of a package task on this branch,
a line of this branch's files,
a line of a record named with its path,
or a measurement of this machine made during this round.

## What the issue's done means asks for, and where each point holds

Issue 6893 (`gh issue view 6893`) "Done means":

- The starter of held batches,
  the batch launcher,
  the hold on a batch until named rounds have merged,
  and the wait on rounds live in `package/pi-shared/subagent-driver` as its own commands,
  with tests,
  and the session's scratch copies are no longer what runs.
  They are commands of this package:
  `start-held-batches-at-the-writers-pace` (`src/start-held-batches-at-the-writers-pace.ts`,
  `mise.toml` task at line 148,
  `package.json` bin at line 37,
  controls in `src/start-held-batches-at-the-writers-pace.unit.test.ts`),
  `start-batches-in-turn-and-say-which-rounds-did-not-start` (`src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts`,
  task at `mise.toml` line 152,
  controls in `src/a-batch-started-in-turn.unit.test.ts`),
  `hold-a-batch-until-every-named-round-has-merged` (`src/hold-a-batch-until-every-named-round-has-merged.ts`,
  task at `mise.toml` line 172,
  controls in `src/hold-a-batch-until-every-named-round-has-merged.unit.test.ts`),
  and `wait-for-the-rounds-a-session-acts-on` (`src/wait-for-the-rounds-a-session-acts-on.ts`,
  task at `mise.toml` line 176,
  controls in `src/wait-for-the-rounds-a-session-acts-on.unit.test.ts`).
  The stopgap unit that kept the scratch copies alive,
  the old held-batch pass unit,
  the old resume-loop unit,
  and the queue unit all read `inactive` with `systemctl --user is-active` and `not-found` with `is-enabled` at
  2026-12-15T19:04:13-05:00,
  and the scratch folders of the eight tools are gone
  (`briefs-script-of-2026-11-29` and `briefs-script-of-2026-11-28` answer `No such file or directory`).
  The session's recorded move is
  `doc/handover/the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md`,
  whose closing section names `start-held-batches-at-the-writers-pace.service` running in this package.
  One thing does not hold as a statement about everything the session runs:
  at 2026-12-15T19:01 the session was running two newer wait scripts from scratch,
  `wait-for-the-next-ended-round.py` and
  `wait-for-the-next-code-round.py`,
  which the heading "The three scratch scripts of 2026-12-15" judges.
  This round changed neither those folders nor those processes.
- A start that fails says so:
  a control in which the launcher is missing,
  or exits non-zero,
  ends with a line that names the batch as not started and leaves its file in the waiting folder.
  This holds on `main` and is not built again.
  The two controls are
  `start-held-batches-at-the-writers-pace.unit.test.ts` lines 551 and 585,
  in the describe block `start-held-batches-at-the-writers-pace`,
  and the queue keeps the file with its failed-start count in
  `src/starting-the-held-batches-of-one-pass.ts`.
  The batch launcher names a round that failed to start with
  `FAILED TO START: <round> (see <round>-start-failure.log)`,
  held by `a-batch-started-in-turn.unit.test.ts`,
  and its batch list stays in the runs folder where the next start finds it.
- The frame every round's brief is written in
  (the worktree and scratch lines,
  the rules of a round,
  the rented-machine section) is read from the repository,
  not from a brief script in scratch.
  This holds on `main`:
  the three frames are
  `src/briefs/wrapper-round-on-a-rented-machine-frame.ts`,
  `src/briefs/read-only-round-frame.ts` and
  `src/briefs/round-on-a-package-of-this-repository-frame.ts`,
  read by `src/frames-of-a-round.ts`,
  written by `write-a-prompt-and-its-batch-entry-from-a-frame`
  (`src/write-a-prompt-and-its-batch-entry-from-a-frame.ts`,
  `mise.toml` line 184),
  and held by `src/frames-of-a-round.unit.test.ts`.
- The stopgap unit is stopped and this issue says so.
  The unit
  `keep-the-coordinating-sessions-scratch-tools-from-the-day-old-cleaner-2026-12-02`
  and its timer both read `inactive` and `not-found` at 2026-12-15T19:04:13-05:00.
  The issue's own thread could not be written to,
  because this run's brief says "Post nothing on GitHub";
  the closing commit and the package's `README.md` section
  "Moving the session's queue from its scratch scripts to these commands" say so instead,
  and the coordinator can add the issue comment if it wants one.

## The three scratch scripts of 2026-12-15, judged

A session wrote three scripts under `~/temp/agent` again on 2026-12-15,
and this round read them without changing them.
None belongs in `package/pi-shared/subagent-driver`:

- `~/temp/agent/issue-6969-several-worktree-adds-at-once-2026-12-15/start-the-held-rounds-all-at-once.py`
  is the one-shot proof harness for issue 6969's fix in the Git wrapper.
  Its own first line calls it "The proof of issue 6969's fix".
  It reads one session's `the-rounds.json`,
  hardcodes that session's CPU,
  memory,
  tasks,
  wall clock,
  provider,
  model and turn cap,
  parses one session's `launch/*.out`,
  and starts launchers directly without the pool gate.
  It is evidence for a closed wrapper issue,
  not a round tool this package owns,
  and the package already starts a batch list through
  `start-pi-runs-from-a-batch-list` and `retry-pi-run-start-until-a-pool-has-room`.
- `~/temp/agent/documentation-repairs-by-package-2026-12-15/wait-for-the-next-ended-round.py`
  waits for an ended round the session has not written into its own `handled.txt`,
  scans one session's hardcoded round-name prefix and `starter.log`,
  and prints a run's turns and rate-limit errors.
  The package's `wait-for-the-rounds-a-session-acts-on` already waits on any number of named rounds,
  stops when one fires,
  names the round each line belongs to,
  and ends at its bound;
  `list-runs-that-ended-since` lists ended runs with their reasons.
  The handled list,
  the round prefix and the session's `starter.log` are the session's own bookkeeping,
  and the caller expresses "nobody has handled it" by naming only the unhandled rounds as items.
- `~/temp/agent/small-code-repairs-2026-12-15/wait-for-the-next-code-round.py`
  is the same wait over a hardcoded list of round keys,
  a session `handled.txt` and one session's queued starter unit,
  and it reads "ended" as "no unit of that name is active".
  The package's wait does better:
  `--item=ended:<round>` or `--item=end-reason:<round>` reads the run's own summary,
  so a round that has not started yet is never read as ended.
  The hardcoded keys and starter mapping are session convenience.

No command was added for any of the three.

## What this round changed in the package

A wait and a hold ended at their own bound only after any git call already in flight had finished,
and a killed git call could leave the child it started running.
The probe kept as the red evidence in this round's scratch folder
(`keep/probe-wait-slow-git-before-2026-12-15.log`) ran
`wait-for-the-rounds-a-session-acts-on --bound-seconds=1` against a stand-in `git` that slept two seconds per call:
the command printed `none of 1 items came true before the bound of 1 seconds` and exited 1 after five seconds,
not after one.
So:

- `src/a-command-that-ends-with-its-process-group.ts` runs one command in a process group of its own,
  bounds it by the time the wait has left,
  and kills the whole group at that bound,
  leaving neither the git process nor a child of it.
- `wait-for-the-rounds-a-session-acts-on` and `hold-a-batch-until-every-named-round-has-merged`
  bound every git call by what remains of their own bound,
  and `src/rounds-that-merged.ts` bounds the sleep between two looks the same way.
- `src/a-wait-and-a-hold-end-at-their-bound-and-leave-no-process.unit.test.ts` holds the wait and the hold
  to ending within their one-second bound while a stand-in git leaves a child of its own running,
  and checks that both process numbers it wrote are gone.
- The controls of issue 6893,
  the frames' controls,
  and the existing wait and hold controls remain as they were.
  No command changes how a round that already runs is found,
  counted or ended:
  the diff touches no round counting,
  no unit naming and no end reason,
  and the new command runner is used only by the wait and the hold.

## What was run, and what it showed

The package's own tasks,
with their logs under this round's scratch `keep/` folder:
`build`,
`lint:types`,
`lint:oxlint`,
and `test:unit`.
Each ended 0 on the final run;
`lint:oxlint` printed `Found 0 warnings and 0 errors.`

The full suite ran once before any change:
532 PASS lines,
0 FAIL lines,
`Finished in 211.18s`,
and the two issue controls passed by name.
After the guard was added and restored the whole suite ran once more:
533 PASS lines,
0 FAIL lines,
`Finished in 236.61s`.
In that run these passed by name:
the two issue controls,
`a launcher that is not there ends its batch as not started, names why, and leaves the file in the waiting folder` and
`a launcher that exits non-zero ends its batch as not started, names what it printed, and leaves the file where it is`;
the new guard's two cases under `a wait and a hold end at their own bound`;
the frames' controls that carry the ban on synthetic host load and keep a read-only round off every machine;
and the hold and wait controls of issue 6893.

The new guard was shown red by taking the process-group end away
(ending only the command's own process number instead of its group)
and rebuilding and running the new test file:
both cases failed with
`AssertionError: expected 4116 to be below 3500` and
`AssertionError: expected 4110 to be below 3500`,
at the elapsed-time assertion of each case.
Putting the process-group end back and rebuilding made both pass.
Each run's log is kept under its own name in the scratch folder.

## What was left out, and what disagrees

- No command was added for the three 2026-12-15 scripts;
  the heading "The three scratch scripts of 2026-12-15" gives the reason for each.
- The issue's thread was not written to,
  because the brief forbids posting on GitHub;
  the stopping of the stopgap unit is recorded in the package's README and in the closing commit.
- The session's two live wait scripts from 2026-12-15 were left untouched and running;
  the brief allowed changing nothing in their folders and gave their processes to the session.
- The stopgap unit was not stopped by this round:
  it was already inactive and not installed when this round checked it,
  and no unit of this round started,
  stopped or reloaded one.
